//! Windows-only development CLI supervisor. It does not load the capture tool.
#[cfg(windows)]
fn main() -> std::io::Result<()> {
    use process_wrap::std::{CommandWrap, CreationFlags, JobObject, KillOnDrop};
    use std::{
        env,
        process::{Command, exit},
    };
    let mut args = env::args_os().skip(1);
    let mut cmd = Command::new(args.next().expect("expected NSH CLI path"));
    cmd.args(args);
    let mut wrapped = CommandWrap::from(cmd);
    wrapped
        .wrap(CreationFlags(
            windows::Win32::System::Threading::CREATE_NO_WINDOW.0,
        ))
        .wrap(JobObject)
        .wrap(KillOnDrop);
    let mut child = wrapped.spawn()?;
    let code = child.wait()?.code().unwrap_or(1);
    drop(child);
    exit(code)
}

#[cfg(not(windows))]
fn main() {}
