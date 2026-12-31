//! Storage boundary. Search only sees committed document states and deletion tombstones.
use crate::model::{Bookmark, Capture, Detail, Id, Snapshot};
use anyhow::Result;

pub(crate) type Revision = i64;
pub(crate) type Stamp = [u8; 16];

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Watermark {
    pub library: String,
    pub rev: Revision,
}

pub(crate) struct Change {
    pub rev: Revision,
    pub id: Id,
    pub document: Option<Document>,
}

pub(crate) struct Document {
    pub title: String,
    pub body: String,
    pub slugs: Vec<String>,
    pub text_sdr: Vec<u8>,
    pub image_sdr: Vec<u8>,
    pub clip_sdr: Vec<u8>,
}

#[derive(Debug)]
pub(crate) struct Visual {
    pub thumbnail: Vec<u8>,
    pub image: Vec<u8>,
    pub semantic: Option<Vec<u8>>,
    pub warning: Option<String>,
}

pub(crate) trait CatalogStore: Send {
    fn list(&self) -> Result<(Vec<Bookmark>, Watermark)>;
    fn detail(&self, id: Id, page: u32) -> Result<Detail>;
    fn snapshot(&self) -> Result<Box<dyn CatalogSnapshot + '_>>;
}

/// Freeze the waterline and coalesced updates while a reader works through
/// multiple batches. Catalog writers may continue committing the next revision.
pub(crate) trait CatalogSnapshot {
    fn stamp(&self, rev: Revision) -> Result<Option<Stamp>>;
    fn watermark(&self) -> Result<Watermark>;
    /// Ordered by the latest transaction affecting each id.
    fn changes(&self, after: Revision, through: Revision, limit: u32) -> Result<Vec<Change>>;
}

/// Only the writer thread owns this interface. No method accepts an arbitrary path.
pub(crate) trait CatalogWriter: Send {
    fn save(&mut self, request: &Capture, snapshot: Snapshot) -> Result<Id>;
    fn clean(&self, id: Id) -> Result<()>;
    fn picture(&self, id: Id) -> Result<Option<Vec<u8>>>;
    fn save_visual(&self, id: Id, visual: &Visual) -> Result<()>;
    fn retag(&self, id: Id, slugs: Vec<String>) -> Result<()>;
    fn remove(&self, id: Id) -> Result<()>;
}
