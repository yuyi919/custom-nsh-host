use super::{LocalIndex, Query, Results, SearchIndex};
use crate::catalog::CatalogStore;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, RecvTimeoutError, SyncSender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use tokio::sync::oneshot;

type Reply = oneshot::Sender<Result<Value>>;
enum Work {
    Search(Query, Reply),
    Reset(Reply),
    Stop,
}

#[derive(Clone)]
pub(crate) struct Service {
    tx: SyncSender<Work>,
    warm: Arc<AtomicBool>,
    ttl: Duration,
}

impl Service {
    pub async fn search(&self, q: Query) -> Result<Value> {
        ensure!(
            !q.text.trim().is_empty() && q.text.chars().count() <= 256,
            "请输入 1–256 字的查询"
        );
        let (tx, rx) = oneshot::channel();
        self.tx
            .try_send(Work::Search(q, tx))
            .map_err(|_| anyhow::anyhow!("检索队列繁忙，请稍后重试"))?;
        rx.await.context("检索线程已退出")?
    }
    pub async fn reset(&self) -> Result<Value> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .try_send(Work::Reset(tx))
            .map_err(|_| anyhow::anyhow!("检索队列繁忙"))?;
        rx.await.context("检索线程已退出")?
    }
    pub fn info(&self) -> Value {
        json!({"warm":self.warm.load(Ordering::Acquire),"ttlSeconds":self.ttl.as_secs()})
    }
    pub fn stop(&self) {
        let _ = self.tx.send(Work::Stop);
    }
}

pub(crate) fn spawn(
    root: PathBuf,
    source: impl CatalogStore + 'static,
    gate: Arc<Mutex<()>>,
    ttl: Duration,
) -> Result<(Service, JoinHandle<()>)> {
    let (tx, rx) = mpsc::sync_channel::<Work>(4);
    let warm = Arc::new(AtomicBool::new(false));
    let service = Service {
        tx,
        warm: warm.clone(),
        ttl,
    };
    let handle = thread::Builder::new()
        .name("bookmark-search".into())
        .stack_size(8 << 20)
        .spawn(move || {
            let mut index: Option<Box<dyn SearchIndex>> = None;
            let mut idle = Instant::now();
            loop {
                let work = if index.is_none() {
                    rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
                } else {
                    rx.recv_timeout(ttl.saturating_sub(idle.elapsed()))
                };
                match work {
                    Ok(Work::Reset(reply)) => {
                        index = None;
                        warm.store(false, Ordering::Release);
                        let outcome = gate
                            .lock()
                            .map_err(|_| anyhow::anyhow!("写入线程异常"))
                            .and_then(|_hold| {
                                super::postings::Postings::clear(&root)?;
                                Ok(json!({"warm":false}))
                            });
                        let _ = reply.send(outcome);
                    }
                    Ok(Work::Search(q, reply)) => {
                        if reply.is_closed() {
                            continue;
                        }
                        let result = run(&root, &source, &gate, &mut index, &q);
                        if result.is_err() {
                            index = None;
                        }
                        idle = Instant::now();
                        warm.store(index.is_some(), Ordering::Release);
                        let _ = reply.send(result);
                    }
                    Err(RecvTimeoutError::Timeout) => {
                        index = None;
                        warm.store(false, Ordering::Release);
                    }
                    _ => break,
                }
            }
        })?;
    Ok((service, handle))
}

fn run(
    root: &Path,
    source: &dyn CatalogStore,
    gate: &Mutex<()>,
    index: &mut Option<Box<dyn SearchIndex>>,
    q: &Query,
) -> Result<Value> {
    if index.is_none() {
        let _hold = gate.lock().map_err(|_| anyhow::anyhow!("写入线程异常"))?;
        *index = Some(Box::new(LocalIndex::open(root, source)?));
    }
    let running = index.as_mut().expect("index initialized");
    let update = running.catch_up(source, gate)?;
    let ranking = running.search(q, 200)?;
    Ok(json!(Results { ranking, update }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        catalog::CatalogWriter,
        index::Mode,
        store::{Writer, tests::sample},
    };

    fn query(text: &str) -> Query {
        Query {
            text: text.into(),
            mode: Mode::Text,
        }
    }

    #[tokio::test]
    async fn cold_incremental_delete_and_automatic_ttl() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut writer = Writer::open(dir.path())?;
        let (req, s) = sample("<p>轻量全文检索。Quoted: Rust/Lmdb</p>");
        let id = writer.save(&req, s)?;
        writer.clean(id)?;
        let gate = Arc::new(Mutex::new(()));
        let (service, handle) = spawn(
            dir.path().into(),
            writer.reader()?,
            gate.clone(),
            Duration::from_millis(400),
        )?;
        assert_eq!(service.info()["warm"], false);
        let mdb = dir.path().join("derived-postings");
        assert!(!mdb.exists());
        let first = service.search(query("检索")).await?;
        assert_eq!(first["update"]["postingChanges"], 1);
        let mdb = crate::index::postings::env_key(&mdb)?;
        let closed = heed::env_closing_event(&mdb).context("活动环境缺少关闭事件")?;
        assert_eq!(first["ids"], json!([id]));
        assert_eq!(first["update"]["fullTextChanges"], 1);
        assert_eq!(service.info()["warm"], true);
        for q in ["量", "LMDB", "轻量", "rust"] {
            let res = service.search(query(q)).await?;
            assert_eq!(res["ids"], json!([id]));
            assert_eq!(res["update"]["fullTextChanges"], 0);
        }
        assert_eq!(service.search(query("索检")).await?["ids"], json!([]));
        {
            let _g = gate.lock().unwrap();
            writer.retag(id, vec!["dev/bookmarks".into()])?;
            writer.retag(id, vec!["dev/queue".into()])?;
        }
        let update = service.search(query("queue")).await?;
        assert_eq!(update["ids"], json!([id]));
        assert_eq!(update["update"]["fullTextChanges"], 1);
        assert_eq!(service.search(query("bookmarks")).await?["ids"], json!([]));
        tokio::time::timeout(Duration::from_secs(3), async {
            while service.info()["warm"] == true {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await?;
        assert!(closed.wait_timeout(Duration::from_secs(1)));
        assert!(heed::env_closing_event(&mdb).is_none());
        let reopened = service.search(query("queue")).await?;
        assert_eq!(reopened["update"]["fullTextChanges"], 1);
        assert_eq!(reopened["update"]["postingChanges"], 0);
        service.reset().await?;
        assert!(heed::env_closing_event(&mdb).is_none() && !mdb.join("data.mdb").exists());
        assert_eq!(
            service.search(query("queue")).await?["update"]["postingChanges"],
            1
        );
        {
            let _g = gate.lock().unwrap();
            writer.remove(id)?;
        }
        assert_eq!(service.search(query("检索")).await?["ids"], json!([]));
        service.stop();
        handle.join().unwrap();
        Ok(())
    }
}
