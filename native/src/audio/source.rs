//! Permission checks happen on the VM thread. A worker owns the request and
//! decoder; the device never performs I/O or waits for the next packet.
use super::{Frame, decode};
use crossbeam_queue::ArrayQueue;
use nsh_core::prelude::System;
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::PathBuf,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};
use symphonia::core::io::MediaSource;
use url::Url;

const MAX_FRAMES: usize = 256 * 1024 * 1024 / size_of::<Frame>();
const LIMIT: usize = 6;
static WORKERS: AtomicUsize = AtomicUsize::new(0);

struct Permit;
impl Permit {
    fn acquire() -> Result<Self, String> {
        WORKERS
            .try_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < LIMIT).then_some(n + 1)
            })
            .map(|_| Self)
            .map_err(|_| "Audio: busy, wait for a previous source to close".into())
    }
}
impl Drop for Permit {
    fn drop(&mut self) {
        WORKERS.fetch_sub(1, Ordering::AcqRel);
    }
}

pub(super) enum Input {
    File(PathBuf),
    Url(Url),
}

impl Input {
    pub fn file(sys: &System, path: &str) -> Result<Self, String> {
        if !sys.access.allows_audio() {
            return Err("Audio: capabilities.audio required".into());
        }
        sys.readable_file(path)
            .map(Self::File)
            .map_err(|_| "Audio: check file path and capabilities.fs.read".into())
    }

    pub fn network(sys: &System, uri: &str) -> Result<Self, String> {
        if !sys.access.allows_audio() {
            return Err("Audio: capabilities.audio required".into());
        }
        let mut url = Url::parse(uri).map_err(|_| "Audio: invalid URL")?;
        if !matches!(url.scheme(), "http" | "https")
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return Err("Audio: expected HTTP(S) without embedded credentials".into());
        }
        url.set_fragment(None);
        let allowed = sys
            .access
            .http_url("GET", url.as_str())
            .ok_or("Audio: HTTP GET not granted for this URL")?;
        sys.check_connection(&allowed)
            .map_err(|_| "Audio: connection restricted by host")?;
        let url = Url::parse(&allowed).map_err(|_| "Audio: unsupported URL")?;
        Ok(Self::Url(url))
    }

    fn open(&self, cancelled: Arc<AtomicBool>) -> Result<(Box<dyn MediaSource>, String), String> {
        self.open_with_tls(cancelled, ureq::tls::TlsConfig::default())
    }

    fn open_with_tls(
        &self,
        cancelled: Arc<AtomicBool>,
        tls: ureq::tls::TlsConfig,
    ) -> Result<(Box<dyn MediaSource>, String), String> {
        match self {
            Self::File(path) => {
                let file = File::open(path).map_err(|_| "Audio: cannot open local file")?;
                Ok((
                    Box::new(file),
                    path.extension()
                        .and_then(|s| s.to_str())
                        .unwrap_or_default()
                        .to_lowercase(),
                ))
            }
            Self::Url(url) => {
                // A redirect must never silently widen the app's network grant.
                let timeout = Some(Duration::from_secs(5));
                let agent: ureq::Agent = ureq::Agent::config_builder()
                    .tls_config(tls)
                    .max_redirects(0)
                    .http_status_as_error(false)
                    .timeout_resolve(timeout)
                    .timeout_connect(timeout)
                    .timeout_recv_response(timeout)
                    .timeout_per_read(timeout)
                    .timeout_per_write(timeout)
                    .build()
                    .into();
                let response = agent
                    .get(url.as_str())
                    .header("Accept-Encoding", "identity")
                    .call()
                    .map_err(|_| "Audio: request failed (network, timeout or TLS)")?;
                let status = response.status();
                if status.is_redirection() {
                    return Err("Audio: redirects disabled, enter the direct media URL".into());
                }
                if !status.is_success() {
                    return Err(format!("Audio: HTTP {}", status.as_u16()));
                }
                let ext = url
                    .path()
                    .rsplit('/')
                    .next()
                    .and_then(|s| s.rsplit_once('.'))
                    .map(|(_, ext)| ext.to_ascii_lowercase())
                    .unwrap_or_default();
                if matches!(ext.as_str(), "m3u8" | "m3u" | "mpd") {
                    return Err("Audio: playlists are unsupported, use a direct stream".into());
                }
                let source = Forward {
                    body: Mutex::new(Box::new(response.into_body().into_reader())),
                    cancelled,
                };
                Ok((Box::new(source), ext))
            }
        }
    }
}

/// BodyReader is owned by one decoder. MediaSource also requires Sync.
struct Forward {
    body: Mutex<Box<dyn Read + Send>>,
    cancelled: Arc<AtomicBool>,
}
impl Read for Forward {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        if self.cancelled.load(Ordering::Acquire) {
            return Err(io::ErrorKind::ConnectionAborted.into());
        }
        self.body
            .get_mut()
            .map_err(|_| io::Error::other("Stream closed"))?
            .read(bytes)
            .map_err(|e| {
                // An HTTP framing error is not the normal EOF that Symphonia
                // itself turns into UnexpectedEof at the end of a track.
                if e.kind() == io::ErrorKind::UnexpectedEof {
                    io::ErrorKind::ConnectionAborted.into()
                } else {
                    e
                }
            })
    }
}
impl Seek for Forward {
    fn seek(&mut self, _: SeekFrom) -> io::Result<u64> {
        Err(io::ErrorKind::Unsupported.into())
    }
}
impl MediaSource for Forward {
    fn is_seekable(&self) -> bool {
        false
    }
    fn byte_len(&self) -> Option<u64> {
        None
    }
}

