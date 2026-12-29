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
    assert!(Input::file(&sys, "missing.wav").is_err());
    deck.stop();
    deck.stop();
    assert_eq!(deck.status().unwrap().state, "stopped");
}

/// Serve a chunk without ever sending the terminating zero chunk until
/// released. A whole-response downloader cannot pass this test.
fn server(
    status: &'static str,
    bytes: Vec<u8>,
) -> (Input, mpsc::Sender<()>, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/audio.wav", listener.local_addr().unwrap());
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
        assert_eq!(headers.next().unwrap().unwrap(), "GET /audio.wav HTTP/1.1");
        for header in headers {
            if header.unwrap().is_empty() {
                break;
            }
        }
        let _ = write!(
            client,
            "HTTP/1.1 {status}\r\nTransfer-Encoding: chunked\r\nContent-Type: audio/wav\r\nConnection: close\r\n\r\n"
        );
        if !bytes.is_empty() {
            for chunk in bytes.chunks(8192) {
                if write!(client, "{:x}\r\n", chunk.len())
                    .and_then(|_| client.write_all(chunk))
                    .and_then(|_| client.write_all(b"\r\n"))
                    .is_err()
                {
                    return;
                }
                thread::sleep(Duration::from_millis(2));
            }
        }
        let _ = rx.recv_timeout(Duration::from_secs(7));
        let _ = client.write_all(b"0\r\n\r\n");
    });
    (
        Input::network(&System::default(), &url).unwrap(),
        release,
        task,
    )
}

#[test]
fn live_starts_before_eof_backpressures_and_cancels_on_replace() {
    let (input, release, server) = server("200 OK", wav(10));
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

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
fn sample(name: &str) -> Temp {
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
    let mut deck = AudioDeck::new();
    let path = sample("device");
    let mut sys = System::default();
    Arc::make_mut(&mut sys.access).declared.fs.read =
        vec![path.0.parent().unwrap().to_string_lossy().into_owned()];
    deck.play_file(sys, path.0.to_string_lossy().into_owned())
        .unwrap();
    wait(|| deck.status().unwrap().position > 0.25);
    deck.pause().unwrap();
    let at = deck.status().unwrap().position;
    thread::sleep(Duration::from_millis(100));
    assert_eq!(deck.status().unwrap().position, at);
    deck.seek(1.25).unwrap();
    deck.set_volume(0.35).unwrap();
    deck.resume().unwrap();
    wait(|| deck.status().unwrap().state == "ended");
    let (input, release, server) = server("200 OK", wav(10));
    deck.start(input, true).unwrap();
    wait(|| deck.status().unwrap().position > 0.3);
    assert!(deck.status().unwrap().peak > 0.);
    deck.stop();
    assert_eq!(deck.status().unwrap().state, "stopped");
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
        let error = deck.start(input, false).unwrap_err();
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
