use super::*;
use std::{
    fs,
    io::{BufRead, BufReader, Cursor, Write},
    net::TcpListener,
    path::PathBuf,
    sync::{atomic::AtomicBool, mpsc},
    thread,
    time::{Duration, Instant},
};

fn wav(seconds: usize) -> Vec<u8> {
    let size = (8000 * seconds * 2) as u32;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((size + 36).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0]);
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(16000u32.to_le_bytes());
    bytes.extend([2, 0, 16, 0]);
    bytes.extend(b"data");
    bytes.extend(size.to_le_bytes());
    for i in 0..size / 2 {
        let pulse = if i % 200 == 0 {
            8192i16
        } else if i % 200 == 1 {
            -8192
        } else {
            0
        };
        bytes.extend(pulse.to_le_bytes());
    }
    bytes
}

fn wait(mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(
            start.elapsed() < Duration::from_secs(8),
            "audio worker timeout"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn async_play_validates_permissions_and_discards_obsolete_requests() {
    let mut sys = System::default();
    Arc::make_mut(&mut sys.access).declared.audio = false;
    let deck = Instance::new(AudioDeck::new());
    assert!(
        AudioDeck::play_file_async(deck.clone(), sys.clone(), "ignored.wav".into())
            .unwrap_err()
            .contains("capabilities.audio")
    );
    assert!(AudioDeck::stream_file_async(deck.clone(), sys.clone(), "ignored.wav".into()).is_err());
    assert!(
        AudioDeck::play_url_async(deck.clone(), sys, "https://example.com/live".into()).is_err()
    );

    // No device is needed. An obsolete play must never try to open one.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let pending = || {
        let id = deck.with_mut(AudioDeck::begin);
        AudioDeck::prepare(
            deck.clone(),
            id,
            Input::File("ignored.wav".into()),
            false,
            async { panic!("obsolete request opened a device") },
        )
    };
    let replaced = pending();
    let stopped = pending();
    assert!(
        runtime
            .block_on(replaced)
            .unwrap_err()
            .contains("cancelled")
    );
    deck.with_mut(AudioDeck::stop);
    assert!(runtime.block_on(stopped).unwrap_err().contains("cancelled"));
    assert_eq!(deck.with_mut(AudioDeck::status).unwrap().state, "stopped");
    let disposed = pending();
    deck.dispose();
    assert!(
        runtime
            .block_on(disposed)
            .unwrap_err()
            .contains("cancelled")
    );
}

#[test]
fn late_driver_error_cannot_override_stop_replacement_or_disposal() {
    use std::task::{Context, Waker};
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    for action in ["stop", "replace", "dispose", "keep"] {
        let deck = Instance::new(AudioDeck::new());
        let id = deck.with_mut(AudioDeck::begin);
        let (finish, waiting) = tokio::sync::oneshot::channel();
        let task = AudioDeck::prepare(
            deck.clone(),
            id,
            Input::File("ignored.wav".into()),
            false,
            async move { waiting.await.unwrap() },
        );
        let mut task = std::pin::pin!(task);
        assert!(
            task.as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
        match action {
            "stop" => deck.with_mut(AudioDeck::stop),
            "replace" => {
                deck.with_mut(AudioDeck::begin);
            }
            "dispose" => deck.dispose(),
            _ => {}
        }
        assert!(finish.send(Err("driver unavailable".into())).is_ok());
        let error = runtime.block_on(task).unwrap_err();
        assert_eq!(
            error,
            if action == "keep" {
                "driver unavailable"
            } else {
                "Audio: playback cancelled"
            }
        );
    }
}

#[test]
fn async_playback_signatures() {
    let json = crate::describe_host(&[crate::registry()]);
    for method in [
        "playFileAsync(path",
        "streamFileAsync(path",
        "playUrlAsync(url",
    ] {
        assert!(json.contains(&format!("{method}: string): Promise<void>")));
    }
}

#[test]
fn decode_pcm_and_invalid_data() {
    let mut frames = vec![];
    let decode = |bytes, frames: &mut Vec<Frame>| {
        decode::decode(
            Box::new(Cursor::new(bytes)),
            "wav",
            48000,
            &AtomicBool::new(false),
            |frame| {
                frames.push(frame);
                Ok(())
            },
        )
    };
    decode(wav(1), &mut frames).unwrap();
    assert_eq!(frames.len(), 48000);
    assert_eq!(frames[0], [0.25; 2]);
    assert_eq!(frames[6], [-0.25; 2]);
    assert_eq!(frames[12], [0.; 2]);
    assert!(decode(vec![0xff; 300], &mut frames).is_err());
    let mut short = wav(2);
    short.truncate(20_000);
    assert!(decode(short, &mut frames).is_err());
    let id3 = b"ID3\x04\0\0\x7f\x7f\x7f\x7f".to_vec();
    assert!(decode(id3, &mut frames).unwrap_err().contains("ID3"));
}

#[test]
fn permissions_before_output_or_io() {
    let mut sys = System::default();
    let caps = &mut Arc::make_mut(&mut sys.access).declared;
    caps.audio = false;
    let mut deck = AudioDeck::new();
    assert!(
        deck.play_file(sys.clone(), "missing.wav".into())
            .unwrap_err()
            .contains("audio")
    );
    assert!(
        deck.play_url(sys.clone(), "http://localhost/".into())
            .unwrap_err()
            .contains("audio")
    );
    assert!(deck.output.is_none());
    let caps = &mut Arc::make_mut(&mut sys.access).declared;
    caps.audio = true;
    caps.network.hosts.clear();
    caps.network.http.clear();
    assert!(Input::network(&sys, "https://localhost/clip.mp3").is_err());
    assert!(Input::network(&sys, "file:///clip.mp3").is_err());
    assert!(Input::network(&sys, "https://user:password@example.com/media").is_err());
    assert!(Input::network(&System::default(), "https://example.com/live").is_ok());
    let file = sample("grant");
    let local = file.0.to_string_lossy();
    Arc::make_mut(&mut sys.access).declared.fs.read.clear();
    assert!(Input::file(&sys, &local).is_err());
    Arc::make_mut(&mut sys.access)
        .declared
        .fs
        .read
        .push(file.0.parent().unwrap().to_string_lossy().into_owned());
    assert!(Input::file(&sys, &local).is_ok());
    deck.stop();
    deck.stop();
    assert_eq!(deck.status().unwrap().state, "stopped");
    assert_eq!(deck.status().unwrap().rate, 0);
}

/// Serve a chunk without ever sending the terminating zero chunk until
/// released. A whole-response downloader cannot pass this test.
fn server(
    status: &'static str,
    bytes: Vec<u8>,
) -> (Input, mpsc::Sender<()>, thread::JoinHandle<()>) {
    media_server(status, "audio/wav", bytes, 0)
}

fn media_server(
    status: &'static str,
    mime: &'static str,
    bytes: Vec<u8>,
    hold_back: usize,
) -> (Input, mpsc::Sender<()>, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/live", listener.local_addr().unwrap());
    let (release, rx) = mpsc::channel();
    let task = thread::spawn(move || {
        let (mut client, _) = listener.accept().unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(4)))
            .unwrap();
        client
            .set_write_timeout(Some(Duration::from_secs(4)))
            .unwrap();
        let mut headers = BufReader::new(&client).lines();
        assert_eq!(headers.next().unwrap().unwrap(), "GET /live HTTP/1.1");
        for header in headers {
            if header.unwrap().is_empty() {
                break;
            }
        }
        let _ = write!(
            client,
            "HTTP/1.1 {status}\r\nTransfer-Encoding: chunked\r\nContent-Type: {mime}\r\nConnection: close\r\n\r\n"
        );
        let mut send = |part: &[u8]| -> std::io::Result<()> {
            for chunk in part.chunks(8192) {
                write!(client, "{:x}\r\n", chunk.len())?;
                client.write_all(chunk)?;
                client.write_all(b"\r\n")?;
                thread::sleep(Duration::from_millis(2));
            }
            Ok(())
        };
        let (begin, end) = bytes.split_at(bytes.len() - hold_back);
        if send(begin).is_err() {
            return;
        }
        if matches!(
            rx.recv_timeout(Duration::from_secs(15)),
            Err(mpsc::RecvTimeoutError::Disconnected)
        ) {
            let _ = send(end);
            let _ = client.write_all(b"0\r\n\r\n");
        }
    });
    (
        Input::network(&System::default(), &url).unwrap(),
        release,
        task,
    )
}

