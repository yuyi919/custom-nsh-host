//! A local PTY for a trusted app. Ghostty owns VT state, never the child process.
use nsh_core::prelude::*;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::{
    io::{Read, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError},
    },
    thread,
    time::{Duration, Instant},
};

#[cfg(unix)]
const SHELL: &str = "/bin/sh";
#[cfg(windows)]
const SHELL: &str = "cmd.exe";
const MAX_INPUT: usize = 16 * 1024;
const CHUNK: usize = 4096;

fn size(cols: u32, rows: u32) -> Result<PtySize, String> {
    if !(1..=1000).contains(&cols) || !(1..=500).contains(&rows) {
        return Err("PTY grid must be 1–1000 columns by 1–500 rows".into());
    }
    Ok(PtySize {
        rows: rows as u16,
        cols: cols as u16,
        ..Default::default()
    })
}

fn authorize(sys: &System, cols: u32, rows: u32) -> Result<PtySize, String> {
    if !sys.access.allows_process(SHELL) {
        return Err(format!(
            "PTY needs capabilities.process.execute for {SHELL}"
        ));
    }
    size(cols, rows)
}

fn command() -> Result<CommandBuilder, String> {
    #[cfg(windows)]
    let mut cmd = {
        let root = std::env::var_os("SystemRoot").ok_or("Windows system root unavailable")?;
        // cmd parses a forward slash before "cmd.exe" as a /c switch.
        let path = std::path::PathBuf::from(root)
            .join("System32")
            .join("cmd.exe");
        let mut cmd = CommandBuilder::new(path);
        cmd.arg("/D"); // Do not run the registry's AutoRun command.
        cmd
    };
    #[cfg(unix)]
    let mut cmd = CommandBuilder::new(SHELL);
    // Only pass the standard child environment from NSH's process module.
    cmd.env_clear();
    for key in [
        "PATH",
        "HOME",
        "USERPROFILE",
        "SYSTEMROOT",
        "TEMP",
        "TMP",
        "TMPDIR",
        "LANG",
        "APPDATA",
        "LOCALAPPDATA",
        "PATHEXT",
        "COMSPEC",
        "PROGRAMFILES",
    ] {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    cmd.env("TERM", "xterm-256color");
    cmd.env("COLORTERM", "truecolor");
    Ok(cmd)
}

fn error(e: impl std::fmt::Display) -> String {
    format!("PTY: {e}")
}

// portable-pty's UnixMasterWriter sends a newline on drop, which can execute
// a partially typed command. Duplicate the descriptor instead. Polling bounds
// cancellation even when a separate process still has the slave open.
#[cfg(unix)]
mod unix {
    use super::*;
    use nix::{
        fcntl::{FcntlArg, OFlag, fcntl},
        poll::{PollFd, PollFlags, poll},
    };
    use std::{
        fs::File,
        io,
        os::fd::{AsFd, BorrowedFd},
    };

    pub(super) struct End {
        file: File,
        closing: Arc<AtomicBool>,
    }

    impl End {
        pub(super) fn new(
            master: &dyn MasterPty,
            closing: Arc<AtomicBool>,
        ) -> Result<Self, String> {
            let raw = master.as_raw_fd().ok_or("PTY descriptor unavailable")?;
            // SAFETY: portable-pty owns the live descriptor for the duration of
            // this borrow. Only the independently owned duplicate escapes.
            let fd = unsafe { BorrowedFd::borrow_raw(raw) }
                .try_clone_to_owned()
                .map_err(error)?;
            let flags = OFlag::from_bits_retain(fcntl(&fd, FcntlArg::F_GETFL).map_err(error)?);
            fcntl(&fd, FcntlArg::F_SETFL(flags | OFlag::O_NONBLOCK)).map_err(error)?;
            Ok(Self {
                file: fd.into(),
                closing,
            })
        }

        fn ready(&self, flags: PollFlags) -> io::Result<()> {
            let mut fds = [PollFd::new(self.file.as_fd(), flags)];
            while !self.closing.load(Ordering::Acquire) {
                match poll(&mut fds, 100_u16) {
                    Ok(0) | Err(nix::errno::Errno::EINTR) => (),
                    Ok(_) => return Ok(()),
                    Err(e) => return Err(e.into()),
                }
            }
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }

    impl Read for End {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            loop {
                self.ready(PollFlags::POLLIN)?;
                match self.file.read(buf) {
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => continue,
                    result => return result,
                }
            }
        }
    }

    impl Write for End {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            loop {
                self.ready(PollFlags::POLLOUT)?;
                match self.file.write(buf) {
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => continue,
                    result => return result,
                }
            }
        }

        fn flush(&mut self) -> io::Result<()> {
            self.file.flush()
        }
    }
}

