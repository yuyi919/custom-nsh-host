use super::{
    Frame,
    mixer::{Mixer, stream_preroll},
};
use cpal::{
    Device, ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use crossbeam_queue::ArrayQueue;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::thread;
use std::time::{Duration, Instant};

pub(super) type Shared = Arc<Mutex<Mixer>>;

// The CPAL callback never locks the transport, allocates, or calls JavaScript.
// A bounded queue decouples its deadline from UI status reads and decoder work.
struct Frames {
    data: ArrayQueue<Frame>,
    target: AtomicUsize,
    paused: AtomicBool,
    ready: AtomicBool,
    stop: AtomicBool,
}
impl Frames {
    fn new(rate: usize) -> Self {
        Self {
            data: ArrayQueue::new(rate / 2),
            target: AtomicUsize::new(rate / 40),
            paused: AtomicBool::new(false),
            ready: AtomicBool::new(false),
            stop: AtomicBool::new(false),
        }
    }
    fn flush(&self) {
        self.ready.store(false, Ordering::Release);
        while self.data.pop().is_some() {}
    }
    // Always re-evaluate readiness under the same lock used by seek/replace.
    // The hardware can lower its block size after the producer has prefilled.
    fn fill(&self, mixer: &mut Mixer) -> bool {
        if mixer.failed() {
            self.flush();
            return true;
        }
        if self.paused.load(Ordering::Acquire) {
            return true;
        }
        let target = self.target.load(Ordering::Relaxed);
        let queued = self.data.len();
        // After EOF or starvation, a new batch must prefill from scratch.
        if queued == 0 {
            self.ready.store(false, Ordering::Release);
        }
        // A momentarily empty decoder isn't an audible stall if the FIFO
        // still covers it. Accept late packets until output really runs dry.
        let preroll = if self.ready.load(Ordering::Acquire) {
            0
        } else {
            stream_preroll(mixer.rate, target)
        };
        let available = target.saturating_sub(queued);
        let mut idle = available == 0;
        for _ in 0..available.min(256) {
            let Some(frame) = mixer.pull_for_output(preroll) else {
                idle = true;
                break;
            };
            // Single producer. The callback can only free more space.
            self.data.push(frame).expect("reserved audio queue space");
        }
        if mixer.failed() {
            self.flush();
            return true;
        }
        if self.data.len() >= target || (idle && !self.data.is_empty()) {
            self.ready.store(true, Ordering::Release);
        }
        idle
    }
    fn render(&self, mix: &Shared) {
        while !self.stop.load(Ordering::Acquire) {
            let idle = {
                let Ok(mut mixer) = mix.lock() else { return };
                self.fill(&mut mixer)
            };
            if idle {
                thread::park_timeout(Duration::from_millis(
                    if self.data.is_empty() || self.paused.load(Ordering::Relaxed) {
                        5
                    } else {
                        1
                    },
                ));
            }
        }
    }
    // A device can request several blocks back-to-back at startup or after
    // an underrun. Size the queue before spawning the producer and adapt
    // again when a callback reports a different block size.
    fn size_for(&self, block: usize, rate: usize) {
        let target = block
            .saturating_mul(3)
            .saturating_add(rate / 100)
            .clamp(rate / 50, self.data.capacity());
        self.target.store(target, Ordering::Relaxed);
    }

    fn consume<T: SizedSample + FromSample<f32>>(
        &self,
        data: &mut [T],
        channels: usize,
        rate: usize,
    ) {
        let block = data.len() / channels;
        self.size_for(block, rate);
        // Never splice fresh PCM into the silent tail of a short callback.
        let available = block.min(self.data.len());
        if !self.ready.load(Ordering::Acquire) || self.paused.load(Ordering::Acquire) {
            data.fill(T::from_sample(0.));
            return;
        }
        for index in 0..available {
            let start = index * channels;
            let Some([left, right]) = self.data.pop() else {
                // A seek or replacement flushed the buffered track.
                data[start..].fill(T::from_sample(0.));
                return;
            };
            let frame = &mut data[start..start + channels];
            if channels == 1 {
                frame[0] = sample((left + right) * 0.5);
            } else {
                frame[0] = sample(left);
                frame[1] = sample(right);
                frame[2..].fill(T::from_sample(0.));
            }
        }
        data[available * channels..].fill(T::from_sample(0.));
    }
}
pub(super) struct Output {
    rate: u32,
    frames: Arc<Frames>,
    renderer: Option<thread::JoinHandle<()>>,
    _stream: Stream,
    failed: Arc<AtomicBool>,
    ticks: Arc<AtomicUsize>,
    last_tick: usize,
    last_output: Instant,
}
impl Drop for Output {
    fn drop(&mut self) {
        self.frames.stop.store(true, Ordering::Release);
        if let Some(render) = self.renderer.take() {
            render.thread().unpark();
            let _ = render.join();
        }
    }
}
impl Output {
    // A new stream outputs silence until the engine has checked that its
    // request still owns the deck. A stale device never sees the live mix.
    pub fn connect(&mut self, mix: Shared) -> Result<(), String> {
        mix.lock()
            .map_err(|_| "Audio: mixer unavailable")?
            .configure(self.rate);
        let output = self.frames.clone();
        self.renderer = Some(
            thread::Builder::new()
                .name("nsh-audio-mix".into())
                .spawn(move || output.render(&mix))
                .map_err(|_| "Audio: cannot start mixer")?,
        );
        Ok(())
    }

    pub async fn discard(self) {
        // A renderer may already be attached. Prevent it from consuming a
        // subsequent track while the worker tears down this idle stream.
        self.pause(true);
        let _ = nsh_core::prelude::blocking(move || drop(self)).await;
    }

    pub fn pending(&self) -> usize {
        self.frames.data.len()
    }
    pub fn flush(&self) {
        self.frames.flush();
    }
    pub fn pause(&self, paused: bool) {
        self.frames.paused.store(paused, Ordering::Release);
        if let Some(render) = &self.renderer {
            render.thread().unpark();
        }
    }

    pub fn failed(&mut self) -> bool {
        let ticks = self.ticks.load(Ordering::Relaxed);
        if self.last_tick != ticks {
            self.last_tick = ticks;
            self.last_output = Instant::now();
        }
        self.renderer.as_ref().is_none_or(|v| v.is_finished())
            || self.failed.load(Ordering::Acquire)
            || self.last_output.elapsed() > Duration::from_secs(5)
    }
}

// The dasp conversion contract is [-1, 1). In particular, handing
// exactly +1 to its I24 conversion can wrap the sign in WASAPI.
fn sample<T: SizedSample + FromSample<f32>>(v: f32) -> T {
    T::from_sample(v.clamp(-1.0, 1.0f32.next_down()))
}

fn stream<T: SizedSample + FromSample<f32>>(
    device: &Device,
    config: StreamConfig,
) -> Result<Output, String> {
    let channels = usize::from(config.channels);
    let failed = Arc::new(AtomicBool::new(false));
    let signal = failed.clone();
    let ticks = Arc::new(AtomicUsize::new(0));
    let tick = ticks.clone();
    let rate = config.sample_rate as usize;
    let frames = Arc::new(Frames::new(rate));
    let fifo = frames.clone();
    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [T], _| {
                tick.fetch_add(1, Ordering::Relaxed);
                fifo.consume(data, channels, rate);
            },
            move |error| {
                // ALSA can recover from underruns and transient avail_delay
                // errors. Only immediate terminal errors or an actually stalled
                // output clock should tear down the decoder and device.
                if matches!(
                    error.kind(),
                    ErrorKind::DeviceNotAvailable
                        | ErrorKind::StreamInvalidated
                        | ErrorKind::PermissionDenied
                ) {
                    signal.store(true, Ordering::Release);
                }
            },
            None,
        )
        .map_err(|e| format!("Audio: cannot open output ({:?})", e.kind()))?;
    if let Ok(period) = stream.buffer_size()
        && period > 0
    {
        frames.size_for(period as usize, rate);
    }
    stream.play().map_err(|_| "Audio: cannot start output")?;
    Ok(Output {
        rate: rate as u32,
        frames,
        renderer: None,
        _stream: stream,
        failed,
        ticks,
        last_tick: 0,
        last_output: Instant::now(),
    })
}

