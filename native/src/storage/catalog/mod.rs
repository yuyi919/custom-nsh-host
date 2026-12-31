//! A namespace owns a SQLite catalog, immutable objects and rebuildable projections.
//! No browser or inference runtime is linked into the host.
mod features;
mod fulltext;
mod model;
mod objects;
mod postings;
mod search;
mod service;
mod store;
mod terms;
#[cfg(test)]
mod tests;
mod tool;

use super::{JOBS, StorePath, lifetime::Managed, sdr::Sdr};
use model::*;
use nsh_core::prelude::*;
use search::Query;
use service::Service;
use std::{sync::Arc, time::Duration};
use tool::Controller;

struct Session {
    service: Service,
    tools: Controller,
}

/// One application-local, single-writer namespace. No raw SQL or caller-selected file paths.
#[class]
pub struct LocalCatalog {
    session: Managed<Session>,
}

impl LocalCatalog {
    fn session(this: &Instance<Self>) -> Result<Arc<Session>, String> {
        if this.is_disposed() {
            return Err("LocalCatalog: disposed".into());
        }
        Ok(this.with(|h| h.session.share()))
    }
}

impl Drop for LocalCatalog {
    fn drop(&mut self) {
        self.session.share().tools.cancel();
    }
}

#[class]
impl LocalCatalog {
    /// Grant read and write on the app's baldron-search directory. Idle seconds 0 selects 120.
    pub async fn open(sys: System, namespace: String, idle_seconds: u32) -> Result<Self, String> {
        if idle_seconds > 86400 {
            return Err("LocalCatalog: maximum idle timeout is one day".into());
        }
        let ttl = Duration::from_secs(if idle_seconds == 0 {
            120
        } else {
            idle_seconds as u64
        });
        let path = StorePath::new(sys, namespace)?;
        JOBS.run(move || {
            let session = Managed::new(|| {
                let tools = Controller::new(&path);
                let service = Service::open(&path.directory()?, ttl)
                    .map_err(|e| format!("LocalCatalog: {e}"))?;
                Ok(Arc::new(Session { service, tools }))
            })?;
            Ok(Self { session })
        })
        .await
    }

    /// Store an ordinary document directly. Attributes must encode a JSON object, up to 32 KiB.
    pub async fn insert(
        this: Instance<Self>,
        title: String,
        body: String,
        attributes: String,
        slugs: Vec<String>,
    ) -> Result<u32, String> {
        Self::session(&this)?
            .service
            .call(move |e| {
                anyhow::ensure!(attributes.len() <= 32768, "attributes exceed 32 KiB");
                e.store.insert(
                    CatalogInput {
                        title,
                        body: Some(body),
                        attributes: serde_json::from_str(&attributes)?,
                        slugs,
                        files: vec![],
                    },
                    None,
                )
            })
            .await
    }

    /// Newest first. Use before=0 for the first page, then the last id. Limit 1–200.
    pub async fn list(
        this: Instance<Self>,
        before: u32,
        limit: u32,
    ) -> Result<CatalogList, String> {
        Self::session(&this)?
            .service
            .call(move |e| e.store.list(before, limit))
            .await
    }

    /// Read a zero-based page of 12,000 Unicode characters, plus metadata and attachment paths.
    pub async fn get(this: Instance<Self>, id: u32, page: u32) -> Result<CatalogPage, String> {
        Self::session(&this)?
            .service
            .call(move |e| e.store.get(id, page))
            .await
    }

    /// Replace virtual paths. Removed tags retain a revision and provenance.
    pub async fn retag(
        this: Instance<Self>,
        id: u32,
        slugs: Vec<String>,
        origin: String,
        actor: String,
    ) -> Result<(), String> {
        Self::session(&this)?
            .service
            .call(move |e| e.store.retag(id, slugs, &origin, &actor))
            .await
    }

    /// Tombstone this id and its edges. Objects are collected after their last live reference.
    pub async fn remove(this: Instance<Self>, id: u32) -> Result<bool, String> {
        Self::session(&this)?
            .service
            .call(move |e| e.store.remove(id))
            .await
    }

    /// Insert or update one directed relation. The body of each document is unchanged.
    pub async fn link(
        this: Instance<Self>,
        src: u32,
        dst: u32,
        kind: String,
        note: String,
        origin: String,
        actor: String,
    ) -> Result<(), String> {
        Self::session(&this)?
            .service
            .call(move |e| {
                e.store
                    .set_edge(src, dst, &kind, Some(&note), &origin, &actor)
            })
            .await
    }

    /// Remove one directed edge without removing the reciprocal edge.
    pub async fn unlink(
        this: Instance<Self>,
        src: u32,
        dst: u32,
        kind: String,
        origin: String,
        actor: String,
    ) -> Result<(), String> {
        Self::session(&this)?
            .service
            .call(move |e| e.store.set_edge(src, dst, &kind, None, &origin, &actor))
            .await
    }

