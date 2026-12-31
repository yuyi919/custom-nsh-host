//! The HTTP runtime never owns a database handle, a browser or a search engine.
use crate::{
    browser,
    catalog::{CatalogStore, CatalogWriter},
    index,
    model::{Capture, Id},
    store::Writer,
};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender},
    },
    thread::{self, JoinHandle},
};
use tokio::sync::oneshot;

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum Request {
    Capture {
        request: Capture,
    },
    Rebuild {
        id: Id,
    },
    Retag {
        id: Id,
        slugs: Vec<String>,
    },
    Remove {
        id: Id,
    },
    Search {
        query: index::Query,
    },
    IndexInfo,
    ResetIndex,
    Cancel,
    Status,
    List,
    Detail {
        id: Id,
        #[serde(default)]
        page: u32,
    },
}

#[derive(Clone, Default, Serialize)]
struct Job {
    running: bool,
    phase: &'static str,
    id: Option<Id>,
    error: Option<String>,
    warning: Option<String>,
    seq: u64,
}

#[derive(Clone, Default)]
struct Progress {
    job: Arc<Mutex<Job>>,
    cancel: Arc<AtomicBool>,
}

impl Progress {
    fn snapshot(&self) -> Value {
        json!(*self.job.lock().unwrap())
    }
    fn begin(&self) -> Result<()> {
        let mut job = self.job.lock().unwrap();
        ensure!(!job.running, "正在处理另一项操作");
        self.cancel.store(false, Ordering::Relaxed);
        *job = Job {
            running: true,
            phase: "queued",
            seq: job.seq + 1,
            ..Default::default()
        };
        Ok(())
    }
    fn phase(&self, phase: &'static str, id: Option<Id>) {
        let mut job = self.job.lock().unwrap();
        job.id = id;
        job.phase = phase;
    }
    fn finish(&self, result: Result<()>) {
        let mut job = self.job.lock().unwrap();
        job.running = false;
        job.phase = if result.is_ok() { "done" } else { "failed" };
        job.error = result
            .err()
            .map(|e| format!("{e:#}").chars().take(700).collect());
    }
}

type Read = (Request, oneshot::Sender<Result<Value>>);

#[derive(Clone)]
pub(crate) struct Queue {
    read: SyncSender<Option<Read>>,
    write: SyncSender<Option<Request>>,
    state: Progress,
    search: index::Service,
}

impl Queue {
    pub async fn submit(&self, request: Request) -> Result<Value> {
        match request {
            Request::Search { query } => self.search.search(query).await,
            Request::IndexInfo => Ok(self.search.info()),
            Request::ResetIndex => self.search.reset().await,
            Request::Cancel => {
                if self.state.job.lock().unwrap().phase == "capturing" {
                    self.state.cancel.store(true, Ordering::Relaxed);
                }
                Ok(self.state.snapshot())
            }
            Request::Status => Ok(self.state.snapshot()),
            Request::List | Request::Detail { .. } => {
                let (tx, rx) = oneshot::channel();
                self.read
                    .try_send(Some((request, tx)))
                    .map_err(|_| anyhow::anyhow!("阅读队列繁忙"))?;
                rx.await.context("读取线程已退出")?
            }
            _ => {
                self.state.begin()?;
                if self.write.try_send(Some(request)).is_err() {
                    self.state.finish(Err(anyhow::anyhow!("写入队列不可用")));
                }
                Ok(self.state.snapshot())
            }
        }
    }
}

pub(crate) struct Workers {
    pub queue: Queue,
    reader: JoinHandle<()>,
    writer: JoinHandle<()>,
    search_thread: JoinHandle<()>,
}

impl Workers {
    pub fn start(root: &Path) -> Result<Self> {
        let mut catalog = Writer::open(root)?;
        let source = catalog.reader()?;
        let gate = Arc::new(Mutex::new(()));
        let ttl = std::env::var("BOOKMARK_TTL_SECONDS")
            .ok()
            .map(|s| s.parse::<u64>())
            .transpose()?
            .unwrap_or(120);
        ensure!(
            (1..=3600).contains(&ttl),
            "BOOKMARK_TTL_SECONDS 应为 1 至 3600 秒"
        );
        let (search, search_thread) = index::spawn(
            root.to_owned(),
            catalog.reader()?,
            gate.clone(),
            std::time::Duration::from_secs(ttl),
        )?;
        let (write, wr) = mpsc::sync_channel(1);
        let (read, rd) = mpsc::sync_channel::<Option<Read>>(8);
        let queue = Queue {
            read,
            write,
            state: Progress::default(),
            search,
        };
        let progress = queue.state.clone();
        let writer = thread::Builder::new()
            .name("bookmark-writer".into())
            .stack_size(8 << 20)
            .spawn(move || {
                while let Ok(Some(request)) = wr.recv() {
                    let result = mutate(&mut catalog, request, &progress, &gate);
                    progress.finish(result);
                }
            })?;
        let reader = thread::Builder::new()
            .name("bookmark-reader".into())
            .spawn(move || {
                while let Ok(Some((request, tx))) = rd.recv() {
                    if !tx.is_closed() {
                        let _ = tx.send(read_from(&source, request));
                    }
                }
            })?;
        Ok(Self {
            queue,
            reader,
            writer,
            search_thread,
        })
    }

