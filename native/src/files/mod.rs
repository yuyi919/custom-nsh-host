//! On-demand workspace tools. Snapshot only the host's grants on the UI thread.
mod disk;
mod export;
mod git;
mod listing;
mod preview;

use cap_std::fs::Dir;
use nsh_core::{
    access::{Access, TrustedPaths},
    prelude::*,
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

#[derive(Clone)]
struct Scope {
    access: Arc<Access>,
    paths: TrustedPaths,
    data: PathBuf,
}

impl From<System> for Scope {
    fn from(sys: System) -> Self {
        Self {
            access: sys.access.clone(),
            paths: sys.paths.clone(),
            data: sys.data_dir.clone().unwrap_or_default(),
        }
    }
}

fn display(path: &Path) -> Result<String, String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| "FileTools: path is not UTF-8".into())
}

impl Scope {
    fn authorize(&self, path: &Path, write: bool) -> Result<PathBuf, String> {
        if !path.is_absolute() && !path.to_str().is_some_and(|s| s.starts_with("${")) {
            return Err("FileTools: expected an absolute path or an NSH path anchor".into());
        }
        self.access
            .authorize_file_with_paths(path, &self.data, &self.paths, write)
            .map_err(|_| {
                format!(
                    "FileTools: invalid path or missing capabilities.fs.{}",
                    if write { "write" } else { "read" }
                )
            })
    }
    fn read(&self, path: &Path) -> Result<PathBuf, String> {
        let checked = self.authorize(path, false)?;
        let real =
            nsh_core::access::canonicalize(&checked).map_err(|_| "FileTools: path unavailable")?;
        self.authorize(&real, false)
    }
    fn regular(&self, path: &Path) -> Result<(PathBuf, std::fs::File, u64), String> {
        let root = self.read(path)?;
        if !root.is_file() {
            return Err("FileTools: regular file required".into());
        }
        let name = root.file_name().ok_or("FileTools: invalid file name")?;
        let parent = root.parent().ok_or("FileTools: missing parent")?;
        // A file grant need not grant directory enumeration (e.g. Apple's
        // file picker). Match NSH's search-only directory handle on Apple.
        #[cfg(target_vendor = "apple")]
        let dir = {
            use nix::{
                fcntl::{OFlag, open},
                sys::stat::Mode,
            };
            let flags = OFlag::from_bits_retain(nix::libc::O_SEARCH)
                | OFlag::O_DIRECTORY
                | OFlag::O_NOFOLLOW
                | OFlag::O_CLOEXEC;
            let fd = open(parent, flags, Mode::empty())
                .map_err(|_| "FileTools: cannot search parent")?;
            Dir::from_std_file(fd.into())
        };
        #[cfg(not(target_vendor = "apple"))]
        let dir = Dir::open_ambient_dir(parent, cap_std::ambient_authority())
            .map_err(|_| "FileTools: cannot open parent")?;
        let file = dir
            .open(name)
            .map_err(|_| "FileTools: cannot open file")?
            .into_std();
        let meta = file
            .metadata()
            .map_err(|_| "FileTools: cannot read metadata")?;
        if !meta.is_file() {
            return Err("FileTools: regular file required".into());
        }
        Ok((root, file, meta.len()))
    }
    fn directory(&self, path: &Path) -> Result<(PathBuf, Dir), String> {
        let root = self.read(path)?;
        let dir = Dir::open_ambient_dir(&root, cap_std::ambient_authority())
            .map_err(|_| "FileTools: cannot read directory")?;
        Ok((root, dir))
    }
}

// Bound the number of pending tasks even if a page is repeatedly opened and closed.
static RUNNING: AtomicUsize = AtomicUsize::new(0);
struct Permit;
impl Drop for Permit {
    fn drop(&mut self) {
        RUNNING.fetch_sub(1, Ordering::AcqRel);
    }
}

async fn run<T: Send + 'static>(
    task: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    RUNNING
        .try_update(Ordering::AcqRel, Ordering::Acquire, |n| {
            (n < 6).then_some(n + 1)
        })
        .map_err(|_| "FileTools: busy, retry when a task finishes")?;
    let permit = Permit;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        task()
    })
    .await
    .map_err(|_| "FileTools: worker stopped")?
}

/// Desktop file tools. All disk and Git work runs on request off the UI thread.
#[module]
pub struct FileTools;

