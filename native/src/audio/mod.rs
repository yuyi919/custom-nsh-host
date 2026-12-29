//! A desktop audio deck. Nothing is opened until an explicit play request.
mod decode;
mod device;
mod mixer;
mod source;

use device::{Output, Shared};
use mixer::Mixer;
use nsh_core::prelude::*;
use source::{Asset, Input};
use std::sync::{Arc, Mutex, MutexGuard};

type Frame = [f32; 2];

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
}

/// Lazy audio player. Call dispose() when leaving the page.
#[class]
pub struct AudioDeck {
    mix: Shared,
    output: Option<Output>,
    device_error: bool,
}

impl AudioDeck {
    fn lock(&self) -> Result<MutexGuard<'_, Mixer>, String> {
        self.mix
            .lock()
            .map_err(|_| "Audio: mixer unavailable".into())
    }

    fn start(&mut self, input: Input, streaming: bool) -> Result<(), String> {
        self.check_output();
        // Commit the new device only after the decoder has acquired a slot.
        // A busy/error return must not leave an idle device or replace a track.
        let candidate = if self.output.is_none() {
            Some(device::open(self.mix.clone())?)
        } else {
            None
        };
        let rate = self.lock()?.rate;
        let asset = Asset::start(input, rate, streaming)?;
        let previous = self.lock()?.replace(Some(asset));
        drop(previous);
        if candidate.is_some() {
            self.output = candidate;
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
        }
    }
    /// Decode a local clip for random access, then start playback.
    pub fn play_file(&mut self, sys: System, path: String) -> Result<(), String> {
        self.start(Input::file(&sys, &path)?, false)
    }
    /// Play a long recording sequentially using at most three seconds of queued audio.
    pub fn stream_file(&mut self, sys: System, path: String) -> Result<(), String> {
        self.start(Input::file(&sys, &path)?, true)
    }
    /// Read a direct, non-redirecting HTTP(S) response as it arrives.
    pub fn play_url(&mut self, sys: System, url: String) -> Result<(), String> {
        self.start(Input::network(&sys, &url)?, true)
    }
    pub fn pause(&self) -> Result<(), String> {
        let mut mixer = self.lock()?;
        if mixer.track.is_none() {
            return Err("Audio: no track".into());
        }
        mixer.paused = true;
        Ok(())
    }
    /// Resume paused playback, or replay a finished local clip.
    pub fn resume(&self) -> Result<(), String> {
        self.lock()?.resume()
    }
    /// Jump within a decoded file, in seconds.
    pub fn seek(&self, seconds: f64) -> Result<(), String> {
        self.lock()?.seek(seconds)
    }
    /// Linear output gain from 0 to 1.
    pub fn set_volume(&self, volume: f64) -> Result<(), String> {
        self.lock()?.volume(volume)
    }
    /// Cancel the active decoder and release the device.
    pub fn stop(&mut self) {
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
        let mut status = self.lock()?.status();
        if self.output.is_none() {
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
