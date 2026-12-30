//! A desktop audio deck. Nothing is opened until an explicit play request.
mod decode;
mod device;
mod effects;
mod mixer;
mod source;

use device::{Output, Shared};
use effects::AudioMix;
use mixer::Mixer;
use nsh_core::prelude::*;
use source::{Asset, Input};
use std::sync::{Arc, Mutex, MutexGuard};

type Frame = [f32; 2];
static OPENINGS: crate::background::Limit = crate::background::Limit::new("Audio", 2);

/// Timing values are seconds. Duration is unknown for a forward-only stream.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AudioStatus {
    pub state: String,
    pub error: String,
    pub position: f64,
    pub duration: f64,
    pub buffered: f64,
    pub volume: f64,
    pub peak: f64,
    pub rate: u32,
    pub seekable: bool,
    pub streaming: bool,
    pub track_id: u32,
    pub looping: bool,
    pub loop_start: f64,
    pub loop_end: f64,
    pub loop_count: u32,
    pub queue_state: String,
    pub queue_error: String,
    pub next_duration: f64,
    pub crossfade: f64,
    pub transitioning: bool,
    pub fade_progress: f64,
    pub mix: AudioMix,
    /// Seconds of rendered audio waiting for the device callback.
    pub output_buffered: f64,
}

/// Lazy audio player. Call dispose() when leaving the page.
#[class]
pub struct AudioDeck {
    mix: Shared,
    output: Option<Output>,
    device_error: bool,
    request: u64,
}

impl AudioDeck {
    fn lock(&self) -> Result<MutexGuard<'_, Mixer>, String> {
        self.mix
            .lock()
            .map_err(|_| "Audio: mixer unavailable".into())
    }

    fn begin(&mut self) -> u64 {
        self.check_output();
        self.request = self.request.wrapping_add(1);
        self.request
    }

    fn start(&mut self, input: Result<Input, String>, streaming: bool) -> Result<(), String> {
        self.begin();
        let input = input?;
        let mut candidate = self.output.is_none().then(device::open).transpose()?;
        self.commit(&mut candidate, input, streaming)
    }

    // Record intent in the JS call, before NSH polls the future. A same-turn
    // stop(), dispose() or newer play must win even if no worker ran yet.
    fn start_later(
        this: Instance<Self>,
        input: Result<Input, String>,
        streaming: bool,
    ) -> Result<Later<()>, String> {
        if this.is_disposed() {
            return Err("Audio: deck disposed".into());
        }
        let request = this.with_mut(Self::begin);
        let input = input?;
        Ok(Later::new(Self::prepare(
            this,
            request,
            input,
            streaming,
            OPENINGS.run(device::open),
        )))
    }

    async fn prepare(
        this: Instance<Self>,
        request: u64,
        input: Input,
        streaming: bool,
        open: impl Future<Output = Result<Output, String>>,
    ) -> Result<(), String> {
        let cancelled = || this.is_disposed() || this.with(|deck| deck.request != request);
        if cancelled() {
            return Err("Audio: playback cancelled".into());
        }
        let mut candidate = if this.with(|deck| deck.output.is_none()) {
            let result = open.await;
            if cancelled() {
                // Supersession also wins over an error from a stale driver.
                if let Ok(output) = result {
                    output.discard().await;
                }
                return Err("Audio: playback cancelled".into());
            }
            Some(result?)
        } else {
            None
        };
        let result = this.with_mut(|deck| deck.commit(&mut candidate, input, streaming));
        // A failed decoder reservation must not join a driver on the engine.
        if let Some(output) = candidate {
            output.discard().await;
        }
        result
    }

    fn commit(
        &mut self,
        candidate: &mut Option<Output>,
        input: Input,
        streaming: bool,
    ) -> Result<(), String> {
        // Only an accepted request may attach to the mixer or start reading a source.
        // Commit the new device only after the decoder has acquired a slot.
        if let Some(output) = candidate {
            output.connect(self.mix.clone())?;
        }
        let rate = self.lock()?.rate;
        let asset = Asset::start(input, rate, streaming)?;
        let previous = {
            let mut mixer = self.lock()?;
            let previous = mixer.replace(Some(asset));
            if let Some(output) = &self.output {
                output.flush();
                output.pause(false);
            }
            previous
        };
        drop(previous);
        if candidate.is_some() {
            self.output = candidate.take();
        }
        self.device_error = false;
        Ok(())
    }

    fn check_output(&mut self) {
        if self.output.as_mut().is_some_and(Output::failed) {
            self.stop();
            self.device_error = true;
        }
    }
}