#[test]
fn live_starts_before_eof_backpressures_and_cancels_on_replace() {
    let mut beginning = wav(10);
    beginning.truncate(64_044);
    let (input, release, server) = server("200 OK", beginning);
    let asset = Asset::start(input, 8000, true).unwrap();
    let mut mix = Mixer::new(8000);
    mix.replace(Some(asset.clone()));
    let queue = asset.queue.as_ref().unwrap();
    wait(|| asset.result.get().is_some() || queue.is_full());
    assert!(asset.result.get().is_none(), "{:?}", asset.error());
    assert_eq!(queue.len(), 24000);
    assert_ne!(mix.next(), [0.; 2]);
    assert!(!mix.status().seekable);
    assert!(mix.status().position > 0.);
    assert!(mix.status().buffered <= 3.);
    assert_eq!(mix.status().duration, 0.);
    assert!(mix.seek(0.).is_err());
    mix.paused = true;
    assert_eq!(mix.next(), [0.; 2]);
    mix.replace(Some(Asset::clip(vec![[1.; 2]; 16])));
    wait(|| asset.result.get().is_some());
    assert!(asset.error().is_some());
    assert_eq!(mix.next(), [0.65; 2]);
    drop(release);
    server.join().unwrap();
}

#[test]
fn http_errors_do_not_redirect_or_leak_urls() {
    for (status, expect) in [
        ("404 Not Found", "404"),
        (
            "302 Found\r\nLocation: https://example.com/private",
            "redirect",
        ),
        ("200 OK", "unreadable"),
    ] {
        let (input, release, server) = server(status, Vec::new());
        let asset = Asset::start(input, 8000, true).unwrap();
        drop(release);
        wait(|| asset.result.get().is_some());
        let err = asset.error().unwrap();
        assert!(err.contains(expect), "{err}");
        assert!(!err.contains("http://") && !err.contains("https://"));
        server.join().unwrap();
    }
}