pub(super) fn open() -> Result<Output, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("Audio: no default output device")?;
    let config = device
        .default_output_config()
        .map_err(|_| "Audio: output configuration unavailable")?;
    let format = config.sample_format();
    #[cfg(target_os = "linux")]
    let supported = *config.buffer_size();
    let config: StreamConfig = config.into();
    if !(8000..=384000).contains(&config.sample_rate) || config.channels == 0 {
        return Err("Audio: invalid output configuration".into());
    }
    macro_rules! dispatch{
        ($config:expr; $($name:ident:$ty:ty),*)=>{match format {
            $(SampleFormat::$name=>stream::<$ty>(&device,$config),)*
            _=>Err("Audio: unsupported output format".into())
        }}
    }
    let start = |candidate| dispatch!(candidate; F32:f32,F64:f64,I8:i8,I16:i16,I24:cpal::I24,I32:i32,I64:i64,U8:u8,U16:u16,U24:cpal::U24,U32:u32,U64:u64);
    // Some ALSA/PulseAudio defaults give us only about 10 ms between
    // callbacks. Request a music-playback period instead of that low latency
    // on Linux. A driver can negotiate a shorter period or reject it entirely.
    #[cfg(target_os = "linux")]
    if let cpal::SupportedBufferSize::Range { min, max } = supported {
        let period = config.sample_rate * 80 / 1000;
        if (min..=max).contains(&period)
            && let Ok(output) = start(StreamConfig {
                buffer_size: cpal::BufferSize::Fixed(period),
                ..config
            })
        {
            return Ok(output);
        }
    }
    start(config)
}

