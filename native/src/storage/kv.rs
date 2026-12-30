//! Named per-application string stores. Each live directory has one LMDB environment.
use super::lifetime::Managed;
use super::{JOBS, StorePath, check_db_file};
use heed::{CommitOrAbort, Database, Env, EnvOpenOptions, types::Str};
use nsh_core::prelude::*;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, LazyLock, Mutex, Weak},
};

const VALUE_LIMIT: usize = 1 << 20;
const MAP_SIZE: usize = 64 << 20;

fn failure(error: heed::Error) -> String {
    format!("HeedStore: {error}")
}

fn validate(key: &str) -> Result<(), String> {
    if !(1..=480).contains(&key.len()) {
        return Err("HeedStore: key must be 1 to 480 UTF-8 bytes".into());
    }
    Ok(())
}

struct LiveStore {
    env: Env,
    db: Database<'static, Str, Str>,
}

type Stores = HashMap<PathBuf, Weak<LiveStore>>;
static OPEN: LazyLock<Mutex<Stores>> = LazyLock::new(|| Mutex::new(HashMap::new()));

impl LiveStore {
    fn open(path: &StorePath) -> Result<Arc<Self>, String> {
        // Authorize each caller before sharing handles. Never hold this mutex for queries.
        let dir = path.directory()?;
        let mut stores = OPEN.lock().map_err(|_| "HeedStore: registry unavailable")?;
        if let Some(store) = stores.get(&dir).and_then(Weak::upgrade) {
            return Ok(store);
        }
        // A last Arc may be dropping on another worker. The Weak is already
        // dead at that point, but heed can still be unmapping the old Env.
        if let Some(event) = heed::env_closing_event(&dir)
            && !event.wait_timeout(std::time::Duration::from_secs(1))
        {
            return Err("HeedStore: environment is closing".into());
        }
        stores.retain(|_, slot| slot.strong_count() != 0);
        for name in ["data.mdb", "lock.mdb"] {
            check_db_file(&dir.join(name))?;
        }
        // SAFETY: dedicated local directory rooted in app data, separate from
        // fff. One live environment, default LMDB locks and short transactions.
        // The two managed files must never be edited or moved while in use.
        let env = unsafe {
            EnvOpenOptions::new()
                .map_size(MAP_SIZE)
                .max_dbs(1)
                .open(&dir)
        }
        .map_err(failure)?;
        let db = env
            .create_databases_and_commit(
                env.write_txn().map_err(failure)?,
                |opener, tx| -> heed::Result<_> {
                    opener
                        .create_database::<Str, Str>(tx, Some("values"))
                        .map(CommitOrAbort::<_, ()>::Commit)
                },
            )
            .map_err(failure)?
            .unwrap_commit();
        let store = Arc::new(Self { env, db });
        stores.insert(dir, Arc::downgrade(&store));
        Ok(store)
    }

    fn read(&self, key: &str) -> Result<Option<String>, String> {
        validate(key)?;
        let txn = self.env.read_txn().map_err(failure)?;
        match self.db.get(&txn, key).map_err(failure)? {
            Some(v) if v.len() > VALUE_LIMIT => Err("HeedStore: value exceeds 1 MiB".into()),
            v => Ok(v.map(str::to_owned)),
        }
    }

    fn write(&self, key: &str, value: Option<&str>) -> Result<bool, String> {
        validate(key)?;
        if value.is_some_and(|v| v.len() > VALUE_LIMIT) {
            return Err("HeedStore: value exceeds 1 MiB".into());
        }
        let mut txn = self.env.write_txn().map_err(failure)?;
        let changed = if let Some(value) = value {
            self.db.put(&mut txn, key, value).map_err(failure)?;
            true
        } else {
            self.db.delete(&mut txn, key).map_err(failure)?
        };
        txn.commit().map_err(failure)?;
        Ok(changed)
    }
}

/// A persistent UTF-8 key/value store. Use a local application data directory.
#[class]
pub struct HeedStore {
    store: Managed<LiveStore>,
}

impl HeedStore {
    async fn run<T: Send + 'static>(
        this: Instance<Self>,
        job: impl FnOnce(&LiveStore) -> Result<T, String> + Send + 'static,
    ) -> Result<T, String> {
        if this.is_disposed() {
            return Err("HeedStore: disposed".into());
        }
        let store = this.with(|s| s.store.share());
        JOBS.run(move || job(&store)).await
    }
}

#[class]
impl HeedStore {
    /// Open or create an app-local named LMDB environment with a 64 MiB map.
    pub async fn open(sys: System, name: String) -> Result<Self, String> {
        let path = StorePath::new(sys, name)?;
        JOBS.run(move || Managed::new(|| LiveStore::open(&path)).map(|store| Self { store }))
            .await
    }

    /// Get a value. Missing keys return null.
    pub async fn get(this: Instance<Self>, key: String) -> Result<Option<String>, String> {
        Self::run(this, move |s| s.read(&key)).await
    }

    /// Replace a value atomically. Keys occupy 1–480 bytes and values at most 1 MiB.
    pub async fn put(this: Instance<Self>, key: String, value: String) -> Result<(), String> {
        Self::run(this, move |s| s.write(&key, Some(&value)).map(|_| ())).await
    }

    /// Delete the key, returning whether it was present.
    pub async fn remove(this: Instance<Self>, key: String) -> Result<bool, String> {
        Self::run(this, move |s| s.write(&key, None)).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_last_drop_and_reopen() {
        let tmp = tempfile::tempdir().unwrap();
        let path = StorePath::new(super::super::granted(tmp.path()), "handoff".into()).unwrap();
        LiveStore::open(&path)
            .unwrap()
            .write("key", Some("v"))
            .unwrap();
        std::thread::scope(|scope| {
            for _ in 0..3 {
                scope.spawn(|| {
                    for _ in 0..12 {
                        let store = LiveStore::open(&path).unwrap();
                        assert_eq!(store.read("key").unwrap().as_deref(), Some("v"));
                        std::thread::yield_now();
                    }
                });
            }
        });
    }

    #[test]
    fn shared_handles_are_isolated_and_persist_on_reopen() {
        let tmp = tempfile::tempdir().unwrap();
        let open = |name: &str| {
            LiveStore::open(
                &StorePath::new(super::super::granted(tmp.path()), name.into()).unwrap(),
            )
            .unwrap()
        };
        let a = open("notes");
        let b = open("notes");
        assert!(Arc::ptr_eq(&a, &b));
        a.write("编目", Some("第一版")).unwrap();
        assert_eq!(b.read("编目").unwrap().as_deref(), Some("第一版"));
        b.write("编目", Some("")).unwrap();
        assert_eq!(open("other").read("编目").unwrap(), None);
        drop(a);
        drop(b);
        let again = open("notes");
        assert_eq!(again.read("编目").unwrap().as_deref(), Some(""));
        assert!(again.write("编目", None).unwrap());
        assert!(!again.write("编目", None).unwrap());
        assert!(again.read("").is_err());
        assert!(again.write(&"x".repeat(481), Some("a")).is_err());
        assert!(
            again
                .write("x", Some(&"b".repeat(VALUE_LIMIT + 1)))
                .is_err()
        );
        assert_eq!(again.read("x").unwrap(), None);
    }
}