    /// Both incoming and outgoing live edges. Offset starts at 0, limit is 1–100. See srcId and dstId.
    pub async fn links(
        this: Instance<Self>,
        id: u32,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<CatalogEdge>, String> {
        Self::session(&this)?
            .service
            .call(move |e| e.store.edges(id, offset, limit))
            .await
    }

    /// Propose other ids from stored SDR similarity. Never writes an edge.
    pub async fn recommend(this: Instance<Self>, id: u32, limit: u32) -> Result<Vec<u32>, String> {
        Self::session(&this)?
            .service
            .call(move |e| Ok(e.search(Query::Similar(id), limit)?.ids))
            .await
    }

    /// Attach a named application SDR. Empty bits remove the prior code for this version and width.
    pub async fn set_sdr(
        this: Instance<Self>,
        id: u32,
        space_id: String,
        version: u32,
        code: Instance<Sdr>,
    ) -> Result<(), String> {
        let code = Sdr::snapshot(&code)?;
        Self::session(&this)?
            .service
            .call(move |e| e.store.assign(id, &space_id, version, &code))
            .await
    }

    /// Overlap retrieval with exact namespace, space, version and width isolation.
    pub async fn recall(
        this: Instance<Self>,
        space_id: String,
        version: u32,
        code: Instance<Sdr>,
        limit: u32,
    ) -> Result<Vec<u32>, String> {
        let code = Sdr::snapshot(&code)?;
        Self::session(&this)?
            .service
            .call(move |e| {
                anyhow::ensure!((1..=200).contains(&limit), "limit must be 1–200");
                let Some(slot) = e.store.slot(&space_id, version, code.width)? else {
                    return Ok(vec![]);
                };
                Ok(e.search(
                    Query::Sparse {
                        slot,
                        bits: code.bits,
                    },
                    limit,
                )?
                .ids)
            })
            .await
    }

    /// Search text, image or hybrid. Only semantic=true may invoke an optional query encoder.
    pub async fn search(
        this: Instance<Self>,
        text: String,
        mode: String,
        semantic: bool,
        limit: u32,
    ) -> Result<CatalogHits, String> {
        if text.len() > 1024
            || text.trim().is_empty()
            || text.chars().count() > 256
            || !matches!(mode.as_str(), "text" | "image" | "hybrid")
            || !(1..=200).contains(&limit)
        {
            return Err(
                "LocalCatalog: use text/image/hybrid, 1–256 characters and a limit of 1–200".into(),
            );
        }
        let session = Self::session(&this)?;
        let projection = if semantic && mode != "text" {
            let copy = text.clone();
            let more = session
                .service
                .call(move |_| Ok(features::visual_query(&copy).1))
                .await?;
            if more {
                Some(
                    async {
                        let task = session.tools.start().await?;
                        let (task, vector) = task
                            .run::<Vec<f32>>(serde_json::json!({"action":"project","text":text}))
                            .await?;
                        session
                            .service
                            .call(move |_| {
                                task.active()?;
                                features::project(&vector)
                            })
                            .await
                    }
                    .await,
                )
            } else {
                None
            }
        } else {
            None
        };
        session
            .service
            .call(move |e| {
                e.search(
                    Query::Text {
                        text,
                        mode,
                        projection,
                    },
                    limit,
                )
            })
            .await
    }

    /// Observe cache state without warming the index or extending its idle lifetime.
    pub async fn index_info(this: Instance<Self>) -> Result<CatalogIndexInfo, String> {
        Self::session(&this)?
            .service
            .call(move |e| Ok(e.info()))
            .await
    }

    /// Dispose FTS and the private derived files. The next search replays SQLite.
    pub async fn reset_index(this: Instance<Self>) -> Result<(), String> {
        Self::session(&this)?.service.call(move |e| e.reset()).await
    }

    /// Invoke the configured local processor once and commit its objects before transformation.
    pub async fn import_from_tool(this: Instance<Self>, parameters: String) -> Result<u32, String> {
        let session = Self::session(&this)?;
        let task = session.tools.start().await?;
        let request = session
            .service
            .call(move |_| {
                anyhow::ensure!(parameters.len() <= 64 << 10, "parameters exceed 64 KiB");
                let parameters: serde_json::Value = serde_json::from_str(&parameters)?;
                Ok(serde_json::json!({"action":"import","parameters":parameters}))
            })
            .await?;
        let (task, input) = task.run::<CatalogInput>(request).await?;
        session
            .service
            .call(move |e| {
                task.active()?;
                e.store
                    .insert_checked(input, Some(task.path()), || task.active())
            })
            .await
    }

    /// Copy only the selected, verified roles to the processor. A partial patch
    /// retains the previous body or features when an independent input is missing.
    pub async fn transform_with_tool(
        this: Instance<Self>,
        id: u32,
        roles: Vec<String>,
        semantic: bool,
    ) -> Result<Option<String>, String> {
        let session = Self::session(&this)?;
        tool::transform(&session.tools, &session.service, id, roles, semantic).await
    }

    /// Request cancellation of the current processor. No I/O on the engine thread.
    pub fn cancel_tool(&self) {
        self.session.share().tools.cancel();
    }
}