#[test]
fn full_scale_i24_never_wraps_the_sign() {
    assert_eq!(sample::<cpal::I24>(1.0).inner(), 8_388_607);
    assert_eq!(sample::<cpal::I24>(-1.0).inner(), -8_388_608);
    assert_eq!(sample::<cpal::U24>(1.0).inner(), 16_777_215);
}

#[test]
fn callback_keeps_rendered_frames_while_control_lock_is_busy() {
    let mix = Arc::new(Mutex::new(Mixer::new(8000)));
    {
        let mut engine = mix.lock().unwrap();
        engine.volume(1.).unwrap();
        engine.replace(Some(super::Asset::clip(vec![[0.25, -0.5], [-0.25, 0.5]])));
        engine.loop_all().unwrap();
    }
    let frames = Arc::new(Frames::new(8000));
    let cloned = frames.clone();
    let controller = mix.clone();
    let worker = thread::spawn(move || cloned.render(&controller));
    let deadline = Instant::now() + Duration::from_secs(2);
    while !frames.ready.load(Ordering::Acquire) {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    }
    {
        let _control = mix.lock().unwrap();
        let mut stereo = [0f32; 128];
        frames.consume(&mut stereo, 2, 8000);
        for &pair in stereo.as_chunks::<4>().0 {
            assert_eq!(pair, [0.25, -0.5, -0.25, 0.5]);
        }
        let pending = frames.data.len();
        frames.paused.store(true, Ordering::Release);
        frames.consume(&mut stereo, 2, 8000);
        assert_eq!(stereo, [0.; 128]);
        assert_eq!(pending, frames.data.len());
        frames.flush();
        assert_eq!(frames.data.len(), 0);
        frames.stop.store(true, Ordering::Release);
    }
    worker.join().unwrap();
}