/// Immutable clip or bounded single-consumer queue. Each request owns a fresh
/// asset, so a slow cancelled request can never overwrite its replacement.
pub(super) struct Asset {
    pub queue: Option<ArrayQueue<Frame>>,
    pub result: OnceLock<Result<Vec<Frame>, String>>,
    cancel: Arc<AtomicBool>,
}
impl Asset {
    fn new(rate: u32, stream: bool) -> Self {
        Self {
            queue: stream.then(|| ArrayQueue::new(rate as usize * 3)),
            result: OnceLock::new(),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn start(input: Input, rate: u32, stream: bool) -> Result<Arc<Self>, String> {
        let permit = Permit::acquire()?;
        let asset = Arc::new(Self::new(rate, stream));
        let worker = asset.clone();
        thread::Builder::new()
            .name("nsh-audio-decode".into())
            .spawn(move || {
                let _permit = permit;
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    worker.fill(input, rate)
                }))
                .unwrap_or_else(|_| Err("Audio: decoder failed".into()));
                let _ = worker.result.set(result);
            })
            .map_err(|_| "Audio: cannot start decoder")?;
        Ok(asset)
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }

    fn fill(&self, input: Input, rate: u32) -> Result<Vec<Frame>, String> {
        if self.cancel.load(Ordering::Acquire) {
            return Err("Audio: cancelled".into());
        }
        let (media, ext) = input.open(self.cancel.clone())?;
        let mut pcm = Vec::new();
        decode::decode(media, &ext, rate, &self.cancel, |frame| {
            if let Some(queue) = &self.queue {
                loop {
                    if self.cancel.load(Ordering::Acquire) {
                        return Err("Audio: cancelled".into());
                    }
                    if queue.push(frame).is_ok() {
                        break;
                    }
                    thread::sleep(Duration::from_millis(8));
                }
            } else {
                if pcm.len() >= MAX_FRAMES {
                    return Err(
                        "Audio: clip exceeds 256 MiB decoded, use streamFile for long recordings"
                            .into(),
                    );
                }
                if pcm.len() == pcm.capacity() {
                    pcm.try_reserve(4096)
                        .map_err(|_| "Audio: cannot allocate clip")?;
                }
                pcm.push(frame);
            }
            Ok(())
        })?;
        Ok(pcm)
    }

    pub fn samples(&self) -> Option<&[Frame]> {
        self.result
            .get()?
            .as_ref()
            .ok()
            .filter(|_| self.queue.is_none())
            .map(|v| v.as_slice())
    }

    pub fn error(&self) -> Option<&str> {
        self.result.get()?.as_ref().err().map(String::as_str)
    }
    #[cfg(test)]
    pub fn clip(pcm: Vec<Frame>) -> Arc<Self> {
        let asset = Self::new(48_000, false);
        asset.result.set(Ok(pcm)).unwrap();
        Arc::new(asset)
    }
}

#[cfg(all(test, target_os = "linux"))]
#[test]
#[ignore = "requires Python and openssl for the temporary local CA"]
fn https_validates_the_chain_before_streaming() {
    use std::{
        fs,
        io::{BufRead, BufReader},
        process::{Command, Stdio},
    };
    use ureq::tls::{Certificate, RootCerts, TlsConfig};
    let input = super::tests::sample("tls");
    let mut server = Command::new("python3")
        .args(["tests/audio_https.py"])
        .arg(&input.0)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ready = String::new();
    BufReader::new(server.stdout.take().unwrap())
        .read_line(&mut ready)
        .unwrap();
    let (port, file) = ready
        .trim()
        .split_once(' ')
        .expect("TLS fixture did not start");
    let url = format!(
        "https://127.0.0.1:{}/probe.wav",
        port.parse::<u16>().unwrap()
    );
    let root = Certificate::from_pem(&fs::read(file).unwrap()).unwrap();
    let config = TlsConfig::builder()
        .root_certs(RootCerts::new_with_certs(&[root]))
        .build();
    let request = Input::network(&System::default(), &url).unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    assert!(request.open(cancel.clone()).is_err());
    let (source, ext) = request.open_with_tls(cancel.clone(), config).unwrap();
    let mut count = 0;
    decode::decode(source, &ext, 8000, &cancel, |_| {
        count += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(count, 16000);
    assert!(server.wait().unwrap().success());
}

#[cfg(test)]
impl Asset {
    pub(super) fn fixture(stream: bool, failure: Option<&str>) -> Arc<Self> {
        let asset = Self::new(8000, stream);
        if let Some(err) = failure {
            asset.result.set(Err(err.into())).unwrap();
        }
        Arc::new(asset)
    }
    pub(super) fn cancelled(&self) -> &AtomicBool {
        &self.cancel
    }
}
