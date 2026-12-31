use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use url::Url;

pub type Id = u32;

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Options {
    pub hide_images: bool,
    pub wait_ms: u32,
    pub html_only: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Capture {
    pub url: String,
    #[serde(default)]
    pub slugs: Vec<String>,
    #[serde(default)]
    pub options: Options,
}

pub(crate) fn validate_url(input: &str) -> Result<Url> {
    ensure!(input.len() <= 8192, "网址过长");
    let url =
        Url::parse(input.trim()).map_err(|_| anyhow::anyhow!("请输入完整的 HTTP 或 HTTPS 网址"))?;
    ensure!(
        matches!(url.scheme(), "http" | "https")
            && url.has_host()
            && url.username().is_empty()
            && url.password().is_none(),
        "仅支持不带账号和密码的 HTTP(S) 网址"
    );
    Ok(url)
}

pub(crate) fn normalize_slugs(slugs: Vec<String>) -> Result<Vec<String>> {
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

impl Capture {
    pub(crate) fn validate(mut self) -> Result<Self> {
        self.url = validate_url(&self.url)?.to_string();
        self.slugs = normalize_slugs(self.slugs)?;
        if self.options.html_only {
            self.options.wait_ms = 0;
        }
        ensure!(
            self.options.wait_ms <= 60_000,
            "截图等待范围为 0–60000 毫秒"
        );
        Ok(self)
    }
}

/// Private capture bytes are never serializable or sent through the UI channel.
pub(crate) struct Snapshot {
    pub title: String,
    pub final_url: String,
    pub source: Vec<u8>,
    pub dom: String,
    pub mhtml: Option<String>,
    pub photo: Option<Photo>,
}

pub(crate) struct Photo {
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageRef {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bookmark {
    pub id: Id,
    pub title: String,
    pub url: String,
    pub slugs: Vec<String>,
    pub created_at: i64,
    pub photo: Option<ImageRef>,
    pub ready: bool,
    pub issue: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Detail {
    #[serde(flatten)]
    pub bookmark: Bookmark,
    pub original_url: String,
    pub source_path: PathBuf,
    pub dom_path: PathBuf,
    pub mhtml_path: Option<PathBuf>,
    pub options: Options,
    pub markdown: Option<String>,
    pub pages: u32,
}