#[test]
fn smaller_callback_can_arm_an_already_full_queue() {
    let frames = Frames::new(48000);
    let mut mix = Mixer::new(48000);
    mix.replace(Some(super::Asset::clip(vec![[0.5; 2]; 4000])));
    for _ in 0..4 {
        assert!(!frames.fill(&mut mix));
    }
    assert_eq!(frames.data.len(), 1024);
    assert!(!frames.ready.load(Ordering::Acquire));
    let mut block = [0f32; 256];
    frames.consume(&mut block, 2, 48000);
    assert_eq!(frames.target.load(Ordering::Acquire), 960);
    assert!(frames.fill(&mut mix));
    frames.consume(&mut block, 2, 48000);
    assert!(block.iter().all(|v| *v > 0.));
}

#[test]
fn failed_stream_discards_output_even_when_paused_or_full() {
    for paused in [true, false] {
        let frames = Frames::new(8000);
        let mut mix = Mixer::new(8000);
        let stream = super::Asset::fixture(true, None);
        for _ in 0..8000 {
            stream.queue.as_ref().unwrap().push([0.75; 2]).unwrap();
        }
        mix.replace(Some(stream.clone()));
        frames.fill(&mut mix);
        assert_eq!(frames.data.len(), 200);
        frames.paused.store(paused, Ordering::Release);
        mix.paused = paused;
        stream.result.set(Err("stream closed".into())).unwrap();
        assert!(mix.resume_pending(true).is_err());
        frames.fill(&mut mix);
        assert!(frames.data.is_empty());
        assert!(!frames.ready.load(Ordering::Acquire));
    }
}

#[test]
fn startup_fills_before_a_burst_of_large_callbacks() {
    let frames = Frames::new(48_000);
    let mut mix = Mixer::new(48_000);
    mix.volume(1.).unwrap();
    mix.replace(Some(super::Asset::clip(vec![[0.25, -0.25]; 16_000])));
    frames.size_for(2560, 48_000);
    for _ in 0..20 {
        frames.fill(&mut mix);
    }
    assert!(!frames.ready.load(Ordering::Acquire));
    while !frames.fill(&mut mix) {}
    assert!(frames.ready.load(Ordering::Acquire));
    let mut data = [0f32; 5120];
    for _ in 0..3 {
        frames.consume(&mut data, 2, 48_000);
        assert!(data.as_chunks::<2>().0.iter().all(|&v| v == [0.25, -0.25]));
    }
    assert_eq!(frames.data.len(), 480);
}

#[test]
fn replay_after_an_exact_or_short_tail_rearms_the_queue() {
    for length in [2560, 1829] {
        let frames = Frames::new(48_000);
        frames.size_for(2560, 48_000);
        let mut mix = Mixer::new(48_000);
        mix.volume(1.).unwrap();
        mix.replace(Some(super::Asset::clip(vec![[0.25; 2]; length])));
        let mut data = [1f32; 5120];
        for pass in 0..2 {
            if pass > 0 {
                mix.resume().unwrap();
                assert!(!frames.fill(&mut mix));
                frames.consume(&mut data, 2, 48_000);
                assert_eq!(data, [0.; 5120]);
                assert_eq!(frames.data.len(), 256);
            }
            while !frames.fill(&mut mix) {}
            frames.consume(&mut data, 2, 48_000);
            assert!(data[..2 * length].iter().all(|v| *v == 0.25));
            assert!(data[2 * length..].iter().all(|v| *v == 0.0));
            assert!(frames.data.is_empty());
        }
    }
}

#[cfg(test)]
mod live {
    use super::*;
    use crate::audio::Asset;

    const RATE: usize = 8_000;
    const PCM: Frame = [0.25, -0.25];

    fn stream(block: usize) -> (Frames, Mixer, Arc<Asset>) {
        let frames = Frames::new(RATE);
        frames.size_for(block, RATE);
        let mut mix = Mixer::new(RATE as u32);
        mix.volume(1.).unwrap();
        let source = Asset::fixture(true, None);
        mix.replace(Some(source.clone()));
        (frames, mix, source)
    }

