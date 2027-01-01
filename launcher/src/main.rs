//! SDK process supervisor. Keep it independent of NSH, GUI and application crates.
#[cfg(windows)]
fn main() -> std::io::Result<()> {
    use process_wrap::std::{CommandWrap, CreationFlags, JobObject, KillOnDrop};
    use std::{
        env,
        io::{Error, ErrorKind},
        os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::{Command, exit},
    };
    use windows::Win32::{
        Foundation::{HANDLE, WAIT_OBJECT_0},
        System::Threading::{
            CREATE_NO_WINDOW, GetExitCodeProcess, INFINITE, OpenProcess, PROCESS_SYNCHRONIZE,
            WaitForMultipleObjects,
        },
    };

    let usage = || {
        Error::new(
            ErrorKind::InvalidInput,
            "expected parent PID and executable",
        )
    };
    let mut args = env::args_os().skip(1);
    let pid = args
        .next()
        .and_then(|s| s.to_str()?.parse().ok())
        .ok_or_else(usage)?;
    // SAFETY: request only synchronization rights. The handle is not inheritable
    // and is immediately transferred to a single owning wrapper.
    let parent = unsafe {
        let handle = OpenProcess(PROCESS_SYNCHRONIZE, false, pid)?;
        OwnedHandle::from_raw_handle(handle.0)
    };
    let mut cmd = Command::new(args.next().ok_or_else(usage)?);
    cmd.args(args);
    let mut wrapped = CommandWrap::from(cmd);
    wrapped
        .wrap(CreationFlags(CREATE_NO_WINDOW.0))
        .wrap(JobObject)
        .wrap(KillOnDrop);
    let child = wrapped.spawn()?;

    // Wait for the CLI, not for the entire job. Its grandchildren might never
    // exit on their own. Also stop the job when the SDK process disappears.
    let cli = child
        .process_handle()
        .or_else(|| child.inner().process_handle())
        .ok_or_else(|| Error::other("missing CLI process handle"))?;
    let handles = [HANDLE(cli.as_raw_handle()), HANDLE(parent.as_raw_handle())];
    let mut code = 1;
    // SAFETY: both owning objects live until after the wait and exit code read.
    unsafe {
        let event = WaitForMultipleObjects(&handles, false, INFINITE);
        if event == WAIT_OBJECT_0 {
            GetExitCodeProcess(handles[0], &mut code)?;
        } else if event.0 != WAIT_OBJECT_0.0 + 1 {
            return Err(Error::last_os_error());
        }
    }
    drop(child);
    drop(parent);
    exit(code as i32)
}

#[cfg(not(windows))]
fn main() {
    eprintln!("nsh-launch is a Windows tool");
    std::process::exit(1);
}
