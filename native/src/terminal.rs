//! A local PTY for a trusted app. Ghostty owns VT state, never the child process.
use nsh_core::prelude::*;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::{
    io::{Read, Write},
    sync::mpsc::{self, Receiver, SyncSender, TrySendError},
    thread,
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

fn command(sys: &System) -> Result<CommandBuilder, String> {
    if !sys.access.allows_process(SHELL) {
        return Err(format!(
            "PTY needs capabilities.process.execute for {SHELL}"
        ));
    }
    #[cfg(windows)]
    let mut cmd = {
        let root = std::env::var_os("SystemRoot").ok_or("Windows system root unavailable")?;
        let mut cmd = CommandBuilder::new(std::path::PathBuf::from(root).join("System32/cmd.exe"));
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

/// An explicit, interactive local shell. Granting it allows arbitrary user commands.
/// Call dispose() on tab close. Reads never block the JS thread.
#[class]
pub struct LocalPty {
    // Release both channel endpoints before closing a potentially busy ConPTY.
    input: SyncSender<Vec<u8>>,
    output: Receiver<Vec<u8>>,
    child: Option<Box<dyn Child + Send + Sync>>,
    master: Box<dyn MasterPty + Send>,
}

#[class]
impl LocalPty {
    /// Start the platform shell after checking this VM's exact process grant.
    pub fn new(sys: System, cols: u32, rows: u32) -> Result<Self, String> {
        let cmd = command(&sys)?;
        let pair = native_pty_system()
            .openpty(size(cols, rows)?)
            .map_err(error)?;
        let mut reader = pair.master.try_clone_reader().map_err(error)?;
        let mut writer = pair.master.take_writer().map_err(error)?;
        // Bounded channels apply backpressure when the window is not polling.
        let (tx, output) = mpsc::sync_channel(32);
        let (input, rx) = mpsc::sync_channel::<Vec<u8>>(8);
        thread::Builder::new()
            .name("nsh-pty-out".into())
            .spawn(move || {
                let mut buf = [0; CHUNK];
                loop {
                    match reader.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            if tx.send(buf[..n].to_vec()).is_err() {
                                break;
                            }
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(_) => break,
                    }
                }
            })
            .map_err(error)?;
        thread::Builder::new()
            .name("nsh-pty-in".into())
            .spawn(move || {
                while let Ok(bytes) = rx.recv() {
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
        let child = pair.slave.spawn_command(cmd).map_err(error)?;
        Ok(Self {
            master: pair.master,
            child: Some(child),
            input,
            output,
        })
    }

    /// Send UTF-8 input, including control characters from onData.
    pub fn write(&self, data: String) -> Result<(), String> {
        if data.len() > MAX_INPUT {
            return Err("PTY input exceeds 16 KiB".into());
        }
        self.input.try_send(data.into_bytes()).map_err(|e| match e {
            TrySendError::Full(_) => "PTY input queue full".into(),
            TrySendError::Disconnected(_) => "PTY closed".into(),
        })
    }

    /// Drain at most 32 KiB. Pass the raw bytes to Ghostty to preserve split code points.
    pub fn read(&self) -> Vec<u8> {
        self.output.try_iter().take(8).flatten().collect()
    }

    /// Update the PTY to match the actual grid reported by GhosttyTerminal.
    pub fn resize(&self, cols: u32, rows: u32) -> Result<(), String> {
        self.master.resize(size(cols, rows)?).map_err(error)
    }

    /// Refresh process state and reap a child which exited on its own.
    pub fn is_alive(&mut self) -> Result<bool, String> {
        if let Some(child) = self.child.as_mut() {
            if child.try_wait().map_err(error)?.is_none() {
                return Ok(true);
            }
            self.child = None;
        }
        Ok(false)
    }
}

impl Drop for LocalPty {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            // portable-pty gives Unix shells a grace period after SIGHUP.
            // Avoid waiting for that grace period on the UI thread.
            thread::spawn(move || {
                if !matches!(child.try_wait(), Ok(Some(_))) {
                    let _ = child.kill();
                    let _ = child.wait();
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        sync::Arc,
        time::{Duration, Instant},
    };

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

    #[test]
    fn local_pty_roundtrip() {
        let mut system = System::default();
        Arc::make_mut(&mut system.access)
            .declared
            .process
            .execute
            .push(SHELL.into());
        let mut pty = LocalPty::new(system, 80, 24).unwrap();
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
        pty.write("exit\r".into()).unwrap();
        while pty.is_alive().unwrap() {
            assert!(start.elapsed() < Duration::from_secs(15));
            thread::sleep(Duration::from_millis(20));
        }
    }
}
