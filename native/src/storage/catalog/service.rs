//! One bounded mailbox per live namespace. The owner serializes all transactions.
//! A timed receive releases both caches even if no subsequent API call arrives.
use super::{
    model::{CatalogHits, CatalogIndexInfo, CatalogStore},
    postings::Postings,
    search::{LocalIndex, Query, SearchIndex},
    store::Catalog,
};
use anyhow::{Result, ensure};
use std::{
    path::Path,
    sync::mpsc::{self, RecvTimeoutError, SyncSender},
    thread,
    time::{Duration, Instant},
};
use tokio::sync::oneshot;

pub(super) struct Engine {
    // Drop the environment before releasing the file lock.
    index: Option<LocalIndex>,
    pub store: Catalog,
    ttl: Duration,
    last: Instant,
}

impl Engine {
    pub fn new(store: Catalog, ttl: Duration) -> Self {
        Self {
            store,
            index: None,
            ttl,
            last: Instant::now(),
        }
    }

    pub fn info(&self) -> CatalogIndexInfo {
        CatalogIndexInfo {
            warm: self.index.is_some(),
            ttl_seconds: self.ttl.as_secs() as u32,
        }
    }

    pub fn reset(&mut self) -> Result<()> {
        self.index = None;
        Postings::clear(&self.store.root)
    }

    pub fn search(&mut self, query: Query, limit: u32) -> Result<CatalogHits> {
        ensure!((1..=200).contains(&limit), "limit must be 1–200");
        let result = (|| {
            let view = self.store.snapshot()?;
            if self.index.is_none() {
                self.index = Some(LocalIndex::open(&self.store.root, view.as_ref())?);
            }
            let index = self.index.as_mut().expect("warm index");
            let mut hits = index.catch_up(view.as_ref())?;
            index.search(query, limit as usize, &mut hits)?;
            Ok(hits)
        })();
        if result.is_err() {
            self.index = None;
        }
        self.last = Instant::now();
        result
    }

    fn run(&mut self, rx: mpsc::Receiver<Work>) {
        loop {
            if self.index.is_some() && self.last.elapsed() >= self.ttl {
                self.index = None;
            }
            let next = if self.index.is_some() {
                rx.recv_timeout(self.ttl.saturating_sub(self.last.elapsed()))
            } else {
                rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
            };
            match next {
                Ok(work) => work(self),
                Err(RecvTimeoutError::Timeout) => self.index = None,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    }
}

type Work = Box<dyn FnOnce(&mut Engine) + Send>;
pub(super) struct Service(SyncSender<Work>);

impl Service {
    pub fn open(parent: &Path, ttl: Duration) -> Result<Self> {
        let store = Catalog::open(parent)?;
        let (tx, rx) = mpsc::sync_channel(12);
        thread::Builder::new()
            .name("local-catalog".into())
            .spawn(move || Engine::new(store, ttl).run(rx))?;
        Ok(Self(tx))
    }

    pub async fn call<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Engine) -> Result<T> + Send + 'static,
    ) -> Result<T, String> {
        let (tx, rx) = oneshot::channel();
        self.0
            .try_send(Box::new(move |engine| {
                if !tx.is_closed() {
                    let result = crate::storage::JOBS
                        .try_enter()
                        .map_err(anyhow::Error::msg)
                        .and_then(|_permit| work(engine));
                    let _ = tx.send(result);
                }
            }))
            .map_err(|_| "LocalCatalog: worker busy or closed")?;
        rx.await
            .map_err(|_| "LocalCatalog: worker stopped")?
            .map_err(|e| format!("LocalCatalog: {e}"))
    }
}
