//! One explicitly granted local processor. No shell, browser, network stack or
//! model dependency here. Only the launcher can select the absolute executable.
use super::{model::Patch, objects::check_file};
use crate::{
    background::Limit,
    storage::{StorePath, lifetime::Managed},
};
use anyhow::{Context, Result, ensure};
use process_wrap::std::{ChildWrapper, CommandWrap};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use tempfile::TempDir;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

static TOOLS: Limit = Limit::new("Catalog processor", 2);

pub(super) struct Controller {
    path: Option<PathBuf>,
    epoch: Arc<AtomicU64>,
    slot: Arc<Semaphore>,
}

impl Controller {
    pub fn new(path: &StorePath) -> Self {
        let tool = std::env::var("BALDRON_CATALOG_TOOL")
            .ok()
            .filter(|name| path.access.allows_process(name))
            .map(PathBuf::from)
            .filter(|p| p.is_absolute());
        Self {
            path: tool,
            epoch: Arc::new(AtomicU64::new(0)),
            slot: Arc::new(Semaphore::new(1)),
        }
    }

    pub fn cancel(&self) {
        self.epoch.fetch_add(1, Ordering::SeqCst);
    }

    pub async fn start(&self) -> Result<Invocation, String> {
        let exe = self.path.clone().ok_or(
            "LocalCatalog: configure and explicitly grant the processor's absolute executable path",
        )?;
        let slot = self
            .slot
            .clone()
            .try_acquire_owned()
            .map_err(|_| "LocalCatalog: processor busy")?;
        let epoch = self.epoch.clone();
        let number = epoch.load(Ordering::SeqCst);
        TOOLS
            .run(move || {
                let mut builder = tempfile::Builder::new();
                builder.prefix("catalog-");
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    builder.permissions(fs::Permissions::from_mode(0o700));
                }
                let dir = builder
                    .tempdir()
                    .map_err(|_| "LocalCatalog: cannot create private scratch directory")?;
                Ok(Invocation {
                    exe,
                    epoch,
                    number,
                    dir: Managed::new(|| Ok(Arc::new(dir)))?,
                    _slot: slot,
                })
            })
            .await
    }
}

pub(super) struct Invocation {
    exe: PathBuf,
    dir: Managed<TempDir>,
    epoch: Arc<AtomicU64>,
    number: u64,
    _slot: OwnedSemaphorePermit,
}

struct Child(Box<dyn ChildWrapper>);

impl Drop for Child {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            // EOF gives the processor a chance to release its own subprocesses.
            drop(self.0.stdin().take());
            let deadline = Instant::now() + Duration::from_secs(8);
            while Instant::now() < deadline && matches!(self.0.try_wait(), Ok(None)) {
                thread::sleep(Duration::from_millis(25));
            }
            if !matches!(self.0.try_wait(), Ok(Some(_))) {
                let _ = self.0.kill();
            }
        }
        let _ = self.0.wait();
    }
}

impl Invocation {
    pub fn path(&self) -> &Path {
        self.dir.get().path()
    }

    pub async fn run<T: DeserializeOwned + Send + 'static>(
        self,
        request: Value,
    ) -> Result<(Self, T), String> {
        TOOLS
            .run(move || {
                let value = self
                    .execute(request)
                    .map_err(|e| format!("LocalCatalog: {e}"))?;
                Ok((self, value))
            })
            .await
    }

    pub fn active(&self) -> Result<()> {
        ensure!(
            self.epoch.load(Ordering::SeqCst) == self.number,
            "操作已取消"
        );
        Ok(())
    }

    fn execute<T: DeserializeOwned>(&self, request: Value) -> Result<T> {
        self.active()?;
        let bytes = serde_json::to_vec(&request)?;
        ensure!(bytes.len() <= 128 << 10, "processor request too large");
        fs::write(self.path().join("request.json"), bytes)?;
        let mut cmd = Command::new(&self.exe);
        cmd.current_dir(self.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut wrapped = CommandWrap::from(cmd);
        #[cfg(unix)]
        wrapped.wrap(process_wrap::std::ProcessGroup::leader());
        #[cfg(windows)]
        wrapped
            .wrap(process_wrap::std::CreationFlags(
                windows::Win32::System::Threading::CREATE_NO_WINDOW.0,
            ))
            .wrap(process_wrap::std::JobObject)
            .wrap(process_wrap::std::KillOnDrop);
        let mut child = Child(
            wrapped
                .spawn()
                .context("无法运行本地处理工具，请检查安装路径")?,
        );
        let until = Instant::now() + Duration::from_secs(180);
        let status = loop {
            self.active()?;
            if let Some(status) = child.0.try_wait()? {
                break status;
            }
            ensure!(Instant::now() < until, "处理超时");
            thread::sleep(Duration::from_millis(40));
        };
        let response = self.path().join("response.json");
        check_file(&response)?;
        ensure!(
            fs::metadata(&response)
                .context("处理工具没有返回结果")?
                .len()
                <= 16 << 20,
            "invalid processor response size"
        );
        let mut envelope: Value = serde_json::from_slice(&fs::read(response)?)?;
        if let Some(error) = envelope.get("error").and_then(Value::as_str) {
            anyhow::bail!("{}", error.chars().take(512).collect::<String>())
        }
        ensure!(status.success(), "processor failed");
        Ok(serde_json::from_value(envelope["result"].take())?)
    }
}

pub(super) async fn transform(
    control: &Controller,
    service: &super::service::Service,
    id: u32,
    roles: Vec<String>,
    semantic: bool,
) -> Result<Option<String>, String> {
    let task = control.start().await?;
    let (task, files, roles) = service
        .call(move |e| {
            task.active()?;
            let files = e.store.stage(id, task.path(), &roles)?;
            Ok((task, files, roles))
        })
        .await?;
    let (task, patch) = task
        .run::<Patch>(serde_json::json!({"action":"transform","roles":roles,"files":files,"semantic":semantic}))
        .await?;
    service
        .call(move |e| {
            task.active()?;
            let warning = patch.warning.clone();
            e.store.patch(id, patch, || task.active())?;
            Ok(warning)
        })
        .await
}
