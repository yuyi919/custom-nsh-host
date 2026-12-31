mod fulltext;
mod service;
mod terms;

use crate::{
    catalog::{CatalogStore, Revision},
    model::Id,
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
pub(crate) use service::{Service, spawn};
use std::path::Path;

#[derive(Clone, Copy, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Mode {
    #[default]
    Text,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Query {
    pub text: String,
    #[serde(default)]
    pub mode: Mode,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Update {
    rev: Revision,
    full_text_changes: usize,
}

#[derive(Serialize)]
struct Results {
    ids: Vec<Id>,
    update: Update,
}

/// Owned by the search worker. A disk or ANN backend must implement the same
/// catch-up and querying contract; neither UI nor storage depends on Tantivy.
trait SearchIndex {
    fn catch_up(&mut self, store: &dyn CatalogStore) -> Result<Update>;
    fn search(&mut self, query: &Query, limit: usize) -> Result<Vec<Id>>;
}

struct LocalIndex {
    text: fulltext::FullText,
}

impl LocalIndex {
    fn open(_root: &Path, _store: &dyn CatalogStore) -> Result<Self> {
        Ok(Self {
            text: fulltext::FullText::empty()?,
        })
    }
}

impl SearchIndex for LocalIndex {
    fn catch_up(&mut self, store: &dyn CatalogStore) -> Result<Update> {
        let rev = store.watermark()?.rev;
        let mut update = Update {
            rev,
            ..Default::default()
        };
        while self.text.rev < rev {
            let changes = store.changes(self.text.rev, rev, 64)?;
            ensure!(!changes.is_empty(), "目录变更序列中断");
            update.full_text_changes += self.text.apply(&changes)?;
        }
        Ok(update)
    }

    fn search(&mut self, q: &Query, limit: usize) -> Result<Vec<Id>> {
        match q.mode {
            Mode::Text => self.text.rank(&q.text, limit),
        }
    }
}
