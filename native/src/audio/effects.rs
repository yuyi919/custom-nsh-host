//! Stereo effects after the two sources have been combined. Parameters are
//! changed at render-block boundaries. The delay line is allocated once per rate.
use super::Frame;
use nsh_core::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, JsObject)]
pub struct AudioMix {
    /// -1 = left, 0 = center, 1 = right.
    pub pan: f64,
    /// 0 = mono, 1 = original, 2 = extended side signal.
    pub width: f64,
    /// One-pole low-pass filter in Hz. Zero bypasses the filter.
    pub cutoff: f64,
    /// Ping-pong echo delay in milliseconds.
    pub delay_ms: f64,
    /// Cross-channel feedback, 0 to 0.9.
    pub feedback: f64,
    /// Level of the additional echo return, 0 to 1.
    pub wet: f64,
}

impl Default for AudioMix {
    fn default() -> Self {
        Self {
            pan: 0.,
            width: 1.,
            cutoff: 0.,
            delay_ms: 240.,
            feedback: 0.35,
            wet: 0.,
        }
    }
}

impl AudioMix {
    fn validate(self) -> Result<(), String> {
        if !(-1.0..=1.0).contains(&self.pan) || !(0.0..=2.0).contains(&self.width) {
            return Err("Audio: pan must be -1 to 1 and width 0 to 2".into());
        }
        if self.cutoff != 0. && !(20.0..=20000.0).contains(&self.cutoff) {
            return Err("Audio: cutoff must be 0 (bypass) or 20 to 20000 Hz".into());
        }
        if !(1.0..=1000.0).contains(&self.delay_ms)
            || !(0.0..=0.9).contains(&self.feedback)
            || !(0.0..=1.0).contains(&self.wet)
        {
            return Err(
                "Audio: delay must be 1 to 1000 ms, feedback 0 to 0.9 and wet 0 to 1".into(),
            );
        }
        Ok(())
    }
}

pub(super) struct Effects {
    pub settings: AudioMix,
    rate: u32,
    balance: Frame,
    alpha: f32,
    low: Frame,
    line: Vec<Frame>,
    delay: usize,
    written: usize,
    head: usize,
}

