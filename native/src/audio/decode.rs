//! File/network I/O, demuxing, conversion and resampling run on a decoder worker.
use super::Frame;
use std::{
    io,
    sync::atomic::{AtomicBool, Ordering},
};
use symphonia::core::{
    audio::SampleBuffer,
    errors::Error,
    formats::FormatOptions,
    io::{MediaSource, MediaSourceStream},
    meta::{Limit, MetadataOptions},
    probe::Hint,
};

/// Keep the fractional phase and previous sample across packet boundaries.
/// The phase is a rational number: long streams never accumulate clock drift.
struct Resampler {
    input_rate: u64,
    output_rate: u64,
    phase: u64,
    previous: Option<Frame>,
}

impl Resampler {
    fn new(input_rate: u32, output_rate: u32) -> Self {
        Self {
            input_rate: input_rate.into(),
            output_rate: output_rate.into(),
            phase: 0,
            previous: None,
        }
    }

    fn push(
        &mut self,
        frame: Frame,
        emit: &mut impl FnMut(Frame) -> Result<(), String>,
    ) -> Result<(), String> {
        let Some(a) = self.previous.replace(frame) else {
            return Ok(());
        };
        while self.phase < self.output_rate {
            let t = self.phase as f32 / self.output_rate as f32;
            emit([a[0] + (frame[0] - a[0]) * t, a[1] + (frame[1] - a[1]) * t])?;
            self.phase += self.input_rate;
        }
        self.phase -= self.output_rate;
        Ok(())
    }

    fn finish(mut self, emit: &mut impl FnMut(Frame) -> Result<(), String>) -> Result<(), String> {
        let last = self.previous.ok_or("Audio: empty track")?;
        self.push(last, emit)
    }
}

fn clean(v: f32) -> f32 {
    if v.is_finite() { v.clamp(-4., 4.) } else { 0. }
}

pub(super) fn decode(
    source: Box<dyn MediaSource>,
    ext: &str,
    rate: u32,
    cancel: &AtomicBool,
    mut emit: impl FnMut(Frame) -> Result<(), String>,
) -> Result<(), String> {
    let stream = MediaSourceStream::new(source, Default::default());
    let mut hint = Hint::new();
    if !ext.is_empty() {
        hint.with_extension(ext);
    }
    let options = FormatOptions {
        enable_gapless: true,
        ..Default::default()
    };
    let meta = MetadataOptions {
        limit_metadata_bytes: Limit::Maximum(1024 * 1024),
        limit_visual_bytes: Limit::Maximum(0),
    };
    let mut format = symphonia::default::get_probe()
        .format(&hint, stream, &options, &meta)
        .map_err(|_| "Audio: unreadable format or invalid stream header")?
        .format;
    let (id, mut decoder) = format
        .tracks()
        .iter()
        .find_map(|track| {
            symphonia::default::get_codecs()
                .make(&track.codec_params, &Default::default())
                .ok()
                .map(|codec| (track.id, codec))
        })
        .ok_or("Audio: no supported audio track")?;
    let mut converter: Option<Resampler> = None;
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err("Audio: cancelled".into());
        }
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(Error::IoError(e)) if e.kind() == io::ErrorKind::UnexpectedEof => break,
            Err(_) => return Err("Audio: stream interrupted or invalid packet".into()),
        };
        while !format.metadata().is_latest() {
            format.metadata().pop();
        }
        if packet.track_id() != id {
            continue;
        }
        let data = decoder
            .decode(&packet)
            .map_err(|_| "Audio: corrupt or unsupported data")?;
        let spec = *data.spec();
        let channels = spec.channels.count();
        if !(1..=8).contains(&channels)
            || !(4000..=384000).contains(&spec.rate)
            || data.capacity() > 1_048_576
        {
            return Err("Audio: unsupported sample rate, channel count or packet size".into());
        }
        let resampler = converter.get_or_insert_with(|| Resampler::new(spec.rate, rate));
        if resampler.input_rate != u64::from(spec.rate) {
            return Err("Audio: sample rate changed".into());
        }
        let mut pcm = SampleBuffer::<f32>::new(data.capacity() as u64, spec);
        pcm.copy_interleaved_ref(data);
        for frame in pcm.samples().chunks_exact(channels) {
            let mut stereo = [clean(frame[0]), clean(frame[1 % channels])];
            if channels > 2 {
                let center =
                    frame[2..].iter().map(|&v| clean(v)).sum::<f32>() / (channels - 2) as f32;
                stereo = stereo.map(|v| v * 0.67 + center * 0.33);
            }
            resampler.push(stereo, &mut emit)?;
        }
    }
    converter
        .ok_or("Audio: no decodable samples")?
        .finish(&mut emit)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rational_phase_survives_packet_boundaries() {
        for (from, to, n) in [
            (44_100, 48_000, 4410),
            (48_000, 44_100, 4800),
            (8_000, 48_000, 80),
            (48_000, 48_000, 15),
        ] {
            let mut out = Vec::new();
            let mut r = Resampler::new(from, to);
            let mut save = |frame: Frame| {
                out.push(frame[0]);
                Ok(())
            };
            for i in 0..n {
                r.push([i as f32; 2], &mut save).unwrap();
            }
            r.finish(&mut save).unwrap();
            assert_eq!(out.len(), (n * to / from) as usize);
            for (j, x) in out.iter().enumerate() {
                let want = (j as f32 * from as f32 / to as f32).min((n - 1) as f32);
                assert!((x - want).abs() < 0.001);
            }
        }
    }
}
