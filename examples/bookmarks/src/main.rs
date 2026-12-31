//! One request in a private working directory allocated by LocalCatalog.
//! No socket service, database handles, application state or browser session survives it.
mod browser;
mod cdp;
mod child;
mod clean;
#[cfg(feature = "clip")]
mod clip;
#[cfg(test)]
mod fixture;
mod legacy;
mod model;
#[cfg(test)]
mod test_site;

#[cfg(feature = "clip")]
use anyhow::Context;
use anyhow::{Result, ensure};
use model::Capture;
#[cfg(test)]
use model::Options;
use serde_json::{Value, json};
use std::{
    fs,
    io::Read,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

fn import(parameters: Value, stage: &Path, cancel: &AtomicBool) -> Result<Value> {
    if let Some(id) = parameters.get("legacyId").and_then(Value::as_u64) {
        return legacy::import(u32::try_from(id)?, stage);
    }
    let request = serde_json::from_value::<Capture>(parameters)?.validate()?;
    let snap = browser::capture(&request, cancel)?;
    let mut files = vec![];
    let mut save = |role: &str, format: &str, bytes: &[u8]| -> Result<()> {
        fs::write(stage.join(format!("asset-{role}.{format}")), bytes)?;
        files.push(json!({"role":role,"format":format}));
        Ok(())
    };
    save("source", "html", &snap.source)?;
    save("dom", "html", snap.dom.as_bytes())?;
    if let Some(mhtml) = snap.mhtml {
        save("mhtml", "mhtml", mhtml.as_bytes())?;
    }
    if let Some(photo) = snap.photo {
        ensure!(photo.width > 0 && photo.height > 0, "无效的截图尺寸");
        save("photo", "webp", &photo.bytes)?;
    }
    Ok(json!({"title":snap.title,"attributes":{
        "url":snap.final_url,"originalUrl":request.url,"options":request.options
    },"slugs":request.slugs,"files":files}))
}

fn transform(request: &Value, stage: &Path) -> Result<Value> {
    let requested = |name: &str| {
        request["roles"]
            .as_array()
            .is_some_and(|roles| roles.iter().any(|v| v == name))
    };
    let mut warnings = vec![];
    let mut patch = json!({});
    if requested("dom") {
        if request["files"]["dom"] != "asset-dom.html" {
            warnings.push("DOM 缺失或校验失败，未修改原正文。".to_string());
        } else {
            let dom = fs::read_to_string(stage.join("asset-dom.html"))?;
            match clean::markdown(&dom) {
                Ok(text) => patch["body"] = text.into(),
                Err(e) => warnings.push(e.to_string()),
            }
        }
    }
    if requested("photo") && request["files"]["photo"] != "asset-photo.webp" {
        warnings.push("截图缺失或校验失败，未更新图像特征。".into());
    }
    if request["semantic"] == true && request["files"]["photo"] == "asset-photo.webp" {
        #[cfg(feature = "clip")]
        {
            let encode = || -> Result<Vec<f32>> {
                let image = image::open(stage.join("asset-photo.webp"))?;
                clip::image(&image)?.context("请设置 BOOKMARK_CLIP_DIR")
            };
            match encode() {
                Ok(vector) => patch["embedding"] = json!(vector),
                Err(e) => warnings.push(format!("CLIP 图像编码不可用，已保留视觉词。{e}")),
            }
        }
        #[cfg(not(feature = "clip"))]
        warnings.push("本机工具未启用 CLIP，已保留视觉词。".into());
    }
    if !warnings.is_empty() {
        patch["warning"] = warnings
            .join(" · ")
            .chars()
            .take(800)
            .collect::<String>()
            .into();
    }
    Ok(patch)
}

fn process(mut request: Value, stage: &Path, cancel: &AtomicBool) -> Result<Value> {
    match request["action"].as_str() {
        Some("import") => import(request["parameters"].take(), stage, cancel),
        Some("transform") => transform(&request, stage),
        #[cfg(feature = "clip")]
        Some("project") => {
            let text = request["text"].as_str().context("缺少查询文本")?;
            ensure!(text.len() <= 1024, "查询过长");
            let mut encoder = clip::TextEncoder::open()?.context("请设置 BOOKMARK_CLIP_DIR")?;
            Ok(json!(encoder.encode(text)?))
        }
        #[cfg(not(feature = "clip"))]
        Some("project") => anyhow::bail!("请使用启用了 clip 的本机工具"),
        _ => anyhow::bail!("不支持的处理操作"),
    }
}

fn main() -> Result<()> {
    let stage = std::env::current_dir()?;
    let path = stage.join("request.json");
    ensure!(
        path.is_file() && fs::metadata(&path)?.len() <= 128 << 10,
        "请从仓库根使用 node examples/bookmarks 启动 Folio"
    );
    let cancel = Arc::new(AtomicBool::new(false));
    let shutdown = Arc::clone(&cancel);
    // The host closes its pipe on cancellation or termination.
    std::thread::spawn(move || {
        let _ = std::io::stdin().read(&mut [0]);
        shutdown.store(true, Ordering::Release);
    });
    let request = serde_json::from_slice(&fs::read(path)?)?;
    let response = match process(request, &stage, &cancel) {
        Ok(value) => json!({"result":value}),
        Err(error) => json!({"error":format!("{error:#}")}),
    };
    serde_json::to_writer(
        fs::File::create_new(stage.join("response.json"))?,
        &response,
    )?;
    Ok(())
}
