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
pub(crate) struct Objects {
    pages: PathBuf,
    images: PathBuf,
}

fn valid(name: &str) -> bool {
    name.split_once('.').is_some_and(|(digest, ext)| {
        digest.len() == 64
            && digest.bytes().all(|c| c.is_ascii_hexdigit())
            && matches!(ext, "html" | "mhtml" | "webp" | "png")
    })
}

impl Objects {
    pub fn open(root: &Path) -> Result<Self> {
        let this = Self {
            pages: root.join("pages"),
            images: root.join("images"),
        };
        for dir in [&this.pages, &this.images] {
            fs::create_dir_all(dir)?;
            ensure!(
                !dir.symlink_metadata()?.is_symlink(),
                "归档目录不接受符号链接"
            );
        }
        Ok(this)
    }

    pub fn has_files(&self) -> Result<bool> {
        for dir in [&self.pages, &self.images] {
            if fs::read_dir(dir)?.next().transpose()?.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }
    pub fn path(&self, name: &str) -> Result<PathBuf> {
        ensure!(valid(name), "无效的快照对象名");
        let dir = if name.ends_with(".webp") || name.ends_with(".png") {
            &self.images
        } else {
            &self.pages
        };
        Ok(dir.join(name))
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
        for dir in [&self.pages, &self.images] {
            for entry in fs::read_dir(dir)? {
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
        }
        Ok(removed)
    }
}

pub(crate) fn private_tempdir(prefix: &str) -> Result<tempfile::TempDir> {
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    Ok(builder.prefix(prefix).tempdir()?)
}

pub(crate) fn private_root(root: &Path) -> Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.recursive(true).create(root)?;
    ensure!(
        !root.symlink_metadata()?.is_symlink(),
        "书签库根目录不接受符号链接"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(root, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}