#[module]
impl FileTools {
    /// Create one new folder under the app data directory's exports folder.
    pub async fn create_folder(sys: System, name: String) -> Result<String, String> {
        let scope = Scope::from(sys);
        run(move || export::folder(&scope, &name)).await
    }
    /// Copy a regular file into exports. Never overwrite an existing name.
    pub async fn copy_file(sys: System, path: String, name: String) -> Result<String, String> {
        let scope = Scope::from(sys);
        run(move || export::copy(&scope, Path::new(&path), &name)).await
    }
    /// Create a flat ZIP under exports from 1 to 64 regular files (32 MiB total).
    pub async fn archive(sys: System, paths: Vec<String>, name: String) -> Result<String, String> {
        let scope = Scope::from(sys);
        run(move || export::archive(&scope, &paths, &name)).await
    }
    /// Check ZIP member sizes and CRCs without extracting. Returns checked file count.
    pub async fn verify_archive(sys: System, path: String) -> Result<u32, String> {
        let scope = Scope::from(sys);
        run(move || export::verify(&scope, Path::new(&path))).await
    }
    /// Lowercase hexadecimal SHA-256 digest for a file of at most 1 GiB.
    pub async fn sha256(sys: System, path: String) -> Result<String, String> {
        let scope = Scope::from(sys);
        run(move || export::digest(&scope, Path::new(&path))).await
    }
    /// Compare a file to a 64-character hexadecimal SHA-256 digest.
    pub async fn verify_sha256(
        sys: System,
        path: String,
        expected: String,
    ) -> Result<bool, String> {
        let scope = Scope::from(sys);
        run(move || export::matches(&scope, Path::new(&path), &expected)).await
    }
    /// A bounded text, table, JSON, ZIP index or first-frame raster preview.
    pub async fn preview(sys: System, path: String) -> Result<preview::FilePreview, String> {
        let scope = Scope::from(sys);
        run(move || preview::preview(&scope, Path::new(&path))).await
    }
    /// Logical bytes grouped by extension. No symlink traversal. Limit of 1 to 50,000 entries.
    pub async fn analyze(
        sys: System,
        path: String,
        limit: u32,
    ) -> Result<disk::DiskReport, String> {
        let scope = Scope::from(sys);
        run(move || disk::analyze(&scope, Path::new(&path), limit)).await
    }
    /// Read-only Git status, using the system Git under an explicit process grant.
    pub async fn git_status(sys: System, path: String) -> Result<git::GitReport, String> {
        let scope = Scope::from(sys);
        run(move || git::status(&scope, Path::new(&path))).await
    }
    /// System folders that are both available and readable in this app.
    pub async fn places(sys: System) -> Result<Vec<listing::FilePlace>, String> {
        let scope = Scope::from(sys);
        run(move || Ok(listing::places(&scope))).await
    }
    /// A folder-first, naturally sorted page of up to 60 entries.
    pub async fn list(sys: System, path: String, offset: u32) -> Result<listing::FilePage, String> {
        let scope = Scope::from(sys);
        run(move || listing::list(&scope, Path::new(&path), offset)).await
    }
}

#[cfg(test)]
fn grant(root: &Path) -> Scope {
    let mut sys = System::default();
    sys.data_dir = Some(root.to_path_buf());
    sys.paths.home_dir = Some(root.to_path_buf());
    let caps = &mut Arc::make_mut(&mut sys.access).declared;
    caps.fs.read = vec![display(root).unwrap()];
    caps.fs.write = vec!["${dataDir}/exports".into()];
    caps.process.execute = vec!["git".into()];
    caps.home_dir = true;
    sys.into()
}

#[test]
fn registry_declarations() {
    let registry = crate::describe_host(&[crate::registry()]);
    for name in [
        "FileToolsModule",
        "gitStatus(",
        "list(",
        "places(",
        "analyze(",
        "preview(",
        "createFolder(",
        "copyFile(",
        "archive(",
        "verifyArchive(",
        "sha256(",
        "verifySha256(",
        "GitReport",
        "FilePage",
        "FilePreview",
        "DiskReport",
        "otherBytes: number",
        "thumbnail: string",
    ] {
        assert!(
            registry.contains(name),
            "FileTools declaration missing {name}"
        );
    }
}

#[cfg(unix)]
#[test]
fn named_file_does_not_require_listing_parent() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("read.txt");
    std::fs::write(&file, "ok").unwrap();
    let mut scope = grant(dir.path());
    Arc::make_mut(&mut scope.access).declared.fs.read = vec![display(&file).unwrap()];
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o111)).unwrap();
    let result = preview::preview(&scope, &file);
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(result.unwrap().text, "ok");
    assert!(listing::list(&scope, dir.path(), 0).is_err());
}
