//! Fixed read-only operations. No shell, network, background watcher or writes.
use super::*;
use std::{
    fs,
    io::Read,
    process::{ChildStdout, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const OUTPUT_LIMIT: usize = 2 * 1024 * 1024;
const CHANGE_LIMIT: usize = 200;
const TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct GitChange {
    pub code: String,
    pub path: String,
}

#[derive(Default, Debug, Clone, PartialEq, JsObject)]
pub struct GitReport {
    pub available: bool,
    pub found: bool,
    pub version: String,
    pub root: String,
    pub branch: String,
    pub head: String,
    pub ahead: u32,
    pub behind: u32,
    pub staged: u32,
    pub unstaged: u32,
    pub untracked: u32,
    pub conflicts: u32,
    pub truncated: bool,
    pub changes: Vec<GitChange>,
}

fn program() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let exe = if cfg!(windows) { "git.exe" } else { "git" };
    // Do not let the requested directory supply an executable via a relative PATH.
    std::env::split_paths(&path)
        .filter(|p| p.is_absolute())
        .map(|p| p.join(exe))
        .find(|p| p.is_file())
}

fn command(git: &Path, repo: Option<&Path>, args: &[&str]) -> Result<Vec<u8>, String> {
    let mut cmd = Command::new(git);
    cmd.env_clear()
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped());
    for key in ["SystemRoot", "WINDIR", "TEMP", "TMP", "TMPDIR", "LANG"] {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    cmd.env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", null)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_ALLOW_PROTOCOL", "")
        .env("LC_ALL", "C");
    if let Some(root) = repo {
        cmd.env("GIT_DIR", root.join(".git"))
            .env("GIT_WORK_TREE", root)
            .current_dir(root)
            .args([
                "--no-optional-locks",
                "--no-pager",
                "-c",
                "core.fsmonitor=false",
                "-c",
                "core.untrackedCache=false",
                "-c",
                "core.quotepath=false",
                "-c",
                "submodule.recurse=false",
            ])
            .arg("-c")
            .arg(format!("core.hooksPath={null}"));
    }
    cmd.args(args);
    capture(cmd, TIMEOUT, OUTPUT_LIMIT)
}

#[cfg(unix)]
fn prepare(pipe: &ChildStdout) -> Result<(), String> {
    use nix::fcntl::{FcntlArg, OFlag, fcntl};
    let flags = fcntl(pipe, FcntlArg::F_GETFL).map_err(|_| "Git: cannot inspect pipe")?;
    fcntl(
        pipe,
        FcntlArg::F_SETFL(OFlag::from_bits_truncate(flags) | OFlag::O_NONBLOCK),
    )
    .map_err(|_| "Git: cannot configure pipe")?;
    Ok(())
}

#[cfg(unix)]
fn read_available(pipe: &mut ChildStdout, buf: &mut [u8]) -> Result<Option<usize>, String> {
    match pipe.read(buf) {
        Ok(n) => Ok(Some(n)),
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
            ) =>
        {
            Ok(None)
        }
        Err(_) => Err("Git: cannot read output".into()),
    }
}
#[cfg(windows)]
fn read_available(pipe: &mut ChildStdout, buf: &mut [u8]) -> Result<Option<usize>, String> {
    use std::os::windows::io::AsRawHandle;
    use windows::{
        Win32::{
            Foundation::{ERROR_BROKEN_PIPE, HANDLE},
            System::Pipes::PeekNamedPipe,
        },
        core::HRESULT,
    };
    let mut bytes = 0u32;
    // SAFETY: pipe owns the handle for the whole call, and bytes is valid for
    // the synchronous write. No other reader can consume the announced bytes.
    let peek = unsafe {
        PeekNamedPipe(
            HANDLE(pipe.as_raw_handle()),
            None,
            0,
            None,
            Some(&mut bytes),
            None,
        )
    };
    match peek {
        Err(e) if e.code() == HRESULT::from_win32(ERROR_BROKEN_PIPE.0) => Ok(Some(0)),
        Err(_) => Err("Git: cannot inspect pipe".into()),
        Ok(_) if bytes == 0 => Ok(None),
        Ok(_) => {
            let count = buf.len().min(bytes as usize);
            pipe.read(&mut buf[..count])
                .map(Some)
                .map_err(|_| "Git: cannot read output".into())
        }
    }
}

