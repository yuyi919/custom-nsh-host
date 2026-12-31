//! One entry point for the capture browser. A failed operation must reap its tree too.
use anyhow::{Context, Result};
use process_wrap::std::{ChildWrapper, CommandWrap};
use std::process::{Command, ExitStatus};

#[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
mod linux;

pub(crate) struct Child(Box<dyn ChildWrapper>);

impl Child {
    pub(crate) fn spawn(command: Command) -> Result<Self> {
        let mut wrapped = CommandWrap::from(command);
        #[cfg(unix)]
        wrapped.wrap(process_wrap::std::ProcessGroup::leader());
        #[cfg(target_os = "linux")]
        wrapped.wrap(process_wrap::std::PropagateThreadDeath::default());
        #[cfg(windows)]
        wrapped
            .wrap(process_wrap::std::CreationFlags(
                windows::Win32::System::Threading::CREATE_NO_WINDOW.0,
            ))
            .wrap(process_wrap::std::JobObject)
            .wrap(process_wrap::std::KillOnDrop);
        #[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
        let registration = linux::direct_children();
        let child = wrapped.spawn().context("启动子进程失败")?;
        #[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
        if let Some(mut direct) = registration {
            direct.insert(child.id());
        }
        Ok(Self(child))
    }

    pub(crate) fn status(&mut self) -> Result<Option<ExitStatus>> {
        #[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
        linux::collect(None);
        Ok(self.0.try_wait()?)
    }
}

impl Drop for Child {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
        #[cfg(all(target_os = "linux", not(target_env = "uclibc")))]
        linux::collect(Some(self.0.id()));
    }
}