pub(super) struct Temp(pub(super) PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
pub(super) fn sample(name: &str) -> Temp {
    let path = std::env::temp_dir().join(format!("nsh-audio-{name}-{}.wav", std::process::id()));
    fs::write(&path, wav(2)).unwrap();
    Temp(path)
}

#[test]
fn local_clip_and_sequential_file_finish() {
    let file = sample("decode");
    for stream in [false, true] {
        let asset = Asset::start(Input::File(file.0.clone()), 8000, stream).unwrap();
        wait(|| asset.result.get().is_some());
        let mut mix = Mixer::new(8000);
        mix.replace(Some(asset));
        assert_eq!(mix.status().seekable, !stream);
        for _ in 0..16000 {
            mix.next();
        }
        assert_eq!(mix.status().state, "ended");
        assert_eq!(mix.status().position, 2.);
    }
}

#[test]
#[ignore = "requires a configured output device or a dedicated virtual sink"]
fn output_callback_advances_while_online_response_is_open() {
    let _device = OUTPUT.lock().unwrap();
    let mut deck = AudioDeck::new();
    let path = sample("device");
    let mut sys = System::default();
    Arc::make_mut(&mut sys.access).declared.fs.read =
        vec![path.0.parent().unwrap().to_string_lossy().into_owned()];
    deck.play_file(sys, path.0.to_string_lossy().into_owned())
        .unwrap();
    wait(|| {
        let s = deck.status().unwrap();
        assert_ne!(s.state, "error", "{s:?}");
        s.position > 0.25
    });
    deck.pause().unwrap();
    let at = deck.status().unwrap().position;
    thread::sleep(Duration::from_millis(100));
    assert_eq!(deck.status().unwrap().position, at);
    deck.seek(1.25).unwrap();
    deck.set_volume(0.35).unwrap();
    deck.resume().unwrap();
    wait(|| deck.status().unwrap().state == "ended");
    let mut beginning = wav(10);
    beginning.truncate(64_044);
    let (input, release, server) = server("200 OK", beginning);
    deck.start(Ok(input), true).unwrap();
    wait(|| {
        let status = deck.status().unwrap();
        status.position > 0.3 && status.peak > 0.
    });
    deck.stop();
    assert_eq!(deck.status().unwrap().state, "stopped");
    assert_eq!(deck.status().unwrap().rate, 0);
    drop(release);
    server.join().unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn missing_output_is_reported_without_io() {
    const FLAG: &str = "NSH_TEST_NO_ALSA";
    if std::env::var_os(FLAG).is_some() {
        let mut deck = AudioDeck::new();
        let input = Input::File(PathBuf::from("never-open.wav"));
        let error = deck.start(Ok(input), false).unwrap_err();
        assert!(error.contains("output"), "{error}");
        assert!(deck.output.is_none());
        assert!(deck.lock().unwrap().track.is_none());
        return;
    }
    // Run separately to avoid changing ALSA configuration in concurrent tests.
    assert!(
        std::process::Command::new(std::env::current_exe().unwrap())
            .env("ALSA_CONFIG_PATH", "/dev/null")
            .env(FLAG, "1")
            .args([
                "--exact",
                "audio::tests::missing_output_is_reported_without_io"
            ])
            .status()
            .unwrap()
            .success()
    );
}

#[test]
fn premature_http_close_is_an_error_and_stops_buffered_pcm() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/short.wav", listener.local_addr().unwrap());
    let (finish, rx) = mpsc::channel::<()>();
    let server = thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        for line in BufReader::new(&socket).lines() {
            if line.unwrap().is_empty() {
                break;
            }
        }
        let bytes = wav(8);
        write!(
            socket,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: audio/wav\r\n\r\n",
            bytes.len()
        )
        .unwrap();
        socket.write_all(&bytes[..32_000]).unwrap();
        let _ = rx.recv_timeout(Duration::from_secs(5));
    });
    let input = Input::network(&System::default(), &url).unwrap();
    let asset = Asset::start(input, 8000, true).unwrap();
    let mut mixer = Mixer::new(8000);
    mixer.replace(Some(asset.clone()));
    wait(|| asset.queue.as_ref().unwrap().len() >= mixer::stream_preroll(8000, 0));
    assert_ne!(mixer.next(), [0.; 2]);
    drop(finish);
    server.join().unwrap();
    wait(|| asset.result.get().is_some());
    assert_eq!(mixer.status().state, "error");
    let at = mixer.status().position;
    for _ in 0..2048 {
        assert_eq!(mixer.next(), [0.; 2]);
    }
    assert_eq!(mixer.status().position, at);
    mixer.replace(Some(Asset::clip(vec![[0.5; 2]; 8])));
    assert_ne!(mixer.next(), [0.; 2]);
    assert_eq!(mixer.status().state, "playing");
}