// portable-pty sets PSEUDOCONSOLE_INHERIT_CURSOR. ConPTY waits for a
// cursor-position report before it can display its first prompt. The PTY
// starts on a blank screen, so reply once at 1:1, before sending queued keys.
// Forward later queries to the actual VT. Reads can split a CSI anywhere.
#[cfg(any(windows, test))]
fn startup(mut reader: impl Read) -> std::io::Result<(bool, Vec<u8>)> {
    const QUERY: &[u8] = b"\x1b[6n";
    const MODES: &[&[u8]] = &[b"\x1b[?9001h", b"\x1b[?1004h"];
    let mut data = Vec::new();
    let mut start = 0;
    while data.len() < 32 {
        let mut b = [0];
        reader.read_exact(&mut b)?;
        data.push(b[0]);
        let current = &data[start..];
        if current == QUERY {
            data.truncate(start);
            return Ok((true, data));
        }
        if MODES.contains(&current) {
            start = data.len();
        } else if !QUERY.starts_with(current) && !MODES.iter().any(|m| m.starts_with(current)) {
            break;
        }
    }
    Ok((false, data))
}

type Reap = (
    Box<dyn MasterPty + Send>,
    Option<Box<dyn Child + Send + Sync>>,
);

/// An explicit, interactive local shell. Granting it allows arbitrary user commands.
/// Call dispose() on tab close. Reads never block the JS thread.
#[class]
pub struct LocalPty {
    input: SyncSender<Vec<u8>>,
    output: Receiver<Vec<u8>>,
    child: Option<Box<dyn Child + Send + Sync>>,
    master: Option<Box<dyn MasterPty + Send>>,
    closing: Arc<AtomicBool>,
    exited: Option<Instant>,
    drained: bool,
    reap: SyncSender<Reap>,
}

static STARTS: crate::background::Limit = crate::background::Limit::new("PTY", 2);

