//! Application-owned stores. No ambient file selectors or SQL extensions.
mod catalog;
mod environment;
mod kv;
mod lifetime;
mod sdr;
mod sqlite;
mod vectors;

use crate::background::Limit;
use cap_std::fs::Dir;
use nsh_core::{
    access::{Access, TrustedPaths, canonicalize},
    prelude::*,
};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::Arc,
};

static JOBS: Limit = Limit::new("Local storage", 4);
const ROOT: &str = "baldron-search";

pub(super) fn register(r: &mut Registry) {
    r.class::<sdr::Sdr>()
        .class::<sqlite::SqliteStore>()
        .class::<kv::HeedStore>()
        .class::<vectors::VectorIndex>()
        .class::<catalog::LocalCatalog>();
}

#[derive(Clone)]
struct StorePath {
    data: PathBuf,
    access: Arc<Access>,
    paths: TrustedPaths,
    name: String,
}

impl StorePath {
    // Only snapshot the grants here. Resolve paths on a worker.
    fn new(sys: System, name: String) -> Result<Self, String> {
        if name.len() > 32
            || !name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
            || !name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err("Storage: use a lowercase name starting with a letter, up to 32 letters, digits or hyphens".into());
        }
        let data = sys
            .data_dir
            .clone()
            .filter(|p| p.is_absolute())
            .ok_or("Storage: no application data directory")?;
        Ok(Self {
            data,
            access: sys.access.clone(),
            paths: sys.paths.clone(),
            // Keep even DOS device names ordinary on Windows.
            name: format!("db-{name}"),
        })
    }

    fn check(&self, path: &Path) -> Result<(), String> {
        for write in [false, true] {
            self.access
                .authorize_file_with_paths(path, &self.data, &self.paths, write)
                .map_err(|_| "Storage: grant fs.read and fs.write for the app's baldron-search directory")?;
        }
        Ok(())
    }

    fn directory(&self) -> Result<PathBuf, String> {
        let base = self.data.join(ROOT);
        self.check(&base)?;
        self.check(&base.join(&self.name))?;
        fs::create_dir_all(&self.data).map_err(|_| "Storage: cannot create app data directory")?;
        let mut path = canonicalize(&self.data).map_err(|_| "Storage: missing data directory")?;
        let mut parent = Dir::open_ambient_dir(&path, cap_std::ambient_authority())
            .map_err(|_| "Storage: cannot access data directory")?;
        for component in [ROOT, self.name.as_str()] {
            if let Err(err) = parent.create_dir(component)
                && err.kind() != ErrorKind::AlreadyExists
            {
                return Err("Storage: cannot create directory".into());
            }
            path.push(component);
            let meta = fs::symlink_metadata(&path).map_err(|_| "Storage: missing directory")?;
            if !meta.is_dir() || is_link(&meta) || canonicalize(&path).ok().as_ref() != Some(&path)
            {
                return Err("Storage: linked database directories are not supported".into());
            }
            self.check(&path)?;
            parent = parent
                .open_dir(component)
                .map_err(|_| "Storage: cannot access database directory")?;
        }
        Ok(path)
    }
}

fn is_link(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT includes junctions as well as symlinks.
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        meta.is_symlink()
    }
}

// Inspect existing files, including lock files and journals, before opening a store.
fn check_db_file(path: &Path) -> Result<(), String> {
    let meta = match fs::symlink_metadata(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Ok(m) if m.is_file() && !is_link(&m) => m,
        _ => return Err("Storage: expected an unlinked regular database file".into()),
    };
    #[cfg(unix)]
    let links = std::os::unix::fs::MetadataExt::nlink(&meta);
    #[cfg(windows)]
    let links = {
        let _ = &meta;
        // SQLite may remove its journal between the metadata check and this open.
        let file = match fs::File::open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(_) => return Err("Storage: cannot inspect database file".into()),
        };
        winapi_util::file::information(&file)
            .map_err(|_| "Storage: cannot inspect file links")?
            .number_of_links()
    };
    #[cfg(any(unix, windows))]
    if links != 1 {
        return Err("Storage: hard-linked database files are not supported".into());
    }
    Ok(())
}