// Command stdout is drained on this worker. A child or wrapper retaining a
// pipe cannot strand a reader thread or escape the operation deadline.
fn capture(cmd: Command, timeout: Duration, limit: usize) -> Result<Vec<u8>, String> {
    use process_wrap::std::*;
    let mut cmd = CommandWrap::from(cmd);
    #[cfg(unix)]
    cmd.wrap(ProcessGroup::leader());
    #[cfg(windows)]
    cmd.wrap(CreationFlags(
        windows::Win32::System::Threading::CREATE_NO_WINDOW.0,
    ))
    .wrap(JobObject);
    let mut child = cmd.spawn().map_err(|_| "Git: cannot start executable")?;
    let until = Instant::now() + timeout;
    let result = (|| {
        let mut pipe = child.stdout().take().ok_or("Git: missing output")?;
        #[cfg(unix)]
        prepare(&pipe)?;
        let mut buf = [0u8; 16384];
        let mut data = Vec::new();
        let mut eof = false;
        while Instant::now() < until {
            if !eof {
                match read_available(&mut pipe, &mut buf)? {
                    Some(0) => eof = true,
                    Some(n) => {
                        if data.len() + n > limit {
                            return Err("Git: output exceeds limit".to_owned());
                        }
                        data.extend_from_slice(&buf[..n]);
                        continue;
                    }
                    None => {}
                }
            }
            if eof
                && let Some(status) = child
                    .try_wait()
                    .map_err(|_| "Git: cannot read exit status")?
            {
                return Ok((status, data));
            }
            thread::sleep(Duration::from_millis(3));
        }
        Err("Git: command timed out".into())
    })();
    match result {
        Ok((status, data)) if status.success() => Ok(data),
        Ok(_) => Err("Git: repository unavailable, unsafe or unsupported".into()),
        Err(e) => {
            // kill() waits for the Unix process group or Windows job.
            if child.kill().is_err() {
                let _ = child.try_wait();
            }
            Err(e)
        }
    }
}

fn pointer(path: &Path, prefix: &str) -> Result<PathBuf, String> {
    let mut body = String::new();
    fs::File::open(path)
        .and_then(|f| f.take(8193).read_to_string(&mut body))
        .map_err(|_| "Git: unreadable metadata pointer")?;
    let target = body
        .trim_end_matches(['\r', '\n'])
        .strip_prefix(prefix)
        .filter(|s| !s.is_empty() && s.len() < 8192 && !s.contains(['\r', '\n', '\0']))
        .ok_or("Git: invalid metadata pointer")?;
    Ok(path.parent().ok_or("Git: invalid path")?.join(target))
}

fn discover(scope: &Scope, dir: &Path) -> Result<Option<PathBuf>, String> {
    for parent in dir.ancestors().take(128) {
        let Ok(root) = scope.read(parent) else { break };
        let marker = root.join(".git");
        let info = match fs::symlink_metadata(&marker) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return Err("Git: cannot read repository marker".into()),
        };
        let gitdir = if info.is_file() {
            let raw = pointer(&marker, "gitdir: ")?;
            let canonical =
                nsh_core::access::canonicalize(&raw).map_err(|_| "Git: invalid worktree")?;
            let target = scope.read(&canonical)?;
            if !target.is_dir() {
                return Err("Git: invalid worktree".into());
            }
            target
        } else if info.is_dir() {
            scope.read(&marker)?
        } else {
            return Err("Git: unsupported repository marker".into());
        };
        let common = gitdir.join("commondir");
        if common
            .try_exists()
            .map_err(|_| "Git: missing common directory")?
        {
            let raw = pointer(&scope.read(&common)?, "")?;
            // Linked worktrees commonly point to ../.. . Authorize the actual target.
            let canonical = nsh_core::access::canonicalize(&raw)
                .map_err(|_| "Git: invalid common directory")?;
            let target = scope.read(&canonical)?;
            if !target.is_dir() {
                return Err("Git: invalid common directory".into());
            }
        }
        return Ok(Some(root));
    }
    Ok(None)
}

fn parse(out: &[u8], report: &mut GitReport) -> Result<(), String> {
    for record in out.split(|b| *b == 0).filter(|v| !v.is_empty()) {
        let text = std::str::from_utf8(record).map_err(|_| "Git: non-UTF-8 path")?;
        if let Some(s) = text.strip_prefix("# branch.head ") {
            report.branch = s.into();
            continue;
        }
        if let Some(s) = text.strip_prefix("# branch.oid ") {
            report.head = s.into();
            continue;
        }
        if let Some(s) = text.strip_prefix("# branch.ab ") {
            if let Some((a, b)) = s.split_once(' ') {
                report.ahead = a.trim_start_matches('+').parse().unwrap_or_default();
                report.behind = b.trim_start_matches('-').parse().unwrap_or_default();
            }
            continue;
        }
        if text.starts_with("# ") {
            continue;
        }
        let (code, path) = if let Some(path) = text.strip_prefix("? ") {
            report.untracked += 1;
            ("??", path)
        } else if text.starts_with("1 ") || text.starts_with("u ") {
            let conflict = text.starts_with("u ");
            let mut fields = text.splitn(if conflict { 11 } else { 9 }, ' ');
            let code = fields
                .nth(1)
                .filter(|v| v.len() == 2)
                .ok_or("Git: missing status")?;
            let path = fields
                .nth(if conflict { 8 } else { 6 })
                .ok_or("Git: missing path")?;
            if conflict {
                report.conflicts += 1
            } else {
                report.staged += u32::from(code.as_bytes()[0] != b'.');
                report.unstaged += u32::from(code.as_bytes()[1] != b'.');
            }
            (code, path)
        } else {
            return Err("Git: unexpected porcelain status".into());
        };
        if report.changes.len() < CHANGE_LIMIT {
            report.changes.push(GitChange {
                code: code.into(),
                path: path.into(),
            })
        } else {
            report.truncated = true
        }
    }
    Ok(())
}

