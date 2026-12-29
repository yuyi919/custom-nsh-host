//! Frame clock shared by the output device and deterministic offline tests.
use super::{AudioStatus, Frame, source::Asset};
use std::sync::Arc;

pub(super) struct Track {
    pub asset: Arc<Asset>,
    pub at: usize,
    pub buffering: bool,
}
impl Drop for Track {
    fn drop(&mut self) {
        self.asset.cancel();
    }
}

impl Track {
    pub fn new(asset: Arc<Asset>) -> Self {
        Self {
            asset,
            at: 0,
            buffering: true,
        }
    }
    fn finished(&self) -> bool {
        if let Some(queue) = &self.asset.queue {
            self.asset.result.get().is_some() && queue.is_empty()
        } else {
            self.asset.samples().is_some_and(|v| self.at >= v.len())
        }
    }
    fn take(&mut self, rate: u32) -> Option<Frame> {
        if self.asset.error().is_some() {
            return None;
        }
        let frame = if let Some(queue) = &self.asset.queue {
            if self.buffering
                && queue.len() < (rate / 5) as usize
                && self.asset.result.get().is_none()
            {
                return None;
            }
            let Some(frame) = queue.pop() else {
                self.buffering = true;
                return None;
            };
            frame
        } else {
            *self.asset.samples()?.get(self.at)?
        };
        self.buffering = false;
        self.at += 1;
        Some(frame)
    }
}

pub(super) struct Mixer {
    pub rate: u32,
    pub track: Option<Track>,
    pub paused: bool,
    pub volume: f32,
    peak: f32,
}

impl Mixer {
    pub fn new(rate: u32) -> Self {
        Self {
            rate,
            track: None,
            paused: false,
            volume: 0.65,
            peak: 0.,
        }
    }
    pub fn replace(&mut self, asset: Option<Arc<Asset>>) -> Option<Track> {
        self.paused = false;
        self.peak = 0.;
        std::mem::replace(&mut self.track, asset.map(Track::new))
    }
    pub fn volume(&mut self, value: f64) -> Result<(), String> {
        if !(0.0..=1.0).contains(&value) {
            return Err("Audio: expected volume from 0 to 1".into());
        }
        self.volume = value as f32;
        Ok(())
    }
    pub fn seek(&mut self, seconds: f64) -> Result<(), String> {
        let track = self.track.as_mut().ok_or("Audio: no track")?;
        let samples = track
            .asset
            .samples()
            .ok_or("Audio: can only seek a decoded local clip")?;
        let frame = seconds * self.rate as f64;
        if !(0.0..=samples.len() as f64 + 1e-6).contains(&frame) {
            return Err("Audio: position outside track".into());
        }
        track.at = frame.round() as usize;
        self.peak = 0.;
        Ok(())
    }
    pub fn resume(&mut self) -> Result<(), String> {
        let current = self.track.as_mut().ok_or("Audio: no track")?;
        if let Some(err) = current.asset.error() {
            return Err(err.into());
        }
        if current.finished() {
            if current.asset.queue.is_some() {
                return Err("Audio: reopen an ended stream".into());
            }
            current.at = 0;
        }
        self.paused = false;
        Ok(())
    }
    /// No I/O, allocation, blocking lock or JS callbacks from this path.
    pub fn next(&mut self) -> Frame {
        if self.paused {
            return [0.; 2];
        }
        let Some(frame) = self.track.as_mut().and_then(|track| track.take(self.rate)) else {
            return [0.; 2];
        };
        let out = frame.map(|s| (s * self.volume).clamp(-1., 1.));
        self.peak = self.peak.max(out[0].abs()).max(out[1].abs());
        out
    }
    pub fn status(&mut self) -> AudioStatus {
        let mut status = AudioStatus {
            state: "stopped".into(),
            error: String::new(),
            position: 0.,
            duration: 0.,
            buffered: 0.,
            volume: self.volume as f64,
            peak: std::mem::take(&mut self.peak) as f64,
            rate: self.rate,
            seekable: false,
            streaming: false,
        };
        if let Some(track) = &self.track {
            let rate = self.rate as f64;
            status.position = track.at as f64 / rate;
            if let Some(q) = &track.asset.queue {
                status.streaming = true;
                status.buffered = q.len() as f64 / rate;
            }
            if let Some(pcm) = track.asset.samples() {
                status.duration = pcm.len() as f64 / rate;
                status.seekable = true;
            }
            status.state = if let Some(err) = track.asset.error() {
                status.error = err.to_owned();
                "error"
            } else if track.finished() {
                "ended"
            } else if self.paused {
                "paused"
            } else if !status.streaming && !status.seekable {
                "loading"
            } else if status.streaming && track.buffering {
                "buffering"
            } else {
                "playing"
            }
            .into();
        }
        status
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_controls_and_release() {
        let mut mixer = Mixer::new(8_000);
        assert!(mixer.resume().is_err());
        assert!(mixer.seek(0.).is_err());
        mixer.replace(Some(Asset::clip(vec![
            [0.25, 0.5],
            [-0.5, 0.25],
            [0.8, 0.0],
        ])));
        mixer.volume(1.0).unwrap();
        assert_eq!(mixer.next(), [0.25, 0.5]);
        mixer.paused = true;
        assert_eq!(mixer.next(), [0., 0.]);
        assert_eq!(mixer.status().position, 1. / 8000.);
        assert_eq!(mixer.status().state, "paused");
        mixer.resume().unwrap();
        assert!(mixer.seek(f64::NAN).is_err());
        assert!(mixer.seek(-0.1).is_err());
        assert!(mixer.seek(0.1).is_err());
        mixer.seek(2. / 8000.).unwrap();
        assert!(mixer.volume(f64::INFINITY).is_err());
        mixer.volume(0.5).unwrap();
        assert_eq!(mixer.next(), [0.4, 0.0]);
        assert_eq!(mixer.status().state, "ended");
        mixer.resume().unwrap();
        assert_eq!(mixer.next(), [0.125, 0.25]);
        mixer.replace(None);
        assert_eq!(mixer.status().state, "stopped");
    }
}