#[cfg(test)]
fn granted(root: &Path) -> System {
    let mut sys = System::default();
    sys.data_dir = Some(root.to_owned());
    let grant = &mut Arc::make_mut(&mut sys.access).declared.fs;
    grant.read = vec!["${dataDir}/baldron-search".into()];
    grant.write = grant.read.clone();
    sys
}

#[test]
fn store_paths_require_explicit_grants_and_plain_names() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    for name in [
        "",
        "..",
        "db/file",
        "a\\b",
        "bad.db",
        "a:b",
        "A",
        "2",
        "-x",
        "this-name-is-more-than-thirty-two-characters",
    ] {
        assert!(StorePath::new(granted(root), name.into()).is_err());
    }
    for write in [false, true] {
        let mut sys = granted(root);
        let caps = &mut Arc::make_mut(&mut sys.access).declared.fs;
        if write {
            caps.write.clear();
        } else {
            caps.read.clear();
        }
        assert!(
            StorePath::new(sys, "main".into())
                .unwrap()
                .directory()
                .is_err()
        );
        assert!(!root.join(ROOT).exists());
    }
    let store = StorePath::new(granted(root), "con".into()).unwrap();
    let path = store.directory().unwrap();
    assert_eq!(path, canonicalize(root).unwrap().join(ROOT).join("db-con"));
    assert_eq!(path, store.directory().unwrap());
    let db = path.join("docs.sqlite");
    check_db_file(&db).unwrap();
    fs::write(&db, []).unwrap();
    check_db_file(&db).unwrap();
    fs::hard_link(&db, path.join("link")).unwrap();
    assert!(check_db_file(&db).is_err());
}

#[cfg(unix)]
#[test]
fn refuse_linked_storage_before_writing() {
    let tmp = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(elsewhere.path(), tmp.path().join(ROOT)).unwrap();
    let path = StorePath::new(granted(tmp.path()), "test".into()).unwrap();
    assert!(path.directory().is_err());
    assert_eq!(fs::read_dir(elsewhere.path()).unwrap().count(), 0);
}

#[test]
fn registry_declarations_keep_typed_results_and_native_references() {
    let registry = crate::describe_host(&[crate::registry()]);
    for signature in [
        "static open(namespace: string, idleSeconds: number): Promise<LocalCatalog>",
        "setSdr(id: number, spaceId: string, version: number, code: Sdr): Promise<void>",
        "recall(spaceId: string, version: number, code: Sdr, limit: number): Promise<(number)[]>",
        "importFromTool(parameters: string): Promise<number>",
        "transformWithTool(id: number, roles: (string)[], semantic: boolean): Promise<string | null>",
        "links(id: number, offset: number, limit: number): Promise<(CatalogEdge)[]>",
        "list(before: number, limit: number): Promise<CatalogList>",
        "static open(name: string): Promise<HeedStore>",
        "get(key: string): Promise<string | null>",
        "static open(name: string): Promise<SqliteStore>",
        "get(id: number): Promise<SqliteDocument | null>",
        "search(query: string, limit: number): Promise<(SqliteHit)[]>",
        "static create(width: number, indices: (number)[]): Promise<Sdr>",
        "jaccard(other: Sdr): Promise<number | null>",
        "intersect(other: Sdr): Promise<Sdr>",
        "static create(dimensions: number, width: number): Promise<VectorIndex>",
        "add(id: number, vector: (number)[], features: Sdr): Promise<void>",
        "searchFiltered(vector: (number)[], limit: number, documentIds: (number)[], features: Sdr): Promise<(VectorHit)[]>",
    ] {
        assert!(
            registry.contains(signature),
            "Missing declaration {signature}"
        );
    }
}
