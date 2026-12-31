use super::objects::valid_extension;
use anyhow::{Result, ensure};
use nsh_core::prelude::*;
use serde::Deserialize;

pub(super) type Id = u32;
pub(super) type Revision = i64;
pub(super) type Stamp = [u8; 16];
pub(super) const LEXICAL: u32 = 1;
pub(super) const PIXELS: u32 = 2;
pub(super) const SEMANTIC: u32 = 3;

#[derive(Debug, JsObject)]
pub struct CatalogObject {
    pub role: String,
    pub hash: String,
    pub path: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, JsObject)]
pub struct CatalogEntry {
    pub id: u32,
    pub title: String,
    pub attributes: String,
    pub slugs: Vec<String>,
    pub files: Vec<CatalogObject>,
    pub created_at: f64,
    pub rev: f64,
    pub ready: bool,
    pub issue: Option<String>,
}

#[derive(Debug, JsObject)]
pub struct CatalogPage {
    pub entry: CatalogEntry,
    pub body: Option<String>,
    pub pages: u32,
}

#[derive(Debug, JsObject)]
pub struct CatalogList {
    pub items: Vec<CatalogEntry>,
    pub rev: f64,
}

#[derive(Debug, JsObject)]
pub struct CatalogEdge {
    pub src_id: u32,
    pub dst_id: u32,
    pub kind: String,
    pub note: String,
    pub origin: String,
    pub actor: String,
    pub rev: f64,
}

#[derive(Debug, JsObject)]
pub struct CatalogHits {
    pub ids: Vec<u32>,
    pub notice: Option<String>,
    pub rev: f64,
    pub full_text_changes: u32,
    pub posting_changes: u32,
}

#[derive(Debug, JsObject)]
pub struct CatalogIndexInfo {
    pub warm: bool,
    pub ttl_seconds: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Attachment {
    pub role: String,
    pub format: String,
}

impl Attachment {
    pub fn filename(&self) -> Result<String> {
        ensure!(
            valid_name(&self.role)
                && !self.role.bytes().any(|b| b.is_ascii_uppercase())
                && valid_extension(&self.format),
            "invalid attachment role or format"
        );
        // Keep protocol files and Windows device names out of the payload namespace.
        Ok(format!("asset-{}.{}", self.role, self.format))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CatalogInput {
    pub title: String,
    pub attributes: serde_json::Value,
    #[serde(default)]
    pub slugs: Vec<String>,
    #[serde(default)]
    pub files: Vec<Attachment>,
    pub body: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Patch {
    pub body: Option<String>,
    pub warning: Option<String>,
    pub embedding: Option<Vec<f32>>,
}

#[derive(Debug)]
pub(super) struct Watermark {
    pub library: String,
    pub rev: Revision,
}

pub(super) struct Change {
    pub rev: Revision,
    pub id: Id,
    pub document: Option<Document>,
}

pub(super) struct Document {
    pub title: String,
    pub body: String,
    pub slugs: Vec<String>,
    pub codes: Vec<(u32, Vec<u8>)>,
}

/// The projection sees a fixed, committed revision, including tombstones.
pub(super) trait CatalogSnapshot {
    fn stamp(&self, rev: Revision) -> Result<Option<Stamp>>;
    fn watermark(&self) -> Result<Watermark>;
    fn changes(&self, after: Revision, through: Revision, limit: u32) -> Result<Vec<Change>>;
}

pub(super) trait CatalogStore {
    fn snapshot(&self) -> Result<Box<dyn CatalogSnapshot + '_>>;
}

pub(super) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

pub(super) fn valid_text(value: &str, max: usize) -> bool {
    value.len() <= max && !value.contains('\0')
}

pub(super) fn provenance(origin: &str, actor: &str) -> Result<()> {
    ensure!(
        [origin, actor]
            .iter()
            .all(|s| !s.trim().is_empty() && valid_text(s, 128)),
        "invalid origin or actor"
    );
    Ok(())
}

pub(super) fn normalize_slugs(slugs: Vec<String>) -> Result<Vec<String>> {
    ensure!(slugs.len() <= 32, "最多 32 个分类");
    let mut paths = Vec::new();
    for path in slugs {
        let parts: Vec<_> = path.split('/').map(str::trim).collect();
        ensure!(
            parts.len() <= 12 && path.len() <= 512,
            "分类最多 12 层，路径不超过 512 字节"
        );
        for segment in &parts {
            ensure!(
                !segment.is_empty()
                    && !matches!(*segment, "." | "..")
                    && segment.chars().count() <= 64
                    && !segment.contains(['\\', ',', '，'])
                    && !segment.chars().any(char::is_control),
                "分类路径包含空段、过长或无效的名称"
            );
        }
        paths.push(parts.join("/"));
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}
