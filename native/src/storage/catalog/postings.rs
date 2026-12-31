//! Disposable LMDB projection. This directory never contains user-authored data.
//! A single worker owns this environment. Keep the three named databases inside
//! one Env so a future hannoy database can use the same transaction boundary.
use super::features::{MAGNITUDE, decode, encode};
use super::model::*;
#[cfg(test)]
use crate::storage::environment::env_key;
use crate::storage::environment::{CLOSE_LIMIT, MAX_MAP, MIB, check_closed, grow_exclusive};
use anyhow::{Context, Result, ensure};
use heed::{
    CommitOrAbort, Database, Env, EnvOpenOptions, MdbError,
    types::{Bytes, Str},
};
use roaring::RoaringBitmap;
use std::{
    collections::HashMap,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

const VERSION: &str = "baldron/catalog/roaring/v1";
const OWNED_FILES: [&str; 3] = ["data.mdb", "lock.mdb", "free-tail"];

type Table = Database<'static, Bytes, Bytes>;
type Meta = Database<'static, Str, Bytes>;

pub(super) struct Postings {
    env: Option<Env>,
    by_bit: Table,
    by_id: Table,
    meta: Meta,
    pub rev: Revision,
}

fn key(prefix: u32, item: u32) -> [u8; 8] {
    ((u64::from(prefix) << 32) | u64::from(item)).to_be_bytes()
}

fn directory(root: &Path) -> Result<PathBuf> {
    let path = super::objects::directory(root, "derived-postings")?;
    for file in OWNED_FILES {
        super::objects::check_file(&path.join(file))?;
    }
    check_closed(&path)?;
    Ok(path)
}

fn discard(path: &Path) -> Result<()> {
    check_closed(path)?;
    for file in OWNED_FILES {
        if let Err(e) = fs::remove_file(path.join(file))
            && e.kind() != ErrorKind::NotFound
        {
            return Err(e).context("无法清理已关闭的派生索引");
        }
    }
    Ok(())
}

// A free page at the end of a non-WRITEMAP LMDB transaction need never be
// written. Its page number can legitimately exceed EOF. Only trust that case
// if this exact transaction left the same physical length when committed.
// This is disposable evidence, never a source of records or a second cursor.
fn free_tail(env: &Env, len: usize) -> Option<String> {
    let meta = env.info();
    let page = env.unnamed_database_stat().page_size as usize;
    if page != 0 && meta.last_page_number < len / page {
        return None;
    }
    Some(format!(
        "{} {} {page} {len}",
        meta.last_txn_id, meta.last_page_number
    ))
}

fn record_extent(env: &Env) -> Result<()> {
    let len = usize::try_from(fs::metadata(env.path().join("data.mdb"))?.len())?;
    if let Some(record) = free_tail(env, len) {
        use std::io::Write;
        let mut marker = tempfile::NamedTempFile::new_in(env.path())?;
        marker.write_all(record.as_bytes())?;
        marker.persist(env.path().join("free-tail"))?;
    }
    Ok(())
}

fn mdb(error: &anyhow::Error) -> Option<&MdbError> {
    match error.downcast_ref::<heed::Error>() {
        Some(heed::Error::Mdb(e)) => Some(e),
        _ => None,
    }
}

impl Postings {
    pub fn clear(root: &Path) -> Result<()> {
        discard(&directory(root)?)
    }

    pub fn open(root: &Path, point: &Watermark) -> Result<Self> {
        let dir = directory(root)?;
        let len = match fs::metadata(dir.join("data.mdb")) {
            Ok(m) => usize::try_from(m.len())?,
            Err(e) if e.kind() == ErrorKind::NotFound => 0,
            Err(e) => return Err(e.into()),
        };
        if len <= MAX_MAP && (len == 0 || len >= 8192) {
            match Self::attempt(&dir, point, len) {
                Ok(Some(index)) => return Ok(index),
                Ok(None) => {}
                Err(e)
                    if matches!(
                        mdb(&e),
                        Some(
                            MdbError::Corrupted
                                | MdbError::Invalid
                                | MdbError::VersionMismatch
                                | MdbError::PageNotFound
                                | MdbError::Incompatible
                        )
                    ) => {}
                Err(e) => return Err(e),
            }
        }
        // A mismatch, incompatible file or oversized Windows mapping is disposable.
        // Never unlink an open environment or anything outside the cache file list.
        discard(&dir)?;
        Self::attempt(&dir, point, 0)?.context("创建派生索引失败")
    }

    fn attempt(dir: &Path, point: &Watermark, len: usize) -> Result<Option<Self>> {
        let initial = len.max(MIB).next_multiple_of(MIB).min(MAX_MAP);
        // SAFETY: one application-wide writer lock and a single owner thread.
        // The files are never edited, moved or unlinked while mapped.
        let env = unsafe {
            EnvOpenOptions::new()
                .map_size(initial)
                .max_dbs(16)
                .open(dir)?
        };
        let (by_bit, by_id, meta) = if len == 0 {
            env.create_databases_and_commit(env.write_txn()?, |opener, txn| -> heed::Result<_> {
                let a = opener.create_database::<Bytes, Bytes>(txn, Some("by-bit"))?;
                let b = opener.create_database::<Bytes, Bytes>(txn, Some("by-id"))?;
                let c = opener.create_database::<Str, Bytes>(txn, Some("control"))?;
                Ok(CommitOrAbort::<_, ()>::Commit((a, b, c)))
            })?
            .unwrap_commit()
        } else {
            // Check before any transaction reads pages beyond the two headers.
            // Use the length from before mapping, since Windows may extend the file.
            if let Some(expected) = free_tail(&env, len) {
                let marker = dir.join("free-tail");
                if !marker.is_file()
                    || fs::metadata(&marker)?.len() > 128
                    || fs::read(marker)? != expected.as_bytes()
                {
                    return Ok(None);
                }
            }
            let tables =
                env.open_databases_and_commit(env.read_txn()?, |opener, txn| -> heed::Result<_> {
                    let a = opener.open_database::<Bytes, Bytes>(txn, Some("by-bit"))?;
                    let b = opener.open_database::<Bytes, Bytes>(txn, Some("by-id"))?;
                    let c = opener.open_database::<Str, Bytes>(txn, Some("control"))?;
                    match (a, b, c) {
                        (Some(a), Some(b), Some(c)) => Ok(CommitOrAbort::Commit((a, b, c))),
                        _ => Ok(CommitOrAbort::Abort(())),
                    }
                })?;
            let CommitOrAbort::Commit(tables) = tables else {
                return Ok(None);
            };
            tables
        };
        let identity = format!("{VERSION}/{}", point.library);
        let mut out = Self {
            env: Some(env),
            by_bit,
            by_id,
            meta,
            rev: 0,
        };
        if len == 0 {
            let mut tx = out.env().write_txn()?;
            out.meta.put(&mut tx, "identity", identity.as_bytes())?;
            out.meta.put(&mut tx, "rev", &0i64.to_be_bytes())?;
            tx.commit()?;
            record_extent(out.env())?;
        } else {
            let rev = {
                let tx = out.env().read_txn()?;
                if out.meta.get(&tx, "identity")? != Some(identity.as_bytes()) {
                    return Ok(None);
                }
                let Some(bytes) = out.meta.get(&tx, "rev")?.and_then(|v| v.try_into().ok()) else {
                    return Ok(None);
                };
                i64::from_be_bytes(bytes)
            };
            if rev < 0 || rev > point.rev {
                return Ok(None);
            }
            out.rev = rev;
        }
        Ok(Some(out))
    }

    fn env(&self) -> &Env {
        self.env.as_ref().expect("live index")
    }

    pub fn matches_history(&self, source: &dyn CatalogSnapshot) -> Result<bool> {
        if self.rev == 0 {
            return Ok(true);
        }
        let Some(stamp) = source.stamp(self.rev)? else {
            return Ok(false);
        };
        let tx = self.env().read_txn()?;
        Ok(self.meta.get(&tx, "stamp")? == Some(stamp.as_slice()))
    }

    #[cfg(test)]
    fn apply(&mut self, changes: &[Change]) -> Result<usize> {
        self.apply_stamped(changes, None)
    }

    pub fn apply_stamped(&mut self, changes: &[Change], stamp: Option<Stamp>) -> Result<usize> {
        let pending = &changes[changes.partition_point(|row| row.rev <= self.rev)..];
        let Some(last) = pending.last() else {
            return Ok(0);
        };
        loop {
            match self.transaction(pending, last.rev, stamp) {
                Ok(()) => {
                    self.rev = last.rev;
                    return Ok(pending.len());
                }
                Err(e) if matches!(mdb(&e), Some(MdbError::MapFull)) => {
                    // transaction() has returned: no transaction or borrowed value survives.
                    // SAFETY: one exclusive file lock and one owning thread, no
                    // clones or active read/write transactions during the resize.
                    unsafe {
                        grow_exclusive(self.env.as_mut().expect("live index"))?;
                    }
                }
                Err(e) => return Err(e),
            }
        }
    }

    fn transaction(&self, changes: &[Change], rev: Revision, stamp: Option<Stamp>) -> Result<()> {
        let mut tx = self.env().write_txn()?;
        let mut dirty: HashMap<[u8; 8], RoaringBitmap> = HashMap::new();
        for change in changes {
            let id = change.id;
            let mut old = HashMap::new();
            // Scan every prior slot, including ones no longer present after an
            // encoder upgrade or tombstone. Do not mutate while a cursor is live.
            for entry in self.by_id.prefix_iter(&tx, &id.to_be_bytes())? {
                let (k, v) = entry?;
                ensure!(k.len() == 8, "invalid forward key");
                old.insert(u32::from_be_bytes(k[4..].try_into()?), decode(v)?);
            }
            let codes = change
                .document
                .as_ref()
                .map(|d| d.codes.as_slice())
                .unwrap_or_default();
            for (slot, raw) in codes {
                let previous = old.remove(slot).unwrap_or_default();
                let current = decode(raw)?;
                self.diff(&mut tx, &mut dirty, id, *slot, &previous, &current)?;
                self.by_id.put(&mut tx, &key(id, *slot), raw)?;
            }
            for (slot, bits) in old {
                self.diff(&mut tx, &mut dirty, id, slot, &bits, &RoaringBitmap::new())?;
                self.by_id.delete(&mut tx, &key(id, slot))?;
            }
        }
        self.flush(&mut tx, &mut dirty)?;
        self.meta.put(&mut tx, "rev", &rev.to_be_bytes())?;
        if let Some(stamp) = stamp {
            self.meta.put(&mut tx, "stamp", &stamp)?;
        } else {
            self.meta.delete(&mut tx, "stamp")?;
        }
        tx.commit()?;
        record_extent(self.env())
    }

    // Bound decoded postings even for dense 65,536-bit inputs. Flushes are
    // inside the same transaction, so MapFull still rolls back the whole batch.
    fn flush(
        &self,
        tx: &mut heed::RwTxn,
        dirty: &mut HashMap<[u8; 8], RoaringBitmap>,
    ) -> Result<()> {
        for (key, bitmap) in dirty.drain() {
            if bitmap.is_empty() {
                self.by_bit.delete(tx, &key)?;
            } else {
                self.by_bit.put(tx, &key, &encode(&bitmap)?)?;
            }
        }
        Ok(())
    }

    fn diff(
        &self,
        tx: &mut heed::RwTxn,
        dirty: &mut HashMap<[u8; 8], RoaringBitmap>,
        id: Id,
        slot: u32,
        old: &RoaringBitmap,
        current: &RoaringBitmap,
    ) -> Result<()> {
        for bit in old ^ current {
            // Quantized magnitudes are for forward cosine reranking only.
            if slot == SEMANTIC && bit >= MAGNITUDE {
                continue;
            }
            if dirty.len() >= 4096 {
                self.flush(tx, dirty)?;
            }
            let k = key(slot, bit);
            let bitmap = match dirty.entry(k) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    e.insert(decode(self.by_bit.get(tx, &k)?.unwrap_or_default())?)
                }
            };
            if current.contains(bit) {
                bitmap.insert(id);
            } else {
                bitmap.remove(id);
            }
        }
        Ok(())
    }

    fn intersection(
        &self,
        tx: &heed::RoTxn,
        slot: u32,
        bits: impl IntoIterator<Item = u32>,
    ) -> Result<RoaringBitmap> {
        let mut ids: Option<RoaringBitmap> = None;
        for bit in bits {
            let Some(bytes) = self.by_bit.get(tx, &key(slot, bit))? else {
                return Ok(RoaringBitmap::new());
            };
            let posting = decode(bytes)?;
            if let Some(previous) = ids.as_mut() {
                *previous &= posting;
                if previous.is_empty() {
                    break;
                }
            } else {
                ids = Some(posting);
            }
        }
        Ok(ids.unwrap_or_default())
    }

    pub fn matches_all(&self, slot: u32, bits: &RoaringBitmap) -> Result<RoaringBitmap> {
        let tx = self.env().read_txn()?;
        self.intersection(&tx, slot, bits)
    }

    pub fn lexical(&self, text: &str, limit: usize) -> Result<Vec<Id>> {
        let tx = self.env().read_txn()?;
        let mut counts = HashMap::<Id, u32>::new();
        // Intersect within one word first. Three different partial signatures
        // are never evidence for a word, even when a query has 256 tokens.
        for slots in super::features::signatures(text, true) {
            for id in self.intersection(&tx, LEXICAL, slots)? {
                *counts.entry(id).or_default() += 1;
            }
        }
        let mut hits: Vec<_> = counts.into_iter().collect();
        hits.sort_unstable_by_key(|(id, n)| (std::cmp::Reverse(*n), *id));
        Ok(hits.into_iter().take(limit).map(|(id, _)| id).collect())
    }

    pub fn overlap(
        &self,
        slot: u32,
        bits: &RoaringBitmap,
        filter: Option<&RoaringBitmap>,
        limit: usize,
    ) -> Result<Vec<Id>> {
        let tx = self.env().read_txn()?;
        self.count_overlaps(&tx, slot, bits, filter, limit)
    }

    fn count_overlaps(
        &self,
        tx: &heed::RoTxn,
        slot: u32,
        bits: &RoaringBitmap,
        filter: Option<&RoaringBitmap>,
        limit: usize,
    ) -> Result<Vec<Id>> {
        let mut counts = HashMap::<Id, u32>::new();
        for bit in bits {
            if slot == SEMANTIC && bit >= MAGNITUDE {
                continue;
            }
            if let Some(bytes) = self.by_bit.get(tx, &key(slot, bit))? {
                let mut posting = decode(bytes)?;
                if let Some(keep) = filter {
                    posting &= keep;
                }
                for id in posting {
                    *counts.entry(id).or_default() += 1;
                }
            }
        }
        let mut hits: Vec<_> = counts.into_iter().collect();
        hits.sort_unstable_by_key(|(id, n)| (std::cmp::Reverse(*n), *id));
        Ok(hits.into_iter().take(limit).map(|(id, _)| id).collect())
    }

    pub fn similar(&self, id: Id, limit: usize) -> Result<Vec<Id>> {
        let tx = self.env().read_txn()?;
        let mut totals = HashMap::<Id, f64>::new();
        for (slot, weight) in [(LEXICAL, 1.0), (PIXELS, 0.3), (SEMANTIC, 1.0)] {
            let Some(raw) = self.by_id.get(&tx, &key(id, slot))? else {
                continue;
            };
            let code = decode(raw)?;
            for other in self.count_overlaps(&tx, slot, &code, None, limit * 4 + 1)? {
                if id == other {
                    continue;
                }
                if let Some(raw) = self.by_id.get(&tx, &key(other, slot))? {
                    let candidate = decode(raw)?;
                    let similarity = if slot == SEMANTIC {
                        f64::from(super::features::cosine(&code, &candidate))
                    } else {
                        code.intersection_len(&candidate) as f64
                            / code.union_len(&candidate).max(1) as f64
                    };
                    if similarity > 0. {
                        *totals.entry(other).or_default() += weight * similarity;
                    }
                }
            }
        }
        let mut hits: Vec<_> = totals.into_iter().collect();
        hits.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        Ok(hits.into_iter().take(limit).map(|e| e.0).collect())
    }

    pub fn semantic(
        &self,
        query: &RoaringBitmap,
        filter: Option<&RoaringBitmap>,
        limit: usize,
    ) -> Result<Vec<Id>> {
        let candidates = self.overlap(SEMANTIC, query, filter, limit * 4)?;
        let tx = self.env().read_txn()?;
        let mut scored = Vec::new();
        for id in candidates {
            if let Some(bytes) = self.by_id.get(&tx, &key(id, SEMANTIC))? {
                let score = super::features::cosine(query, &decode(bytes)?);
                if score > 0. {
                    scored.push((id, score));
                }
            }
        }
        scored.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        Ok(scored.into_iter().take(limit).map(|(id, _)| id).collect())
    }
}

