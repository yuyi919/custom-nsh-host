//! The one-shot capture tool owns all its direct children through process-wrap.
//! Chromium can double-fork helpers such as crashpad into another process
//! group. In containers PID 1 may not reap those helpers. Adopt them here.
//! Never consume an exit status still owned by a Child wrapper.
use nix::sys::{
    prctl,
    wait::{Id, WaitPidFlag, WaitStatus, waitid, waitpid},
};
use std::{
    collections::BTreeSet,
    sync::{LazyLock, Mutex, MutexGuard},
    time::{Duration, Instant},
};

type Children = BTreeSet<u32>;
static DIRECT: LazyLock<Option<Mutex<Children>>> = LazyLock::new(|| {
    // Do not supersede another supervisor or require prctl in restricted sandboxes.
    if prctl::get_child_subreaper().ok()? {
        return None;
    }
    prctl::set_child_subreaper(true).ok()?;
    Some(Mutex::new(Children::new()))
});

/// Reserve across spawn and registration, including when tests run in parallel.
pub(super) fn direct_children() -> Option<MutexGuard<'static, Children>> {
    DIRECT.as_ref()?.lock().ok()
}

pub(super) fn collect(finished: Option<u32>) {
    let Some(mut direct) = direct_children() else {
        return;
    };
    if let Some(pid) = finished {
        direct.remove(&pid);
    }
    let deadline = Instant::now() + Duration::from_millis(250);
    let flags = WaitPidFlag::WEXITED | WaitPidFlag::WNOHANG | WaitPidFlag::WNOWAIT;
    loop {
        match waitid(Id::All, flags) {
            Ok(WaitStatus::StillAlive) if direct.is_empty() && Instant::now() < deadline => {
                // Only the last child needs a little grace for detached helpers to exit.
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(status) => {
                let Some(pid) = status.pid() else {
                    return;
                };
                if direct.contains(&(pid.as_raw() as u32)) {
                    return;
                }
                if waitpid(pid, Some(WaitPidFlag::WNOHANG)).is_err() {
                    return;
                }
            }
            Err(_) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::child::Child;
    use anyhow::{Result, ensure};
    use nix::{errno::Errno, unistd::Pid};
    use std::{
        env, fs,
        process::{self, Command, Stdio},
    };

    #[test]
    fn separated_helper_and_direct_exit_status() -> Result<()> {
        const ROLE: &str = "FOLIO_REAPER_TEST";
        const TEST: &str = "child::linux::tests::separated_helper_and_direct_exit_status";
        let spawn = |role: &str| -> Result<Child> {
            let mut cmd = Command::new(env::current_exe()?);
            cmd.args(["--exact", TEST])
                .env(ROLE, role)
                .stdout(Stdio::null());
            Child::spawn(cmd)
        };
        match env::var(ROLE).as_deref() {
            Ok("helper") => process::exit(14),
            Ok("leader") => {
                let helper = spawn("helper")?;
                fs::write("helper.pid", helper.0.id().to_string())?;
                // Simulate a browser exiting without waiting for a detached process.
                process::exit(42);
            }
            _ => {}
        }
        if DIRECT.is_none() {
            return Ok(());
        }
        let dir = tempfile::tempdir()?;
        let mut cmd = Command::new(env::current_exe()?);
        cmd.current_dir(dir.path())
            .args(["--exact", TEST])
            .env(ROLE, "leader")
            .stdout(Stdio::null());
        let mut leader = Child::spawn(cmd)?;
        let deadline = Instant::now() + Duration::from_secs(10);
        let code = loop {
            if let Some(status) = leader.status()? {
                break status.code();
            }
            ensure!(Instant::now() < deadline, "direct child did not exit");
            std::thread::sleep(Duration::from_millis(10));
        };
        assert_eq!(code, Some(42));
        drop(leader);
        let pid = Pid::from_raw(fs::read_to_string(dir.path().join("helper.pid"))?.parse()?);
        loop {
            collect(None);
            if waitid(
                Id::Pid(pid),
                WaitPidFlag::WEXITED | WaitPidFlag::WNOWAIT | WaitPidFlag::WNOHANG,
            ) == Err(Errno::ECHILD)
            {
                return Ok(());
            }
            ensure!(Instant::now() < deadline, "detached exit not reaped");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