    #[test]
    fn real_time_packets_keep_the_device_and_decoder_running() {
        // Time is measured in sample frames. The two clocks are independent:
        // network packets arrive every 100 or 250 ms; callbacks need not align.
        for block in [80, 427, 1280] {
            for packet in [RATE / 10, RATE / 4] {
                let (frames, mut mix, source) = stream(block);
                let queue = source.queue.as_ref().unwrap();
                let mut samples = vec![0f32; 2 * block];
                let mut sent = 0;
                let mut started = false;
                for now in (0..6 * RATE).step_by(block) {
                    while sent <= now {
                        for _ in 0..packet {
                            queue.push(PCM).unwrap();
                        }
                        sent += packet;
                    }
                    while !frames.fill(&mut mix) {}
                    if !started && !frames.ready.load(Ordering::Acquire) {
                        assert!(now < RATE + block, "excessive startup delay");
                        continue;
                    }
                    started = true;
                    assert_eq!(
                        mix.status().state,
                        "playing",
                        "false rebuffer, block={block}, packet={packet}, t={now}"
                    );
                    frames.consume(&mut samples, 2, RATE);
                    assert!(
                        samples.as_chunks::<2>().0.iter().all(|frame| *frame == PCM),
                        "device gap, block={block}, packet={packet}, t={now}"
                    );
                }
                assert!(started);
            }
        }
    }

    #[test]
    fn a_late_packet_can_use_the_remaining_output_reserve() {
        const BLOCK: usize = 400;
        let (frames, mut mix, source) = stream(BLOCK);
        let queue = source.queue.as_ref().unwrap();
        let mut samples = [0f32; 2 * BLOCK];
        for _ in 0..RATE {
            queue.push(PCM).unwrap();
        }
        for n in 0..40 {
            // After 850 ms the last 150 ms are already in the device
            // queue. Resume the decoder at 900 ms, before any actual gap.
            if n >= 18 && n % 2 == 0 {
                for _ in 0..2 * BLOCK {
                    queue.push(PCM).unwrap();
                }
            }
            while !frames.fill(&mut mix) {}
            if n == 17 {
                assert!(queue.is_empty());
                assert_eq!(frames.data.len(), 3 * BLOCK);
            }
            frames.consume(&mut samples, 2, RATE);
            assert!(
                samples.as_chunks::<2>().0.iter().all(|frame| *frame == PCM),
                "unnecessary gap in callback {n}"
            );
        }
    }

    #[test]
    fn live_refill_after_an_interruption_still_drains_a_short_final_packet() {
        const BLOCK: usize = 400;
        let (frames, mut mix, source) = stream(BLOCK);
        let queue = source.queue.as_ref().unwrap();
        let mut samples = [0f32; 2 * BLOCK];
        for _ in 0..2 {
            // A burst of 250 ms is not enough to prime both queues.
            for _ in 0..RATE / 4 {
                queue.push(PCM).unwrap();
            }
            while !frames.fill(&mut mix) {}
            assert_eq!(mix.status().state, "buffering");
            assert!(frames.data.is_empty());
            for _ in RATE / 4..RATE {
                queue.push(PCM).unwrap();
            }
            for _ in 0..RATE / BLOCK {
                while !frames.fill(&mut mix) {}
                frames.consume(&mut samples, 2, RATE);
                assert!(samples.as_chunks::<2>().0.iter().all(|frame| *frame == PCM));
            }
            assert!(frames.fill(&mut mix));
            assert!(frames.data.is_empty());
            assert_eq!(mix.status().state, "buffering");
        }
        for _ in 0..17 {
            queue.push(PCM).unwrap();
        }
        assert!(frames.fill(&mut mix));
        assert!(frames.data.is_empty());
        source.result.set(Ok(vec![])).unwrap();
        while !frames.fill(&mut mix) {}
        frames.consume(&mut samples, 2, RATE);
        assert!(
            samples[..34]
                .as_chunks::<2>()
                .0
                .iter()
                .all(|frame| *frame == PCM)
        );
        assert!(samples[34..].iter().all(|s| *s == 0.));
        assert_eq!(mix.status().state, "ended");
    }
}