#[test]
fn cancelling_a_stalled_read_releases_the_worker() {
    let (input, release, server) = server("200 OK", wav(10)[..20_000].to_vec());
    let asset = Asset::start(input, 8000, true).unwrap();
    wait(|| asset.queue.as_ref().unwrap().len() > 1000);
    // Give the reader a chance to block on a partial response. Do not
    // release the server until the bounded read timeout has fired.
    thread::sleep(Duration::from_millis(80));
    let mut mix = Mixer::new(8000);
    mix.replace(Some(asset.clone()));
    mix.replace(None);
    wait(|| asset.result.get().is_some());
    assert!(asset.error().is_some());
    drop(release);
    server.join().unwrap();
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires FFmpeg for synthetic format fixtures"]
fn common_file_formats_decode_at_device_rate() {
    use std::process::{Command, Stdio};
    let input = sample("formats");
    for ext in ["mp3", "flac", "aac", "ogg", "m4a"] {
        let temp = Temp(input.0.with_extension(ext));
        let status = Command::new("ffmpeg")
            .args(["-nostdin", "-loglevel", "error", "-n", "-i"])
            .arg(&input.0)
            .args(["-ar", "44100", "-ac", "2"])
            .arg(&temp.0)
            .stdin(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success(), "{ext}");
        let mut frames = 0usize;
        let mut peak = 0f32;
        decode::decode(
            Box::new(fs::File::open(&temp.0).unwrap()),
            ext,
            48000,
            &AtomicBool::new(false),
            |frame| {
                frames += 1;
                peak = peak.max(frame[0].abs());
                Ok(())
            },
        )
        .unwrap_or_else(|e| panic!("{ext}: {e}"));
        eprintln!("{ext}: {frames} frames, peak {peak}");
        assert!(
            frames.abs_diff(96_000) < 5000 && peak > 0.01,
            "{ext} {frames} {peak}"
        );
        if ext == "mp3" || ext == "flac" {
            assert_eq!(frames, 96_000, "{ext} gapless trim")
        }
        // A live URL need not have an extension or a content length. Keep
        // the final quarter of the compressed bytes (and EOF) on the server.
        let mime = match ext {
            "mp3" => "audio/mpeg",
            "aac" => "audio/aac",
            "flac" => "audio/flac",
            "ogg" => "audio/ogg",
            "m4a" => continue, // ISO MP4 is local only.
            _ => unreachable!(),
        };
        let data = fs::read(&temp.0).unwrap();
        let hold_back = data.len() / 4;
        let (source, resume, server) = media_server("200 OK", mime, data, hold_back);
        let asset = Asset::start(source, 48_000, true).unwrap();
        let queue = asset.queue.as_ref().unwrap();
        wait(|| queue.len() >= mixer::stream_preroll(48_000, 0) || asset.result.get().is_some());
        assert!(
            asset.result.get().is_none(),
            "early {ext} EOF: {:?}",
            asset.error()
        );
        let mut mix = Mixer::new(48_000);
        mix.replace(Some(asset.clone()));
        let early_peak = (0..9600).map(|_| mix.next()[0].abs()).fold(0f32, f32::max);
        eprintln!("chunked {ext} before EOF: peak {early_peak}");
        assert!(early_peak > 0.005 && mix.status().position >= 0.2, "{ext}");
        drop(resume);
        server.join().unwrap();
        wait(|| asset.result.get().is_some());
        assert_eq!(asset.error(), None, "{ext}");
        assert!(queue.len() > 72000, "short {ext} stream");
    }
}

static OUTPUT: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
#[ignore = "requires a configured output device or a dedicated virtual sink"]
fn output_loop_reload_and_transition() {
    let _device = OUTPUT.lock().unwrap();
    let mut deck = AudioDeck::new();
    let first = sample("loop-a");
    let next = sample("loop-b");
    let mut sys = System::default();
    Arc::make_mut(&mut sys.access).declared.fs.read =
        vec![first.0.parent().unwrap().to_string_lossy().into_owned()];
    deck.play_file(sys.clone(), first.0.to_string_lossy().into_owned())
        .unwrap();
    wait(|| deck.status().unwrap().seekable);
    let current = deck.status().unwrap().track_id;
    deck.set_loop(0.05, 0.25).unwrap();
    deck.set_mix(AudioMix {
        pan: -0.3,
        width: 0.8,
        cutoff: 2300.,
        delay_ms: 48.,
        feedback: 0.35,
        wet: 0.3,
    })
    .unwrap();
    let mut invalid = System::default();
    Arc::make_mut(&mut invalid.access).declared.audio = false;
    assert!(
        deck.queue_file(invalid, next.0.to_string_lossy().into_owned())
            .is_err()
    );
    assert_eq!(deck.status().unwrap().queue_state, "empty");
    let bad = tempfile::NamedTempFile::new().unwrap();
    deck.queue_file(sys.clone(), bad.path().to_string_lossy().into_owned())
        .unwrap();
    wait(|| deck.status().unwrap().queue_state == "error");
    assert_eq!(deck.status().unwrap().state, "playing");
    deck.queue_file(sys, next.0.to_string_lossy().into_owned())
        .unwrap();
    deck.set_crossfade(0.2).unwrap();
    wait(|| {
        let s = deck.status().unwrap();
        assert_eq!(s.track_id, current);
        s.queue_state == "ready" && s.loop_count >= 3
    });
    deck.pause().unwrap();
    deck.transition().unwrap();
    let info = deck.status().unwrap();
    assert_eq!(info.state, "paused");
    assert!(info.transitioning && !info.looping && info.mix.wet > 0.);
    deck.resume().unwrap();
    wait(|| deck.status().unwrap().track_id != current);
    let info = deck.status().unwrap();
    assert_eq!(info.queue_state, "empty");
    assert_eq!(info.state, "playing");
    assert!(info.position >= 0.1999);
    assert!(info.output_buffered <= 0.5);
    deck.reset_mix().unwrap();
    assert_eq!(deck.status().unwrap().mix, AudioMix::default());
    deck.stop();
    assert_eq!(deck.status().unwrap().rate, 0);
}

#[test]
fn deck_advanced_declarations() {
    let json = crate::describe_host(&[crate::registry()]);
    for s in [
        "setLoop(",
        "loopAll(",
        "clearLoop(",
        "queueFile(",
        "clearQueue(",
        "setCrossfade(",
        "transition(",
        "setMix(",
        "resetMix(",
        "AudioMix",
        "loopCount: number",
        "queueError: string",
        "outputBuffered: number",
    ] {
        assert!(json.contains(s), "Missing SDK entry {s}");
    }
}

/// Render on a real CPAL clock and inspect the isolated PulseAudio sink rather
/// than relying on status flags. The two channels are in quadrature so that a
/// normal zero crossing cannot be mistaken for an inserted silent frame.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires the dedicated 48 kHz nsh virtual sink and parec"]
fn monitor_loop_and_crossfade() {
    use std::process::{Command, Stdio};
    let _device = OUTPUT.lock().unwrap();
    assert!(
        std::env::var("PULSE_SERVER").is_ok_and(|p| p.starts_with("unix:")),
        "Use the private server in ci/virtual_audio.py"
    );
    let sink = Command::new("pactl")
        .arg("get-default-sink")
        .output()
        .unwrap();
    assert!(sink.status.success() && String::from_utf8_lossy(&sink.stdout).trim() == "nsh");
    struct Monitor(std::process::Child);
    impl Drop for Monitor {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let path = tempfile::NamedTempFile::new().unwrap();
    let mut monitor = Monitor(
        Command::new("parec")
            .args([
                "--device=nsh.monitor",
                "--format=float32le",
                "--rate=48000",
                "--channels=2",
                "--latency-msec=100",
                "--raw",
            ])
            .stdout(Stdio::from(path.reopen().unwrap()))
            .spawn()
            .unwrap(),
    );
    const RATE: usize = 48000;
    let recorded = || path.as_file().metadata().unwrap().len() as usize / 8;
    wait(|| {
        assert!(monitor.0.try_wait().unwrap().is_none());
        recorded() >= RATE / 10
    });
    let lead = recorded();
    let probe = |level: f32| {
        Asset::clip(
            (0..RATE)
                .map(|n| {
                    let phase = (n % 120) as f32 * std::f32::consts::TAU / 120.;
                    [level * phase.sin(), level * phase.cos()]
                })
                .collect(),
        )
    };
    let mut engine = Mixer::new(RATE as u32);
    engine.volume(0.5).unwrap();
    engine.replace(Some(probe(0.08)));
    engine.loop_range(0., 0.1).unwrap();
    engine.set_crossfade(0.1).unwrap();
    engine.queue(probe(0.12)).unwrap();
    let mix = Arc::new(Mutex::new(Mixer::new(0)));
    let mut output = device::open().unwrap();
    output.connect(mix.clone()).unwrap();
    assert_eq!(mix.lock().unwrap().rate, RATE as u32);
    *mix.lock().unwrap() = engine;
    wait(|| mix.lock().unwrap().status().loop_count >= 5);
    let loops = {
        let mut mix = mix.lock().unwrap();
        let loops = mix.status().loop_count;
        mix.clear_loop();
        loops as usize
    };
    wait(|| mix.lock().unwrap().status().state == "ended" && output.pending() == 0);
    let fade = RATE / 10;
    let expected = loops * fade + 2 * RATE - fade;
    let signal = |v: &Frame| v[0].hypot(v[1]) > 0.005;
    let mut frames = Vec::new();
    let mut reader = path.reopen().unwrap();
    let mut bytes = Vec::new();
    let mut last = 0;
    // The CPAL callback clock runs ahead of the monitor. Wait for actual
    // lead-in, signal and trailing silence instead of assuming fixed delays.
    wait(|| {
        use std::io::Read;
        assert!(monitor.0.try_wait().unwrap().is_none());
        reader.read_to_end(&mut bytes).unwrap();
        for s in bytes[frames.len() * 8..].as_chunks::<8>().0 {
            let frame = [
                f32::from_le_bytes(s[..4].try_into().unwrap()),
                f32::from_le_bytes(s[4..].try_into().unwrap()),
            ];
            frames.push(frame);
            if signal(&frame) {
                last = frames.len();
            }
        }
        last > 0 && frames.len() >= lead + expected && frames.len() - last >= RATE / 5
    });
    drop(output);
    drop(monitor);
    let start = frames.iter().position(signal).expect("no captured probe");
    let end = frames.iter().rposition(signal).unwrap();
    let active = &frames[start..=end];
    let gaps = active.iter().filter(|f| !signal(f)).count();
    println!(
        "Captured {} of {expected} frames, {loops} wraps, {gaps} silent frames",
        active.len()
    );
    assert_eq!(gaps, 0, "silent gap inside a continuous probe");
    assert_eq!(active.len(), expected, "dropped or duplicated audio");
    // All section lengths are integral multiples of 120 samples. Check
    // both phase and amplitude, including every sample in the overlap.
    let change = expected - RATE;
    for (i, [left, right]) in active.iter().copied().enumerate() {
        let phase = (i % 120) as f32 * std::f32::consts::TAU / 120.;
        let level = if i < change {
            0.04
        } else if i >= change + fade {
            0.06
        } else {
            let t = (i - change) as f32 / (fade - 1) as f32 * std::f32::consts::FRAC_PI_2;
            0.04 * t.cos() + 0.06 * t.sin()
        };
        assert!(
            (left - level * phase.sin()).abs() < 0.00005
                && (right - level * phase.cos()).abs() < 0.00005,
            "unexpected frame {i}: {left}, {right}"
        );
    }
}
