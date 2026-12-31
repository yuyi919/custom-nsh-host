use anyhow::{Context, Result, ensure};
use std::{
    collections::HashSet,
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::Builder;

/// SQLite only contains the relative, content-addressed name, never an input path.
#[derive(Clone)]
pub(super) struct Objects {
    root: PathBuf,
}

fn valid(name: &str) -> bool {
    name.split_once('.').is_some_and(|(digest, ext)| {
        digest.len() == 64 && digest.bytes().all(|c| c.is_ascii_hexdigit()) && valid_extension(ext)
    })
}

pub(super) fn valid_extension(ext: &str) -> bool {
    matches!(
        ext,
        "html" | "mhtml" | "webp" | "png" | "txt" | "md" | "json" | "bin"
    )
}

pub(super) fn check_file(path: &Path) -> Result<()> {
    super::super::check_db_file(path).map_err(anyhow::Error::msg)
}

pub(super) fn directory(root: &Path, name: &str) -> Result<PathBuf> {
    let path = root.join(name);
    if let Err(e) = fs::create_dir(&path)
        && e.kind() != std::io::ErrorKind::AlreadyExists
    {
        return Err(e.into());
    }
    let meta = path.symlink_metadata()?;
    ensure!(
        meta.is_dir() && !super::super::is_link(&meta),
        "expected a plain catalog directory"
    );
    Ok(path)
}

impl Objects {
    pub fn open(root: &Path) -> Result<Self> {
        Ok(Self {
            root: directory(root, "objects")?,
        })
    }

    pub fn has_files(&self) -> Result<bool> {
        Ok(fs::read_dir(&self.root)?.next().transpose()?.is_some())
    }

    pub fn path(&self, name: &str) -> Result<PathBuf> {
        ensure!(valid(name), "invalid object key");
        let path = self.root.join(name);
        check_file(&path)?;
        Ok(path)
    }

    pub fn read(&self, name: &str) -> Result<Vec<u8>> {
        let file = self.path(name)?;
        let metadata = file.symlink_metadata().context("归档文件缺失")?;
        ensure!(
            metadata.is_file() && metadata.len() <= 96 << 20,
            "归档文件无效"
        );
        let bytes = fs::read(file)?;
        ensure!(
            name.starts_with(blake3::hash(&bytes).to_hex().as_str()),
            "快照内容校验失败"
        );
        Ok(bytes)
    }

    pub fn put(&self, data: &[u8], extension: &str) -> Result<String> {
        ensure!(data.len() <= 96 << 20, "object exceeds 96 MiB");
        let name = format!("{}.{extension}", blake3::hash(data).to_hex());
        let dst = self.path(&name)?;
        if dst.try_exists()? {
            self.read(&name)?;
            return Ok(name);
        }
        let dir = dst.parent().context("没有对象目录")?;
        let mut file = Builder::new().prefix(".staging-").tempfile_in(dir)?;
        file.write_all(data)?;
        file.as_file().sync_all()?;
        file.persist_noclobber(&dst)?;
        #[cfg(unix)]
        fs::File::open(dir)?.sync_all()?;
        Ok(name)
    }

    pub fn sweep(&self, live: &HashSet<String>) -> Result<usize> {
        let mut removed = 0;
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let orphan = valid(&name) && !live.contains(&name);
            if entry.file_type()?.is_file() && (orphan || name.starts_with(".staging-")) {
                fs::remove_file(entry.path())?;
                removed += 1;
            }
        }
        Ok(removed)
    }
}
