//! Frame clock shared by the output device and deterministic offline tests.
use super::{AudioStatus, Frame, source::Asset};
use std::sync::Arc;

// The first render burst immediately consumes the device prefill. Leave
// half a second of decoded PCM for packet jitter. EOF bypasses this gate.
pub(super) fn stream_preroll(rate: u32, output_target: usize) -> usize {
    output_target + rate as usize / 2
}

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
    fn take(&mut self, preroll: usize) -> Option<Frame> {
        if self.asset.error().is_some() {
            return None;
        }
        let frame = if let Some(queue) = &self.asset.queue {
            if self.buffering && queue.len() < preroll && self.asset.result.get().is_none() {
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

#[derive(Clone, Copy)]
struct Region {
    start: usize,
    end: usize,
}

struct Fade {
    length: usize,
    done: usize,
}

pub(super) struct Mixer {
    pub rate: u32,
    pub track: Option<Track>,
    pub paused: bool,
    pub volume: f32,
    pub effects: super::effects::Effects,
    peak: f32,
    region: Option<Region>,
    wraps: u32,
    queued: Option<Track>,
    // Hand the last potentially large clip back to the control thread for release.
    retired: Option<Track>,
    fade: Option<Fade>,
    crossfade: f64,
    track_id: u32,
}

impl Mixer {
    pub fn new(rate: u32) -> Self {
        Self {
            rate,
            track: None,
            paused: false,
            volume: 0.65,
            effects: super::effects::Effects::new(rate),
            peak: 0.,
            region: None,
            wraps: 0,
            queued: None,
            retired: None,
            fade: None,
            crossfade: 2.,
            track_id: 0,
        }
    }
    pub fn configure(&mut self, rate: u32) {
        self.rate = rate;
        self.effects.change_rate(rate);
    }
    pub fn replace(&mut self, asset: Option<Arc<Asset>>) -> Option<Track> {
        self.paused = false;
        self.peak = 0.;
        self.clear_loop();
        self.effects.clear();
        self.queued = None;
        self.retired = None;
        self.fade = None;
        if asset.is_some() {
            self.track_id = self.track_id.wrapping_add(1);
        }
        std::mem::replace(&mut self.track, asset.map(Track::new))
    }
    pub fn volume(&mut self, value: f64) -> Result<(), String> {
        if !(0.0..=1.0).contains(&value) {
            return Err("Audio: expected volume from 0 to 1".into());
        }
        self.volume = value as f32;
        Ok(())
    }
    fn editable(&self) -> Result<(), String> {
        if self.fade.is_some() {
            return Err("Audio: crossfade in progress".into());
        }
        Ok(())
    }
    fn clip(&self) -> Result<&[Frame], String> {
        self.track
            .as_ref()
            .ok_or("Audio: no track")?
            .asset
            .samples()
            .ok_or_else(|| "Audio: a decoded local clip is required".into())
    }
    fn frame(&self, seconds: f64) -> Result<usize, String> {
        let length = self.clip()?.len();
        let pos = seconds * self.rate as f64;
        if !(0.0..=length as f64 + 1e-6).contains(&pos) {
            return Err("Audio: position outside track".into());
        }
        Ok(pos.round() as usize)
    }
    pub fn seek(&mut self, seconds: f64) -> Result<(), String> {
        self.editable()?;
        let at = self.frame(seconds)?;
        if self.region.is_some_and(|r| !(r.start..r.end).contains(&at)) {
            self.clear_loop();
        }
        self.track.as_mut().unwrap().at = at;
        self.effects.clear();
        self.peak = 0.;
        Ok(())
    }
    pub fn failed(&self) -> bool {
        self.track
            .as_ref()
            .is_some_and(|t| t.asset.error().is_some())
    }
    #[cfg(test)]
    pub fn resume(&mut self) -> Result<(), String> {
        self.resume_pending(false)
    }
    pub fn resume_pending(&mut self, pending: bool) -> Result<(), String> {
        let queued = self
            .queued
            .as_ref()
            .is_some_and(|t| t.asset.result.get().is_none())
            || self.ready().is_some();
        let current = self.track.as_mut().ok_or("Audio: no track")?;
        if let Some(err) = current.asset.error() {
            return Err(err.into());
        }
        if current.finished() && !queued && !pending {
            if current.asset.queue.is_some() {
                return Err("Audio: reopen an ended stream".into());
            }
            current.at = 0;
            self.effects.clear();
        }
        self.paused = false;
        Ok(())
    }
    pub fn loop_all(&mut self) -> Result<(), String> {
        let end = self.clip()?.len();
        self.set_region(0, end)
    }
    pub fn loop_range(&mut self, a: f64, b: f64) -> Result<(), String> {
        let start = self.frame(a)?;
        let end = self.frame(b)?;
        self.set_region(start, end)
    }
    fn set_region(&mut self, start: usize, end: usize) -> Result<(), String> {
        self.editable()?;
        if start >= end {
            return Err("Audio: loop must span at least one frame".into());
        }
        let track = self.track.as_mut().ok_or("Audio: no track")?;
        if !(start..end).contains(&track.at) {
            track.at = start;
            self.effects.clear();
        }
        self.region = Some(Region { start, end });
        self.wraps = 0;
        Ok(())
    }
    pub fn clear_loop(&mut self) {
        self.region = None;
        self.wraps = 0;
    }
    pub fn set_crossfade(&mut self, seconds: f64) -> Result<(), String> {
        self.editable()?;
        if !(0.0..=30.0).contains(&seconds) {
            return Err("Audio: crossfade must be 0 to 30 seconds".into());
        }
        self.crossfade = seconds;
        Ok(())
    }
    pub fn can_queue(&self) -> Result<(), String> {
        self.editable()?;
        self.clip()?;
        Ok(())
    }
    pub fn queue(&mut self, asset: Arc<Asset>) -> Result<(), String> {
        self.can_queue()?;
        if asset.queue.is_some() {
            return Err("Audio: streams cannot be preloaded".into());
        }
        self.retired = None;
        self.queued = Some(Track::new(asset));
        Ok(())
    }
    pub fn clear_queue(&mut self) -> Result<(), String> {
        self.editable()?;
        self.queued = None;
        Ok(())
    }
    fn promote(&mut self) {
        self.retired = std::mem::replace(&mut self.track, self.queued.take());
        self.track_id = self.track_id.wrapping_add(1);
        self.fade = None;
        self.clear_loop();
    }
    fn ready(&self) -> Option<usize> {
        self.queued
            .as_ref()?
            .asset
            .samples()
            .map(|v| v.len())
            .filter(|n| *n > 0)
    }
    fn remaining(&self) -> Option<usize> {
        let track = self.track.as_ref()?;
        Some(track.asset.samples()?.len().saturating_sub(track.at))
    }
    fn overlap(&self, length: usize) -> usize {
        ((self.rate as f64 * self.crossfade).round() as usize).min(length)
    }
    fn start_fade(&mut self, length: usize) {
        self.clear_loop();
        if length == 0 {
            self.promote();
        } else {
            self.fade = Some(Fade { length, done: 0 });
        }
    }
    pub fn transition(&mut self) -> Result<(), String> {
        self.editable()?;
        let ready = self.ready().ok_or("Audio: next clip is not ready")?;
        let left = self
            .remaining()
            .ok_or("Audio: decoded local clip required")?;
        self.start_fade(left.min(self.overlap(ready)));
        Ok(())
    }

    /// No I/O, memory allocation or JS callbacks here. None is a stopped or
    /// waiting transport, distinct from an actual all-zero PCM frame.
    pub fn pull_for_output(&mut self, preroll: usize) -> Option<Frame> {
        if self.paused {
            return None;
        }
        if self.region.is_none()
            && self.fade.is_none()
            && let Some(ready) = self.ready()
            && let Some(left) = self.remaining()
            && left <= self.overlap(ready)
        {
            self.start_fade(left);
        }
        let track = self.track.as_mut()?;
        let mut frame = track.take(preroll)?;
        if let Some(r) = self.region
            && track.at == r.end
        {
            track.at = r.start;
            self.wraps = self.wraps.saturating_add(1);
        }
        if let Some(fade) = &mut self.fade {
            // Both lengths were bounded by the two ready PCM slices. The
            // endpoints are exact even for a one-frame overlap.
            let incoming = self.queued.as_mut()?.take(preroll)?;
            if fade.done + 1 == fade.length {
                frame = incoming;
                self.promote();
            } else {
                if fade.done > 0 {
                    let phase =
                        fade.done as f32 / (fade.length - 1) as f32 * std::f32::consts::FRAC_PI_2;
                    let (fade_in, fade_out) = phase.sin_cos();
                    for i in 0..2 {
                        frame[i] = frame[i] * fade_out + incoming[i] * fade_in;
                    }
                }
                fade.done += 1;
            }
        }
        let out = self
            .effects
            .process(frame)
            .map(|v| (v * self.volume).clamp(-1., 1.));
        self.peak = self.peak.max(out[0].abs()).max(out[1].abs());
        Some(out)
    }
    #[cfg(test)]
    pub fn pull(&mut self) -> Option<Frame> {
        self.pull_for_output(stream_preroll(self.rate, 0))
    }
    #[cfg(test)]
    pub fn next(&mut self) -> Frame {
        self.pull().unwrap_or([0.; 2])
    }

    pub fn status(&mut self) -> AudioStatus {
        self.retired = None;
        let rate = self.rate.max(1) as f64;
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
            track_id: self.track_id,
            looping: self.region.is_some(),
            loop_count: self.wraps,
            loop_start: self.region.map_or(0., |r| r.start as f64 / rate),
            loop_end: self.region.map_or(0., |r| r.end as f64 / rate),
            queue_state: "empty".into(),
            queue_error: String::new(),
            next_duration: 0.,
            crossfade: self.crossfade,
            transitioning: self.fade.is_some(),
            fade_progress: self
                .fade
                .as_ref()
                .map_or(0., |f| f.done as f64 / f.length as f64),
            mix: self.effects.settings,
            output_buffered: 0.,
        };
        if let Some(next) = &self.queued {
            status.queue_state = if let Some(err) = next.asset.error() {
                status.queue_error = err.to_owned();
                "error"
            } else if let Some(samples) = next.asset.samples() {
                status.next_duration = samples.len() as f64 / rate;
                if samples.is_empty() {
                    status.queue_error = "Audio: empty clip".into();
                    "error"
                } else if self.fade.is_some() {
                    "fading"
                } else {
                    "ready"
                }
            } else {
                "loading"
            }
            .into();
        }
        if let Some(track) = &self.track {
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
            } else if track.finished()
                && !matches!(status.queue_state.as_str(), "loading" | "ready")
            {
                "ended"
            } else if self.paused {
                "paused"
            } else if (!status.streaming && !status.seekable) || track.finished() {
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