impl LocalPty {
    fn spawn(grid: PtySize) -> Result<Self, String> {
        // CommandBuilder can look up the login shell or read the Windows registry.
        let cmd = command()?;
        let pair = native_pty_system().openpty(grid).map_err(error)?;
        let closing = Arc::new(AtomicBool::new(false));
        let stop = closing.clone();
        #[cfg(unix)]
        let mut reader = unix::End::new(&*pair.master, closing.clone())?;
        #[cfg(unix)]
        let mut writer = unix::End::new(&*pair.master, closing.clone())?;
        #[cfg(windows)]
        let mut reader = pair.master.try_clone_reader().map_err(error)?;
        #[cfg(windows)]
        let mut writer = pair.master.take_writer().map_err(error)?;
        // Bounded channels apply backpressure when the window is not polling.
        let (tx, output) = mpsc::sync_channel(32);
        let (input, rx) = mpsc::sync_channel::<Vec<u8>>(8);
        #[cfg(windows)]
        let (intro, ack) = mpsc::sync_channel(1);
        let reader_worker = thread::Builder::new()
            .name("nsh-pty-out".into())
            .spawn(move || {
                #[cfg(windows)]
                if let Ok((needs_reply, prefix)) = startup(&mut reader) {
                    let _ = intro.send(needs_reply);
                    if !prefix.is_empty() {
                        let _ = tx.send(prefix);
                    }
                }
                let mut buf = [0; CHUNK];
                loop {
                    match reader.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            if tx.send(buf[..n].to_vec()).is_err() {
                                // ClosePseudoConsole needs an active reader until EOF.
                                #[cfg(windows)]
                                let _ = std::io::copy(&mut reader, &mut std::io::sink());
                                break;
                            }
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(_) => break,
                    }
                }
            })
            .map_err(error)?;
        let writer_worker = thread::Builder::new()
            .name("nsh-pty-in".into())
            .spawn(move || {
                #[cfg(windows)]
                loop {
                    match ack.recv_timeout(Duration::from_millis(100)) {
                        Ok(true) => {
                            if writer
                                .write_all(b"\x1b[1;1R")
                                .and_then(|()| writer.flush())
                                .is_err()
                            {
                                return;
                            }
                            break;
                        }
                        Ok(false) => break,
                        Err(mpsc::RecvTimeoutError::Timeout) if !stop.load(Ordering::Acquire) => {
                            continue;
                        }
                        Err(_) => return,
                    }
                }
                while let Ok(bytes) = rx.recv() {
                    if stop.load(Ordering::Acquire) {
                        break;
                    }
                    if writer
                        .write_all(&bytes)
                        .and_then(|()| writer.flush())
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .map_err(error)?;
        // A dedicated worker keeps potentially blocking child.wait() and
        // ClosePseudoConsole off the JS thread. Start it before spawning so a
        // thread creation failure cannot leave an unreaped child.
        let (reap, close) = mpsc::sync_channel::<Reap>(1);
        let lifetime = closing.clone();
        thread::Builder::new()
            .name("nsh-pty-close".into())
            .spawn(move || {
                if let Ok((master, child)) = close.recv() {
                    if let Some(mut child) = child
                        && !matches!(child.try_wait(), Ok(Some(_)))
                    {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                    drop(master);
                }
                let _ = reader_worker.join();
                let _ = writer_worker.join();
                drop(lifetime);
            })
            .map_err(error)?;
        let child = pair.slave.spawn_command(cmd).map_err(error)?;
        Ok(Self {
            master: Some(pair.master),
            closing,
            exited: None,
            drained: false,
            reap,
            child: Some(child),
            input,
            output,
        })
    }
}

#[class]
impl LocalPty {
    /// Start the platform shell synchronously. Prefer LocalPty.open for interactive use.
    pub fn new(sys: System, cols: u32, rows: u32) -> Result<Self, String> {
        Self::spawn(authorize(&sys, cols, rows)?)
    }

    /// Check the exact process grant, then open the PTY and start its shell on a worker.
    pub async fn open(sys: System, cols: u32, rows: u32) -> Result<Self, String> {
        let grid = authorize(&sys, cols, rows)?;
        STARTS.run(move || Self::spawn(grid)).await
    }

    /// Send UTF-8 input, including control characters from onData.
    pub fn write(&self, data: String) -> Result<(), String> {
        if self.exited.is_some() {
            return Err("PTY closed".into());
        }
        if data.len() > MAX_INPUT {
            return Err("PTY input exceeds 16 KiB".into());
        }
        self.input.try_send(data.into_bytes()).map_err(|e| match e {
            TrySendError::Full(_) => "PTY input queue full".into(),
            TrySendError::Disconnected(_) => "PTY closed".into(),
        })
    }

    /// Drain at most 32 KiB. Pass the raw bytes to Ghostty to preserve split code points.
    pub fn read(&mut self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for _ in 0..8 {
            match self.output.try_recv() {
                Ok(block) => bytes.extend(block),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.drained = true;
                    break;
                }
            }
        }
        bytes
    }

    /// Check after an empty read and isAlive() returning false. Allow the
    /// reader to deliver the last bytes while ConPTY finishes shutting down.
    pub fn is_drained(&self) -> bool {
        self.drained
            || self
                .exited
                .is_some_and(|at| at.elapsed() > Duration::from_secs(2))
    }

    /// Update the PTY to match the actual grid reported by GhosttyTerminal.
    pub fn resize(&self, cols: u32, rows: u32) -> Result<(), String> {
        self.master
            .as_ref()
            .ok_or("PTY closed")?
            .resize(size(cols, rows)?)
            .map_err(error)
    }

    /// Refresh process state and reap a child which exited on its own.
    pub fn is_alive(&mut self) -> Result<bool, String> {
        if let Some(child) = self.child.as_mut() {
            if child.try_wait().map_err(error)?.is_none() {
                return Ok(true);
            }
            self.child = None;
            self.exited = Some(Instant::now());
            if let Some(master) = self.master.take() {
                let _ = self.reap.send((master, None));
            }
        }
        Ok(false)
    }
}

impl Drop for LocalPty {
    fn drop(&mut self) {
        self.closing.store(true, Ordering::Release);
        if let Some(master) = self.master.take() {
            let _ = self.reap.send((master, self.child.take()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conpty_negotiates_only_the_initial_cursor() {
        for (input, reply, output) in [
            ("\x1b[6nHello\x1b[6n", true, "Hello\x1b[6n"),
            ("\x1b[?9001h\x1b[6n", true, "\x1b[?9001h"),
            ("plain prompt", false, "plain prompt"),
            ("\x1b[2J\x1b[6n", false, "\x1b[2J\x1b[6n"),
        ] {
            let mut reader = input.as_bytes();
            let (ack, mut data) = startup(&mut reader).unwrap();
            data.extend_from_slice(reader);
            assert_eq!(ack, reply);
            assert_eq!(data, output.as_bytes());
        }
    }

    #[test]
    fn vt_splits_utf8_and_reflows() {
        let mut vt = nsh_ghostty::GhosttySession::new(60, 8, 100);
        vt.write("\x1b[34mNative\x1b[0m ".into());
        for &b in "中文".as_bytes() {
            vt.write_bytes(vec![b]);
        }
        assert!(vt.screen_text().contains("Native 中文"));
        assert_eq!(vt.cursor()["col"], 11);
        vt.resize(80, 12, 8, 16);
        assert!(vt.screen_text().contains("Native 中文"));
        vt.reset();
        assert!(!vt.screen_text().contains("Native"));
    }

    #[test]
    fn require_permission_and_valid_grid() {
        assert!(LocalPty::new(System::default(), 80, 24).is_err());
        assert!(size(0, 1).is_err());
        assert!(size(20, 9000).is_err());
    }

    fn granted() -> System {
        let mut system = System::default();
        Arc::make_mut(&mut system.access)
            .declared
            .process
            .execute
            .push(SHELL.into());
        system
    }

    fn shell() -> LocalPty {
        LocalPty::new(granted(), 80, 24).unwrap()
    }

    #[test]
    fn async_open_checks_grants_and_drops_a_late_shell() {
        let json = crate::describe_host(&[crate::registry()]);
        assert!(json.contains("static open(cols: number, rows: number): Promise<LocalPty>"));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        runtime.block_on(async {
            assert!(LocalPty::open(System::default(), 80, 24).await.is_err());
            assert!(LocalPty::open(granted(), 0, 24).await.is_err());
            let pty = LocalPty::open(granted(), 80, 24).await.unwrap();
            pty.resize(90, 28).unwrap();
            dispose(pty);
        });
    }

    fn dispose(pty: LocalPty) {
        let end = Arc::downgrade(&pty.closing);
        let start = Instant::now();
        drop(pty);
        assert!(start.elapsed() < Duration::from_secs(1));
        while end.upgrade().is_some() {
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "PTY workers did not exit"
            );
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn close_under_backpressure() {
        let pty = shell();
        #[cfg(unix)]
        pty.write("while :; do echo 01234567890123456789; done\r".into())
            .unwrap();
        #[cfg(windows)]
        pty.write("for /L %i in (1,1,100000) do @echo 01234567890123456789\r".into())
            .unwrap();
        thread::sleep(Duration::from_millis(250));
        dispose(pty);
    }

    #[cfg(unix)]
    #[test]
    fn close_leaves_partial_line_unsubmitted() {
        let pty = shell();
        let marker = std::env::temp_dir().join(format!("nsh-not-submitted-{}", std::process::id()));
        // Ignore SIGHUP in a short-lived descendant keeping the slave open.
        pty.write("(trap '' HUP; sleep 6) &\r".into()).unwrap();
        pty.write(format!("echo unexpected > '{}'", marker.display()))
            .unwrap();
        thread::sleep(Duration::from_millis(150));
        dispose(pty);
        assert!(!marker.exists());
    }

    #[test]
    fn local_pty_roundtrip() {
        let mut pty = shell();
        pty.resize(100, 32).unwrap();
        assert!(pty.write("x".repeat(MAX_INPUT + 1)).is_err());
        // Distinguish command echo from output, even when a prompt arrives late.
        #[cfg(unix)]
        pty.write("echo BALDRON_''PTY_OK\r".into()).unwrap();
        #[cfg(windows)]
        pty.write("echo BALDRON_^PTY_OK\r".into()).unwrap();
        let start = Instant::now();
        let mut screen = nsh_ghostty::GhosttySession::new(100, 32, 100);
        loop {
            screen.write_bytes(pty.read());
            if screen.screen_text().contains("BALDRON_PTY_OK") {
                break;
            }
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "No shell response, screen: {:?}",
                screen.screen_text()
            );
            thread::sleep(Duration::from_millis(20));
        }
        #[cfg(unix)]
        pty.write("echo before-''exit\rexit\r".into()).unwrap();
        #[cfg(windows)]
        pty.write("echo before-^exit\rexit\r".into()).unwrap();
        while pty.is_alive().unwrap() {
            assert!(start.elapsed() < Duration::from_secs(15));
            thread::sleep(Duration::from_millis(20));
        }
        let mut tail = Vec::new();
        while !pty.is_drained() {
            tail.extend(pty.read());
            thread::sleep(Duration::from_millis(10));
        }
        screen.write_bytes(tail);
        assert!(screen.screen_text().contains("before-exit"));
        dispose(pty);
    }
}
