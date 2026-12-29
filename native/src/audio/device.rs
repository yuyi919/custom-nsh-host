use super::mixer::Mixer;
use cpal::{
    Device, ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

pub(super) type Shared = Arc<Mutex<Mixer>>;

pub(super) struct Output {
    _stream: Stream,
    failed: Arc<AtomicBool>,
}
impl Output {
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Acquire)
    }
}

fn stream<T: SizedSample + FromSample<f32>>(
    device: &Device,
    config: StreamConfig,
    mix: Shared,
) -> Result<Output, String> {
    let channels = usize::from(config.channels);
    let failed = Arc::new(AtomicBool::new(false));
    let signal = failed.clone();
    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [T], _| {
                let Ok(mut mix) = mix.try_lock() else {
                    data.fill(T::from_sample(0.));
                    return;
                };
                for frame in data.chunks_exact_mut(channels) {
                    let [left, right] = mix.next();
                    if channels == 1 {
                        frame[0] = T::from_sample((left + right) * 0.5);
                    } else {
                        frame[0] = T::from_sample(left);
                        frame[1] = T::from_sample(right);
                        frame[2..].fill(T::from_sample(0.));
                    }
                }
            },
            move |error| {
                if !matches!(
                    error.kind(),
                    ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged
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
    dispatch!(F32:f32,F64:f64,I8:i8,I16:i16,I24:cpal::I24,I32:i32,I64:i64,U8:u8,U16:u16,U32:u32,U64:u64)
}