#[class]
impl AudioDeck {
    pub fn new() -> Self {
        Self {
            mix: Arc::new(Mutex::new(Mixer::new(0))),
            output: None,
            device_error: false,
            request: 0,
        }
    }
    /// Decode a local clip for random access, then start playback.
    pub fn play_file(&mut self, sys: System, path: String) -> Result<(), String> {
        self.start(Input::file(&sys, &path), false)
    }
    /// Play a long recording sequentially with a three-second decoder queue plus the device queue.
    pub fn stream_file(&mut self, sys: System, path: String) -> Result<(), String> {
        self.start(Input::file(&sys, &path), true)
    }
    /// Read a direct, non-redirecting HTTP(S) response as it arrives.
    pub fn play_url(&mut self, sys: System, url: String) -> Result<(), String> {
        self.start(Input::network(&sys, &url), true)
    }
    /// Start a local clip. Open the device on a worker and resolve when decoding starts.
    pub fn play_file_async(
        this: Instance<Self>,
        sys: System,
        path: String,
    ) -> Result<Later<()>, String> {
        Self::start_later(this, Input::file(&sys, &path), false)
    }
    /// Start a sequential local stream with background device initialization.
    pub fn stream_file_async(
        this: Instance<Self>,
        sys: System,
        path: String,
    ) -> Result<Later<()>, String> {
        Self::start_later(this, Input::file(&sys, &path), true)
    }
    /// Start a direct HTTP(S) stream with background device initialization.
    pub fn play_url_async(
        this: Instance<Self>,
        sys: System,
        url: String,
    ) -> Result<Later<()>, String> {
        Self::start_later(this, Input::network(&sys, &url), true)
    }
    pub fn pause(&self) -> Result<(), String> {
        let mut mixer = self.lock()?;
        if mixer.track.is_none() {
            return Err("Audio: no track".into());
        }
        if let Some(output) = &self.output {
            output.pause(true);
        }
        mixer.paused = true;
        Ok(())
    }
    /// Resume paused playback, or replay a finished local clip.
    pub fn resume(&self) -> Result<(), String> {
        let mut mixer = self.lock()?;
        let pending = self.output.as_ref().is_some_and(|o| o.pending() > 0);
        mixer.resume_pending(pending)?;
        if let Some(output) = &self.output {
            output.pause(false);
        }
        Ok(())
    }
    /// Jump within a decoded file, in seconds.
    pub fn seek(&self, seconds: f64) -> Result<(), String> {
        let mut mixer = self.lock()?;
        mixer.seek(seconds)?;
        if let Some(output) = &self.output {
            output.flush();
        }
        Ok(())
    }
    /// Linear output gain from 0 to 1.
    pub fn set_volume(&self, volume: f64) -> Result<(), String> {
        self.lock()?.volume(volume)
    }
    /// Repeat a complete, decoded local clip.
    pub fn loop_all(&self) -> Result<(), String> {
        self.lock()?.loop_all()
    }
    /// Set a sample-rounded loop in seconds, inclusive start and exclusive end.
    pub fn set_loop(&self, start: f64, end: f64) -> Result<(), String> {
        let mut mix = self.lock()?;
        let old = mix.track.as_ref().map(|t| t.at);
        mix.loop_range(start, end)?;
        if old != mix.track.as_ref().map(|t| t.at)
            && let Some(output) = &self.output
        {
            output.flush();
        }
        Ok(())
    }
    /// End looping without interrupting the current pass.
    pub fn clear_loop(&self) -> Result<(), String> {
        self.lock()?.clear_loop();
        Ok(())
    }
    /// Preload a second local clip on an independent decoder. Replaces any pending item.
    pub fn queue_file(&mut self, sys: System, path: String) -> Result<(), String> {
        self.check_output();
        let input = Input::file(&sys, &path)?;
        let mut mixer = self.lock()?;
        mixer.can_queue()?;
        let asset = Asset::start(input, mixer.rate, false)?;
        mixer.queue(asset)
    }
    /// Release the pending clip before a transition starts.
    pub fn clear_queue(&self) -> Result<(), String> {
        self.lock()?.clear_queue()
    }
    /// Equal-power overlap in seconds (0 to 30). Zero joins the clips directly.
    pub fn set_crossfade(&self, seconds: f64) -> Result<(), String> {
        self.lock()?.set_crossfade(seconds)
    }
    /// Start a ready transition now. Explicit transitions take precedence over a loop.
    pub fn transition(&self) -> Result<(), String> {
        self.lock()?.transition()
    }
    /// Replace all stereo and echo parameters atomically.
    pub fn set_mix(&self, settings: AudioMix) -> Result<(), String> {
        self.lock()?.effects.set(settings)
    }
    /// Restore the original stereo signal and clear echoes without changing volume.
    pub fn reset_mix(&self) -> Result<(), String> {
        self.lock()?.effects.reset();
        Ok(())
    }
    /// Cancel both decoders and release the device.
    pub fn stop(&mut self) {
        self.request = self.request.wrapping_add(1);
        let old = self
            .mix
            .lock()
            .ok()
            .and_then(|mut mixer| mixer.replace(None));
        drop(old);
        self.output = None;
        self.device_error = false;
    }
    /// Snapshot of the output clock and peak since the preceding snapshot.
    pub fn status(&mut self) -> Result<AudioStatus, String> {
        self.check_output();
        let mut mix = self.lock()?;
        let mut status = mix.status();
        if let Some(output) = &self.output {
            if status.state == "error" {
                output.flush();
            }
            status.output_buffered = output.pending() as f64 / mix.rate as f64;
            if matches!(status.state.as_str(), "ended" | "buffering") && status.output_buffered > 0.
            {
                status.state = if mix.paused { "paused" } else { "playing" }.into();
            }
        } else {
            status.rate = 0;
        }
        if self.device_error {
            status.state = "error".into();
            status.error = "Audio: output device interrupted, reopen source".into();
        }
        Ok(status)
    }
}
impl Drop for AudioDeck {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod continuity;
