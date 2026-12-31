//! Read-only import of a record exported by the launcher from Folio v1/v2.
//! Only the launcher selects the old directory. Do not follow data-supplied paths.
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn root(env: &str) -> Result<PathBuf> {
    let path = PathBuf::from(std::env::var_os(env).context("未指定旧库")?);
    ensure!(
        path.is_absolute() && path.is_dir(),
        "旧库路径必须为绝对路径"
    );
    Ok(path)
}

pub(super) fn import(id: u32, stage: &Path) -> Result<Value> {
    let records = root("FOLIO_LEGACY_RECORDS")?;
    let from = root("FOLIO_LEGACY_ROOT")?;
    let data = fs::read(records.join(format!("{id}.json")))?;
    let mut row: Value = serde_json::from_slice(&data)?;
    let mut files = vec![];
    for (role, ext, folder) in [
        ("source", "html", "pages"),
        ("dom", "html", "pages"),
        ("mhtml", "mhtml", "pages"),
        ("photo", "webp", "images"),
    ] {
        let Some(name) = row[role].as_str() else {
            ensure!(role == "mhtml" || role == "photo", "旧库原件缺失");
            continue;
        };
        let (hash, suffix) = name.split_once('.').context("旧库对象名无效")?;
        ensure!(
            hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) && suffix == ext,
            "旧库对象名无效"
        );
        let folder = from.join(folder);
        ensure!(folder.symlink_metadata()?.is_dir(), "旧库包含链接目录");
        let file = folder.join(name);
        let meta = file.symlink_metadata()?;
        ensure!(meta.is_file() && meta.len() <= 96 << 20, "旧库文件无效");
        let bytes = fs::read(file)?;
        ensure!(
            blake3::hash(&bytes).to_hex().as_str() == hash,
            "旧库原件校验失败"
        );
        fs::write(stage.join(format!("asset-{role}.{ext}")), bytes)?;
        files.push(json!({"role":role,"format":ext}));
    }
    let mut result = row["record"].take();
    result["files"] = files.into();
    Ok(result)
}