impl Effects {
    pub fn new(rate: u32) -> Self {
        let mut fx = Self {
            rate,
            settings: AudioMix::default(),
            balance: [1.; 2],
            alpha: 1.,
            low: [0.; 2],
            line: vec![[0.; 2]; rate as usize],
            delay: 0,
            written: 0,
            head: 0,
        };
        fx.apply(fx.settings);
        fx
    }
    pub fn change_rate(&mut self, rate: u32) {
        if self.rate != rate {
            self.line = vec![[0.; 2]; rate as usize];
            self.rate = rate;
            self.apply(self.settings);
        }
        self.clear();
    }
    fn apply(&mut self, settings: AudioMix) {
        // A changed tap must not expose an old source or a previous effect.
        if self.settings.delay_ms != settings.delay_ms || settings.wet == 0. {
            self.written = 0;
            self.head = 0;
        }
        if settings.cutoff == 0. {
            self.low = [0.; 2];
        }
        self.settings = settings;
        let p = settings.pan as f32;
        self.balance = [(1. - p.max(0.)).sqrt(), (1. + p.min(0.)).sqrt()];
        let rate = self.rate.max(1) as f64;
        let cutoff = settings.cutoff.min(rate * 0.49);
        self.alpha = (1. - (-std::f64::consts::TAU * cutoff / rate).exp()) as f32;
        self.delay = ((rate * settings.delay_ms / 1000.).round() as usize).max(1);
    }
    pub fn set(&mut self, settings: AudioMix) -> Result<(), String> {
        settings.validate()?;
        self.apply(settings);
        Ok(())
    }
    pub fn reset(&mut self) {
        self.apply(AudioMix::default());
        self.clear();
    }
    pub fn clear(&mut self) {
        self.low = [0.; 2];
        self.written = 0;
        self.head = 0;
    }
    pub fn process(&mut self, frame: Frame) -> Frame {
        let mut sample = frame.map(|v| if v.is_finite() { v.clamp(-8., 8.) } else { 0. });
        let settings = self.settings;
        if settings.width != 1. {
            let mid = 0.5 * (sample[0] + sample[1]);
            let side = 0.5 * (sample[0] - sample[1]) * settings.width as f32;
            sample = [mid + side, mid - side];
        }
        for (ch, v) in sample.iter_mut().enumerate() {
            *v *= self.balance[ch];
            if settings.cutoff > 0. {
                self.low[ch] += self.alpha * (*v - self.low[ch]);
                *v = self.low[ch];
            }
        }
        if settings.wet > 0. && !self.line.is_empty() {
            let delayed = if self.written >= self.delay {
                self.line[self.head]
            } else {
                [0.; 2]
            };
            let mut input = sample;
            for ch in 0..2 {
                input[ch] =
                    (sample[ch] + delayed[1 - ch] * settings.feedback as f32).clamp(-4., 4.);
                sample[ch] += delayed[ch] * settings.wet as f32;
            }
            self.line[self.head] = input;
            self.head = (self.head + 1) % self.delay;
            self.written = (self.written + 1).min(self.delay);
        }
        sample
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bypass_width_balance_and_low_pass() {
        let mut fx = Effects::new(8000);
        let frame = [0.375, -0.125];
        assert_eq!(fx.process(frame), frame);
        fx.set(AudioMix {
            width: 0.,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(fx.process(frame), [0.125, 0.125]);
        fx.set(AudioMix {
            pan: -1.,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(fx.process(frame), [frame[0], 0.]);
        fx.set(AudioMix {
            pan: 1.,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(fx.process(frame), [0., frame[1]]);
        fx.set(AudioMix {
            width: 2.,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(fx.process([0.25, -0.25]), [0.5, -0.5]);
        fx.set(AudioMix {
            cutoff: 150.,
            ..Default::default()
        })
        .unwrap();
        let impulse = fx.process([1., 0.])[0];
        assert!(impulse > 0. && impulse < 0.25);
        let tail = fx.process([0.; 2])[0];
        assert!(tail > 0. && tail < impulse);
        fx.reset();
        assert_eq!(fx.process([0.; 2]), [0.; 2]);
        assert_eq!(fx.process(frame), frame);
    }

    #[test]
    fn ping_pong_impulses_follow_device_rate_and_reset() {
        let mut fx = Effects::new(8000);
        fx.set(AudioMix {
            delay_ms: 1.,
            feedback: 0.5,
            wet: 0.75,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(fx.process([1., 0.]), [1., 0.]);
        for i in 1..=24 {
            let expected = match i {
                8 => [0.75, 0.],
                16 => [0., 0.375],
                24 => [0.1875, 0.],
                _ => [0.; 2],
            };
            assert_eq!(fx.process([0.; 2]), expected);
        }
        fx.change_rate(16000);
        assert_eq!(fx.process([0., 1.]), [0., 1.]);
        for _ in 0..15 {
            assert_eq!(fx.process([0.; 2]), [0.; 2]);
        }
        assert_eq!(fx.process([0.; 2]), [0., 0.75]);
        fx.clear();
        for _ in 0..40 {
            assert_eq!(fx.process([0.; 2]), [0.; 2]);
        }
    }

    #[test]
    fn invalid_controls_are_atomic() {
        let mut fx = Effects::new(48000);
        let old = fx.settings;
        for bad in [
            AudioMix {
                pan: f64::NAN,
                ..old
            },
            AudioMix { width: -1., ..old },
            AudioMix { width: 2.1, ..old },
            AudioMix {
                cutoff: f64::INFINITY,
                ..old
            },
            AudioMix { cutoff: 1., ..old },
            AudioMix { wet: 1.001, ..old },
            AudioMix {
                delay_ms: 0.,
                ..old
            },
            AudioMix {
                feedback: 0.91,
                ..old
            },
            AudioMix {
                feedback: f64::NEG_INFINITY,
                ..old
            },
        ] {
            assert!(fx.set(bad).is_err());
            assert_eq!(fx.settings, old);
        }
        assert_eq!(fx.process([f32::INFINITY, f32::NAN]), [0.; 2]);
    }
}
