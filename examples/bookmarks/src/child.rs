//! One entry point for both direct children. A failed operation must reap its tree too.
use anyhow::{Context, Result};
use process_wrap::std::{ChildWrapper, CommandWrap};
use std::process::{Command, ExitStatus};

pub(crate) struct Child(Box<dyn ChildWrapper>);

impl Child {
    pub(crate) fn spawn(command: Command) -> Result<Self> {
        let mut wrapped = CommandWrap::from(command);
        #[cfg(unix)]
        wrapped.wrap(process_wrap::std::ProcessGroup::leader());
        #[cfg(windows)]
        wrapped
            .wrap(process_wrap::std::CreationFlags(
                windows::Win32::System::Threading::CREATE_NO_WINDOW.0,
            ))
            .wrap(process_wrap::std::JobObject)
            .wrap(process_wrap::std::KillOnDrop);
        Ok(Self(wrapped.spawn().context("启动子进程失败")?))
    }

    pub(crate) fn status(&mut self) -> Result<Option<ExitStatus>> {
        Ok(self.0.try_wait()?)
    }
}

impl Drop for Child {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}
