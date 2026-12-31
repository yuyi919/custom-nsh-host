use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use url::Url;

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

impl Capture {
    pub(crate) fn validate(mut self) -> Result<Self> {
        self.url = validate_url(&self.url)?.to_string();
        ensure!(self.slugs.len() <= 32, "最多 32 个分类");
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
