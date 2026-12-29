use super::mixer::Mixer;
use cpal::{
    Device, ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::time::{Duration, Instant};

pub(super) type Shared = Arc<Mutex<Mixer>>;

pub(super) struct Output {
    _stream: Stream,
    failed: Arc<AtomicBool>,
    ticks: Arc<AtomicUsize>,
    last_tick: usize,
    last_output: Instant,
}
impl Output {
    pub fn failed(&mut self) -> bool {
        let ticks = self.ticks.load(Ordering::Relaxed);
        if self.last_tick != ticks {
            self.last_tick = ticks;
            self.last_output = Instant::now();
        }
        self.failed.load(Ordering::Acquire) || self.last_output.elapsed() > Duration::from_secs(5)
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
    mix: Shared,
) -> Result<Output, String> {
    let channels = usize::from(config.channels);
    let failed = Arc::new(AtomicBool::new(false));
    let signal = failed.clone();
    let ticks = Arc::new(AtomicUsize::new(0));
    let tick = ticks.clone();
    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [T], _| {
                tick.fetch_add(1, Ordering::Relaxed);
                let Ok(mut mix) = mix.try_lock() else {
                    data.fill(T::from_sample(0.));
                    return;
                };
                for frame in data.chunks_exact_mut(channels) {
                    let [left, right] = mix.next();
                    if channels == 1 {
                        frame[0] = sample((left + right) * 0.5);
                    } else {
                        frame[0] = sample(left);
                        frame[1] = sample(right);
                        frame[2..].fill(T::from_sample(0.));
                    }
                }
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
    stream.play().map_err(|_| "Audio: cannot start output")?;
    Ok(Output {
        _stream: stream,
        failed,
        ticks,
        last_tick: 0,
        last_output: Instant::now(),
    })
}

pub(super) fn open(mix: Shared) -> Result<Output, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("Audio: no default output device")?;
    let config = device
        .default_output_config()
        .map_err(|_| "Audio: output configuration unavailable")?;
    let format = config.sample_format();
    let config: StreamConfig = config.into();
    if !(8000..=384000).contains(&config.sample_rate) || config.channels == 0 {
        return Err("Audio: invalid output configuration".into());
    }
    mix.lock().map_err(|_| "Audio: mixer unavailable")?.rate = config.sample_rate;
    macro_rules! dispatch{
        ($($name:ident:$ty:ty),*)=>{match format {
            $(SampleFormat::$name=>stream::<$ty>(&device,config,mix),)*
            _=>Err("Audio: unsupported output format".into())
        }}
    }
    dispatch!(F32:f32,F64:f64,I8:i8,I16:i16,I24:cpal::I24,I32:i32,I64:i64,U8:u8,U16:u16,U24:cpal::U24,U32:u32,U64:u64)
}

#[test]
fn full_scale_i24_never_wraps_the_sign() {
    assert_eq!(sample::<cpal::I24>(1.0).inner(), 8_388_607);
    assert_eq!(sample::<cpal::I24>(-1.0).inner(), -8_388_608);
    assert_eq!(sample::<cpal::U24>(1.0).inner(), 16_777_215);
}