impl Drop for Postings {
    fn drop(&mut self) {
        if let Some(env) = self.env.take() {
            let closed = env.prepare_for_closing();
            if !closed.wait_timeout(CLOSE_LIMIT) {
                eprintln!("检索映射尚在释放，下次打开前将再次检查");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: u32, rev: i64, bits: impl Iterator<Item = u32>) -> Change {
        Change {
            id,
            rev,
            document: Some(Document {
                title: String::new(),
                body: String::new(),
                slugs: vec![],
                codes: vec![(LEXICAL, encode(&bits.collect()).unwrap())],
            }),
        }
    }

    #[test]
    fn partial_signatures_from_distinct_terms_never_add_up_to_a_match() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut map = Postings::open(
            root.path(),
            &Watermark {
                library: "first".into(),
                rev: 2,
            },
        )?;
        let q = (0..100)
            .map(|i| format!("term{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        let keys: Vec<_> = super::super::features::signatures(&q, true).collect();
        let partial = [keys[0][0], keys[1][1], keys[2][2]];
        map.apply(&[
            row(1, 1, partial.into_iter()),
            row(2, 2, keys[3].into_iter()),
        ])?;
        assert_eq!(map.lexical(&q, 10)?, [2]);
        Ok(())
    }

    #[test]
    fn resize_and_reopen_with_a_committed_watermark() -> Result<()> {
        let root = tempfile::tempdir()?;
        let dir = root.path().join("derived-postings");
        let point = Watermark {
            library: "first".into(),
            rev: 97,
        };
        let mut map = Postings::open(root.path(), &point)?;
        assert_eq!(map.env().info().map_size, MIB);
        // Several tens of thousands of distinct postings force MapFull.
        let rows: Vec<_> = (1..=96)
            .map(|id| row(id, id.into(), id * 600..(id + 1) * 600))
            .collect();
        assert_eq!(map.apply(&rows)?, 96);
        let grown = map.env().info().map_size;
        assert!(grown > MIB && grown <= 8 * MIB);
        eprintln!("LMDB grew from {MIB} to {grown} bytes");
        let needle = RoaringBitmap::from([605, 620]);
        assert_eq!(map.matches_all(LEXICAL, &needle)?, RoaringBitmap::from([1]));
        drop(map);
        assert!(heed::env_closing_event(env_key(&dir)?).is_none());
        let mut map = Postings::open(root.path(), &point)?;
        assert_eq!(map.rev, 96);
        assert_eq!(map.apply(&rows)?, 0);
        // The first operation must roll back together with the invalid second code.
        let mut bad = row(2, 98, 20..80);
        bad.document
            .as_mut()
            .unwrap()
            .codes
            .push((PIXELS, vec![1, 2, 3]));
        let updates = [row(1, 97, 20..80), bad];
        assert!(map.apply(&updates).is_err());
        assert_eq!(map.rev, 96);
        assert_eq!(map.matches_all(LEXICAL, &needle)?, RoaringBitmap::from([1]));
        assert_eq!(map.apply(&updates[..1])?, 1);
        assert!(map.overlap(LEXICAL, &needle, None, 20)?.is_empty());
        drop(map);
        let reopened = Postings::open(root.path(), &point)?;
        assert_eq!(reopened.rev, 97);
        drop(reopened);
        let rolled_back = Postings::open(
            root.path(),
            &Watermark {
                library: "first".into(),
                rev: 95,
            },
        )?;
        assert_eq!(rolled_back.rev, 0);
        Ok(())
    }

    #[test]
    fn closing_event_matches_the_env_even_through_a_path_alias() -> Result<()> {
        let root = tempfile::tempdir()?;
        let alias = root.path().join("other").join("..");
        fs::create_dir(root.path().join("other"))?;
        let point = Watermark {
            library: "one".into(),
            rev: 0,
        };
        let map = Postings::open(&alias, &point)?;
        let key = env_key(&alias.join("derived-postings"))?;
        assert_eq!(map.env().path(), key);
        let event = heed::env_closing_event(&key).context("找不到活动映射的关闭事件")?;
        drop(map);
        assert!(event.wait_timeout(CLOSE_LIMIT));
        assert!(heed::env_closing_event(&key).is_none());
        Ok(())
    }

    #[test]
    fn truncated_map_and_incomplete_named_tables_are_discarded() -> Result<()> {
        let root = tempfile::tempdir()?;
        let dir = directory(root.path())?;
        let point = Watermark {
            library: "one".into(),
            rev: 8,
        };
        let mut map = Postings::open(root.path(), &point)?;
        map.apply(&[row(1, 8, 20..90)])?;
        let page = map.env().unnamed_database_stat().page_size;
        drop(map);
        fs::OpenOptions::new()
            .write(true)
            .open(dir.join("data.mdb"))?
            .set_len(2 * u64::from(page))?;
        let map = Postings::open(root.path(), &point)?;
        assert_eq!(map.rev, 0);
        drop(map);
        Postings::clear(root.path())?;
        // SAFETY: exclusive fixture, no other handles or threads.
        let env = unsafe { EnvOpenOptions::new().map_size(MIB).max_dbs(16).open(&dir)? };
        let meta = env
            .create_databases_and_commit(env.write_txn()?, |opener, txn| -> heed::Result<_> {
                let m = opener.create_database::<Str, Bytes>(txn, Some("control"))?;
                Ok(CommitOrAbort::<_, ()>::Commit(m))
            })?
            .unwrap_commit();
        let mut tx = env.write_txn()?;
        meta.put(&mut tx, "identity", format!("{VERSION}/one").as_bytes())?;
        meta.put(&mut tx, "rev", &8i64.to_be_bytes())?;
        tx.commit()?;
        assert!(env.prepare_for_closing().wait_timeout(CLOSE_LIMIT));
        assert_eq!(Postings::open(root.path(), &point)?.rev, 0);
        Ok(())
    }

    #[test]
    fn only_owned_index_files_can_be_discarded() -> Result<()> {
        let root = tempfile::tempdir()?;
        let dir = directory(root.path())?;
        let neighbor = dir.join("unrelated.txt");
        fs::write(&neighbor, b"keep")?;
        fs::write(dir.join("data.mdb"), b"interrupted")?;
        let mut index = Postings::open(
            root.path(),
            &Watermark {
                library: "a".into(),
                rev: 1,
            },
        )?;
        index.apply(&[row(4, 1, 3..20)])?;
        drop(index);
        let index = Postings::open(
            root.path(),
            &Watermark {
                library: "b".into(),
                rev: 1,
            },
        )?;
        assert_eq!(index.rev, 0);
        assert!(
            index
                .overlap(LEXICAL, &RoaringBitmap::from([5]), None, 10)?
                .is_empty()
        );
        drop(index);
        Postings::clear(root.path())?;
        assert!(!dir.join("data.mdb").exists() && !dir.join("lock.mdb").exists());
        assert_eq!(fs::read(neighbor)?, b"keep");
        Ok(())
    }
}