pub(super) fn status(scope: &Scope, path: &Path) -> Result<GitReport, String> {
    if !scope.access.allows_process("git") {
        return Err("Git: capabilities.process.execute for git required".into());
    }
    let path = scope.read(path)?;
    if !path.is_dir() {
        return Err("Git: expected a directory".into());
    }
    inspect(scope, &path, program().as_deref())
}

fn inspect(scope: &Scope, path: &Path, git: Option<&Path>) -> Result<GitReport, String> {
    let Some(git) = git else {
        return Ok(GitReport::default());
    };
    let version = command(git, None, &["--version"])?;
    let version = std::str::from_utf8(&version)
        .ok()
        .and_then(|s| s.strip_prefix("git version "))
        .ok_or("Git: version unavailable")?
        .trim()
        .to_owned();
    let mut report = GitReport {
        available: true,
        version,
        ..Default::default()
    };
    let Some(root) = discover(scope, path)? else {
        return Ok(report);
    };
    // The command has isolated global/system configuration. Also inspect
    // config.worktree (which --local alone would omit) without expanding includes.
    let config = command(
        git,
        Some(&root),
        &["config", "--name-only", "--no-includes", "-z", "--list"],
    )?;
    if config.split(|b| *b == 0).any(|key| {
        let key = String::from_utf8_lossy(key).to_ascii_lowercase();
        key.starts_with("include.")
            || key.starts_with("includeif.")
            || (key.starts_with("filter.")
                && (key.ends_with(".process") || key.ends_with(".clean")))
    }) {
        return Err("Git: includes or external filters in local config are unsupported".into());
    }
    let bytes = command(
        git,
        Some(&root),
        &[
            "status",
            "--porcelain=v2",
            "--branch",
            "-z",
            "--untracked-files=normal",
            "--ignore-submodules=all",
            "--no-renames",
        ],
    )?;
    parse(&bytes, &mut report)?;
    report.found = true;
    report.root = display(&root)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovers_real_repo_without_writing_index() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let nested = root.join("子目录");
        fs::create_dir(&nested).unwrap();
        let mut scope = grant(root);
        assert!(!inspect(&scope, root, None).unwrap().available);
        assert!(!status(&scope, root).unwrap().found);
        let git = program().expect("Git required for integration test");
        for args in [
            &["init", "-q", "-b", "test-main"][..],
            &["config", "core.autocrlf", "false"][..],
        ] {
            assert!(
                Command::new(&git)
                    .args(args)
                    .current_dir(root)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        let file = root.join("文件 1.txt");
        fs::write(&file, "version one").unwrap();
        assert!(
            Command::new(&git)
                .args(["add", "--"])
                .arg(&file)
                .current_dir(root)
                .status()
                .unwrap()
                .success()
        );
        fs::write(file, "new").unwrap();
        fs::write(root.join("未跟踪 2.md"), "data").unwrap();
        let index = root.join(".git/index");
        let original = fs::read(&index).unwrap();
        let report = status(&scope, &nested).unwrap();
        assert!(report.found && report.available);
        assert_eq!(report.branch, "test-main");
        assert_eq!(
            (report.staged, report.unstaged, report.untracked),
            (1, 1, 1)
        );
        assert!(
            report
                .changes
                .iter()
                .any(|c| c.path == "文件 1.txt" && c.code == "AM")
        );
        assert!(
            report
                .changes
                .iter()
                .any(|c| c.path == "未跟踪 2.md" && c.code == "??")
        );
        assert_eq!(fs::read(index).unwrap(), original);
        Arc::make_mut(&mut scope.access).declared.fs.read = vec![display(&nested).unwrap()];
        assert!(!status(&scope, &nested).unwrap().found);
        Arc::make_mut(&mut scope.access)
            .declared
            .process
            .execute
            .clear();
        assert!(status(&scope, &nested).is_err());
    }

    #[test]
    fn refuses_repo_filters_and_includes_in_worktree_config() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let scope = grant(root);
        let git = program().unwrap();
        for args in [
            &["init", "-q"][..],
            &["config", "extensions.worktreeConfig", "true"][..],
        ] {
            assert!(
                Command::new(&git)
                    .args(args)
                    .current_dir(root)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        let local = root.join(".git/config.worktree");
        for config in [
            "[filter \"text\"]\n clean = disabled",
            "[include]\n path = unavailable",
        ] {
            fs::write(&local, config).unwrap();
            assert!(status(&scope, root).unwrap_err().contains("unsupported"));
        }
    }

    #[test]
    fn relative_worktree_pointer_must_resolve_inside_grant() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("project");
        let metadata = root.path().join("metadata");
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir_all(&metadata).unwrap();
        fs::write(dir.join(".git"), "gitdir: ../metadata\n").unwrap();
        assert!(discover(&grant(&dir), &dir).is_err());
        assert!(discover(&grant(root.path()), &dir).unwrap().is_some());
    }

    #[test]
    fn limited_git_capture() {
        let git = program().unwrap();
        let make_cmd = || {
            let mut cmd = Command::new(&git);
            cmd.arg("--version")
                .stdout(Stdio::piped())
                .stdin(Stdio::null())
                .stderr(Stdio::null());
            cmd
        };
        for _ in 0..3 {
            assert!(
                capture(make_cmd(), Duration::ZERO, 1024)
                    .unwrap_err()
                    .contains("timed out")
            );
            assert!(
                capture(make_cmd(), TIMEOUT, 3)
                    .unwrap_err()
                    .contains("limit")
            );
        }
        assert!(
            capture(make_cmd(), TIMEOUT, 1024)
                .unwrap()
                .starts_with(b"git version")
        );
    }

    // Use this test binary for both processes, so the same case covers
    // process groups and Windows Job Objects without relying on a shell.
    #[test]
    fn wrapper_retaining_pipe_is_bounded() {
        const ROLE: &str = "NSH_TEST_GIT_PIPE_HOLDER";
        const TEST: &str = "files::git::tests::wrapper_retaining_pipe_is_bounded";
        let run = |role: &str| {
            let mut cmd = Command::new(std::env::current_exe().unwrap());
            cmd.args(["--exact", TEST]).env(ROLE, role);
            cmd
        };
        match std::env::var(ROLE).as_deref() {
            Ok("wrapper") => {
                let _ = run("holder").status().unwrap();
                return;
            }
            Ok("exiting") => {
                // Deliberately leave the pipe to the descendant alone.
                drop(run("holder").spawn().unwrap());
                return;
            }
            Ok("holder") => {
                let lock = fs::File::create_new("holder.lock").unwrap();
                lock.try_lock().unwrap();
                fs::write("ready", []).unwrap();
                thread::sleep(Duration::from_secs(10));
                drop(lock);
                return;
            }
            _ => {}
        }
        for role in ["wrapper", "exiting"] {
            let tmp = tempfile::tempdir().unwrap();
            let mut cmd = run(role);
            cmd.current_dir(tmp.path())
                .stdout(Stdio::piped())
                .stderr(Stdio::null());
            let start = Instant::now();
            assert!(
                capture(cmd, Duration::from_secs(2), 4096)
                    .unwrap_err()
                    .contains("timed out")
            );
            assert!(start.elapsed() < Duration::from_secs(7));
            assert!(
                tmp.path().join("ready").exists(),
                "descendant did not start"
            );
            let lock = fs::File::options()
                .write(true)
                .open(tmp.path().join("holder.lock"))
                .unwrap();
            // A grandchild may be reparented before its file descriptions
            // close. It must release the lock well before its own 10 s timer.
            let deadline = Instant::now() + Duration::from_secs(1);
            while let Err(err) = lock.try_lock() {
                assert!(
                    matches!(err, fs::TryLockError::WouldBlock) && Instant::now() < deadline,
                    "a descendant survived cancellation: {err}"
                );
                thread::sleep(Duration::from_millis(5));
            }
        }
    }

    #[test]
    fn parses_nul_records_and_caps_rows() {
        let mut report = GitReport::default();
        let mut data = b"# branch.ab +3 -2\0u UU N... 1 2 3 4 a b c file name\0".to_vec();
        for i in 0..300 {
            data.extend(format!("? file {i}\0").as_bytes());
        }
        parse(&data, &mut report).unwrap();
        assert_eq!(
            (
                report.ahead,
                report.behind,
                report.conflicts,
                report.untracked
            ),
            (3, 2, 1, 300)
        );
        assert_eq!(report.changes[0].path, "file name");
        assert!(report.truncated);
        assert_eq!(report.changes.len(), CHANGE_LIMIT);
    }
}