    pub fn stop(self) -> Result<()> {
        self.queue.state.cancel.store(true, Ordering::Relaxed);
        let _ = self.queue.read.send(None);
        self.queue.search.stop();
        let search = self.search_thread.join();
        let _ = self.queue.write.send(None);
        let reader = self.reader.join();
        let writer = self.writer.join();
        ensure!(
            reader.is_ok() && writer.is_ok() && search.is_ok(),
            "工作线程异常结束"
        );
        Ok(())
    }
}

fn read_from(store: &dyn CatalogStore, request: Request) -> Result<Value> {
    match request {
        Request::List => {
            let (items, point) = store.list()?;
            Ok(json!({"items":items,"rev":point.rev}))
        }
        Request::Detail { id, page } => Ok(json!(store.detail(id, page)?)),
        _ => bail!("不支持的读操作"),
    }
}

fn mutate(
    store: &mut dyn CatalogWriter,
    request: Request,
    progress: &Progress,
    gate: &Mutex<()>,
) -> Result<()> {
    let lock = || gate.lock().map_err(|_| anyhow::anyhow!("写入线程异常"));
    let id = match request {
        Request::Capture { request } => {
            let input = request.validate()?;
            progress.phase("capturing", None);
            let snap = browser::capture(&input, &progress.cancel)?;
            progress.phase("saving", None);
            ensure!(!progress.cancel.load(Ordering::Relaxed), "归档已取消");
            let _guard = lock()?;
            store.save(&input, snap)?
        }
        Request::Rebuild { id } => id,
        Request::Retag { id, slugs } => {
            progress.phase("saving", Some(id));
            let _guard = lock()?;
            return store.retag(id, slugs);
        }
        Request::Remove { id } => {
            let _guard = lock()?;
            return store.remove(id);
        }
        _ => bail!("不支持的写操作"),
    };
    // The commit before this point is sufficient to retry everything below offline.
    progress.phase("cleaning", Some(id));
    let cleaned = {
        let _guard = lock()?;
        store.clean(id)
    };
    // A canvas-only page may have no readable text. Its image is still useful.
    if let Some(bytes) = store.picture(id)? {
        progress.phase("encoding", Some(id));
        let visual = index::features::derive(&bytes)?;
        let _guard = lock()?;
        store.save_visual(id, &visual)?;
        progress.job.lock().unwrap().warning = visual.warning;
    }
    cleaned
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    #[ignore = "requires installed Chrome / Edge / Chromium"]
    async fn reads_stay_responsive_during_capture_and_cancel() -> Result<()> {
        let root = tempfile::tempdir()?;
        let server = crate::test_site::Fixture::new(crate::test_site::PAGE.into());
        let workers = Workers::start(root.path())?;
        let api = &workers.queue;
        let request = Capture {
            url: server.url.clone(),
            slugs: vec![],
            options: crate::Options {
                wait_ms: 30_000,
                ..Default::default()
            },
        };
        api.submit(Request::Capture { request }).await?;
        let limit = tokio::time::Duration::from_secs(4);
        tokio::time::timeout(limit, async {
            while api.state.snapshot()["phase"] != "capturing" {
                tokio::task::yield_now().await;
            }
        })
        .await?;
        assert!(api.submit(Request::Remove { id: 1 }).await.is_err());
        let list = tokio::time::timeout(limit, api.submit(Request::List)).await??;
        assert_eq!(list["rev"], 0);
        tokio::time::sleep(tokio::time::Duration::from_millis(600)).await;
        api.submit(Request::Cancel).await?;
        tokio::time::timeout(limit, async {
            while api.state.snapshot()["running"] == true {
                tokio::time::sleep(tokio::time::Duration::from_millis(30)).await;
            }
        })
        .await?;
        assert_eq!(api.state.snapshot()["phase"], "failed");
        assert_eq!(api.submit(Request::List).await?["items"], json!([]));
        workers.stop()
    }
}
