//! One explicit build yields one immutable, disposable HNSW snapshot.
//! IDs returned by FTS are document IDs. SDR bits are feature IDs.
use super::lifetime::Managed;
use super::{JOBS, StorePath, sdr::Sdr};
use crate::background::Limit;
use hannoy::{Database, Reader, Writer, distances::Cosine};
use heed::{CommitOrAbort, Env, EnvOpenOptions};
use nsh_core::prelude::*;
use rand::{SeedableRng, rngs::StdRng};
use roaring::RoaringBitmap;
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use tempfile::TempDir;

const MAX_DOCS: usize = 16_384;
const MAX_FLOATS: usize = 4 * 1024 * 1024;
const MAX_BITS: u64 = 524_288;
static BUILD: Limit = Limit::new("VectorIndex build", 1);

#[derive(Debug, JsObject)]
pub struct VectorHit {
    /// ID supplied to add().
    pub id: u32,
    /// Hannoy cosine distance. Lower is closer.
    pub distance: f32,
}

struct Row {
    vector: Vec<f32>,
    features: Sdr,
}

#[derive(Default)]
struct Batch {
    rows: BTreeMap<u32, Row>,
    bits: u64,
}

struct Snapshot {
    // Drop the mapping before the private directory, especially on Windows.
    env: Env,
    db: Database<'static, Cosine>,
    postings: HashMap<u32, RoaringBitmap>,
    _dir: TempDir,
}

// Indexing can use Rayon internally. Keep it separate from fff's global pool.
fn build(
    path: &Path,
    dimensions: usize,
    batch: &Batch,
    cancel: &AtomicBool,
) -> Result<Snapshot, String> {
    if batch.rows.is_empty() {
        return Err("VectorIndex: add documents before building".into());
    }
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .map_err(failure)?;
    pool.install(|| {
        let dir = tempfile::Builder::new()
            .prefix("index-")
            .tempdir_in(path)
            .map_err(failure)?;
        // SAFETY: exclusively owned fresh local directory. Only this environment
        // touches the database; default locking is enabled and it outlives all txns.
        let env = unsafe {
            EnvOpenOptions::new()
                .map_size(128 << 20)
                .max_dbs(1)
                .open(dir.path())
        }
        .map_err(failure)?;
        let db = env
            .create_databases_and_commit(
                env.write_txn().map_err(failure)?,
                |opener, tx| -> heed::Result<_> {
                    opener
                        .create_database(tx, Some("vectors"))
                        .map(CommitOrAbort::<_, ()>::Commit)
                },
            )
            .map_err(failure)?
            .unwrap_commit();
        let mut writer = Writer::<Cosine>::new(db, 0, dimensions);
        writer.set_tmpdir(dir.path());
        let mut txn = env.write_txn().map_err(failure)?;
        let mut postings = HashMap::<u32, RoaringBitmap>::new();
        for (&id, row) in &batch.rows {
            if cancel.load(Ordering::Relaxed) {
                return Err("VectorIndex: disposed".into());
            }
            writer
                .add_item(&mut txn, id, &row.vector)
                .map_err(failure)?;
            for bit in row.features.bits.iter() {
                postings.entry(bit).or_default().insert(id);
            }
        }
        let mut rng = StdRng::seed_from_u64(42);
        writer
            .builder(&mut rng)
            .ef_construction(100)
            .cancel(|| cancel.load(Ordering::Relaxed))
            .build::<16, 32>(&mut txn)
            .map_err(failure)?;
        txn.commit().map_err(failure)?;
        Ok(Snapshot {
            env,
            db,
            postings,
            _dir: dir,
        })
    })
}

fn failure(e: impl std::fmt::Display) -> String {
    format!("VectorIndex: {e}")
}

impl Snapshot {
    fn search(
        &self,
        vector: &[f32],
        limit: usize,
        filter: Option<(Vec<u32>, Sdr)>,
        cancel: &AtomicBool,
    ) -> Result<Vec<VectorHit>, String> {
        let mut documents = RoaringBitmap::new();
        let txn = self.env.read_txn().map_err(failure)?;
        let reader = Reader::<Cosine>::open(&txn, 0, self.db).map_err(failure)?;
        let mut search = reader.nns(limit);
        search.ef_search(limit.max(64));
        if let Some((mut allowed, query)) = filter {
            if allowed.is_empty() || query.bits.is_empty() {
                return Ok(Vec::new());
            }
            allowed.sort_unstable();
            allowed.dedup();
            // Map feature IDs to the union of their postings first. Never
            // reinterpret a feature bitmap as permission to return documents.
            for bit in query.bits.iter() {
                if let Some(ids) = self.postings.get(&bit) {
                    documents |= ids;
                }
            }
            documents &= RoaringBitmap::from_iter(allowed);
            if documents.is_empty() {
                return Ok(Vec::new());
            }
            search.candidates(&documents);
        }
        let hits = search
            .by_vector_with_cancellation(&txn, vector, || cancel.load(Ordering::Relaxed))
            .map_err(failure)?;
        if hits.did_cancel() {
            return Err("VectorIndex: disposed".into());
        }
        Ok(hits
            .into_nns()
            .into_iter()
            .map(|(id, distance)| VectorHit { id, distance })
            .collect())
    }
}

enum Phase {
    Adding(Batch),
    Ready(Arc<Snapshot>),
}

struct Index {
    path: StorePath,
    dimensions: usize,
    width: u32,
    cancel: AtomicBool,
    phase: Mutex<Phase>,
}

impl Index {
    fn new(path: StorePath, dimensions: u32, width: u32) -> Result<Self, String> {
        if !(1..=4096).contains(&dimensions) || width == 0 {
            return Err("VectorIndex: expected 1–4096 dimensions and positive SDR width".into());
        }
        Ok(Self {
            path,
            dimensions: dimensions as usize,
            width,
            cancel: AtomicBool::new(false),
            phase: Mutex::new(Phase::Adding(Batch::default())),
        })
    }

    fn normalize(&self, mut values: Vec<f32>) -> Result<Vec<f32>, String> {
        if values.len() != self.dimensions {
            return Err("VectorIndex: wrong vector length".into());
        }
        // f64 accumulation avoids overflowing for finite but large f32 inputs.
        let length = values
            .iter()
            .map(|&v| f64::from(v).powi(2))
            .sum::<f64>()
            .sqrt();
        if !length.is_finite() || length == 0.0 {
            return Err("VectorIndex: expected finite values and nonzero norm".into());
        }
        for value in &mut values {
            *value = (f64::from(*value) / length) as f32;
        }
        Ok(values)
    }

    fn add(&self, id: u32, vector: Vec<f32>, features: Sdr) -> Result<(), String> {
        let vector = self.normalize(vector)?;
        if features.width != self.width {
            return Err("VectorIndex: mismatched SDR width".into());
        }
        let mut state = self.phase.try_lock().map_err(|_| "VectorIndex: busy")?;
        let Phase::Adding(batch) = &mut *state else {
            return Err("VectorIndex: already built".into());
        };
        let total = batch.rows.len() + 1;
        let bits = batch.bits + u64::from(features.count());
        if total > MAX_DOCS || total * self.dimensions > MAX_FLOATS || bits > MAX_BITS {
            return Err("VectorIndex: snapshot capacity exceeded".into());
        }
        if batch.rows.contains_key(&id) {
            return Err("VectorIndex: duplicate document ID".into());
        }
        batch.rows.insert(id, Row { vector, features });
        batch.bits = bits;
        Ok(())
    }

    fn seal(&self) -> Result<(), String> {
        let mut state = self.phase.try_lock().map_err(|_| "VectorIndex: busy")?;
        let Phase::Adding(batch) = &*state else {
            return Err("VectorIndex: already built".into());
        };
        let snapshot = build(
            &self.path.directory()?,
            self.dimensions,
            batch,
            &self.cancel,
        )?;
        *state = Phase::Ready(Arc::new(snapshot));
        Ok(())
    }

    fn query(
        &self,
        vector: Vec<f32>,
        limit: u32,
        filter: Option<(Vec<u32>, Sdr)>,
    ) -> Result<Vec<VectorHit>, String> {
        if !(1..=100).contains(&limit) {
            return Err("VectorIndex: limit must be 1–100".into());
        }
        if let Some((ids, sdr)) = &filter
            && (ids.len() > MAX_DOCS || sdr.width != self.width)
        {
            return Err("VectorIndex: candidate limit or SDR width mismatch".into());
        }
        let vector = self.normalize(vector)?;
        let snapshot = match &*self.phase.try_lock().map_err(|_| "VectorIndex: busy")? {
            Phase::Adding(_) => return Err("VectorIndex: call build first".into()),
            Phase::Ready(index) => index.clone(),
        };
        snapshot.search(&vector, limit as usize, filter, &self.cancel)
    }
}

/// A disposable, single-build cosine HNSW index. The app supplies vectors and document IDs.
#[class]
pub struct VectorIndex {
    inner: Managed<Index>,
}

impl Drop for VectorIndex {
    fn drop(&mut self) {
        self.inner.share().cancel.store(true, Ordering::Relaxed);
    }
}

impl VectorIndex {
    fn inner(this: &Instance<Self>) -> Result<Arc<Index>, String> {
        if this.is_disposed() {
            return Err("VectorIndex: disposed".into());
        }
        Ok(this.with(|s| s.inner.share()))
    }
}

#[class]
impl VectorIndex {
    /// Create an empty session. Up to 4096 dense dimensions and 16384 documents.
    pub async fn create(sys: System, dimensions: u32, width: u32) -> Result<Self, String> {
        let path = StorePath::new(sys, "vectors".into())?;
        let index = Index::new(path, dimensions, width)?;
        JOBS.run(move || {
            index.path.directory()?;
            Ok(Self {
                inner: Managed::new(|| Ok(Arc::new(index)))?,
            })
        })
        .await
    }

    /// Stage one unique document. Await additions before calling build.
    pub async fn add(
        this: Instance<Self>,
        id: u32,
        vector: Vec<f32>,
        features: Instance<Sdr>,
    ) -> Result<(), String> {
        let index = Self::inner(&this)?;
        let features = Sdr::snapshot(&features)?;
        JOBS.run(move || index.add(id, vector, features)).await
    }

    /// Seal the snapshot. Re-create the index to replace its contents.
    pub async fn build(this: Instance<Self>) -> Result<(), String> {
        let index = Self::inner(&this)?;
        BUILD.run(move || index.seal()).await
    }

    /// Return at most 100 nearest neighbors from the entire snapshot.
    pub async fn search(
        this: Instance<Self>,
        vector: Vec<f32>,
        limit: u32,
    ) -> Result<Vec<VectorHit>, String> {
        let index = Self::inner(&this)?;
        JOBS.run(move || index.query(vector, limit, None)).await
    }

    /// Search only listed document IDs sharing at least one active query feature.
    /// Empty lists or an empty query SDR yield no hits.
    pub async fn search_filtered(
        this: Instance<Self>,
        vector: Vec<f32>,
        limit: u32,
        document_ids: Vec<u32>,
        features: Instance<Sdr>,
    ) -> Result<Vec<VectorHit>, String> {
        let index = Self::inner(&this)?;
        let features = Sdr::snapshot(&features)?;
        JOBS.run(move || index.query(vector, limit, Some((document_ids, features))))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(root: &Path) -> Index {
        let path = StorePath::new(super::super::granted(root), "sample".into()).unwrap();
        Index::new(path, 3, 512).unwrap()
    }

    fn bits(active: &[u32]) -> Sdr {
        Sdr::from_bits(512, active.to_vec()).unwrap()
    }

    #[test]
    fn search_applies_feature_postings_and_document_scope_before_ranking() {
        let tmp = tempfile::tempdir().unwrap();
        let x = index(tmp.path());
        let query = vec![1.0, 0.0, 0.0];
        for (id, v, mask) in [
            (1, vec![0.7, 0.7, 0.0], bits(&[101, 207])),
            (2, vec![0.99, 0.1, 0.0], bits(&[101, 311])),
            (3, vec![0.0, 1.0, 0.0], bits(&[101])),
            (4, query.clone(), bits(&[101])),
            (5, vec![1.0, 0.04, 0.0], bits(&[404])),
        ] {
            x.add(id, v, mask).unwrap();
        }
        x.seal().unwrap();
        assert_eq!(x.query(query.clone(), 1, None).unwrap()[0].id, 4);
        let selected = |ids: &[u32], features: &[u32]| {
            x.query(query.clone(), 5, Some((ids.to_vec(), bits(features))))
                .unwrap()
                .into_iter()
                .map(|hit| hit.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(selected(&[1, 2, 5, 5, 90], &[101, 207]), [2, 1]);
        assert_eq!(selected(&[1, 2, 5], &[404]), [5]);
        assert_eq!(selected(&[1, 2, 5], &[101, 404]), [5, 2, 1]);
        assert!(selected(&[], &[101]).is_empty());
        assert!(selected(&[1, 2, 5], &[]).is_empty());
        assert!(selected(&[1, 2, 5], &[1, 2, 5]).is_empty());
        assert!(selected(&[1, 2], &[404]).is_empty());
        assert!(x.query(query.clone(), 0, None).is_err());
        assert!(x.query(query.clone(), 101, None).is_err());
        assert!(
            x.query(
                query.clone(),
                2,
                Some((vec![1; MAX_DOCS + 1], bits(&[101])))
            )
            .is_err()
        );
        assert!(
            x.query(
                query.clone(),
                1,
                Some((vec![1], Sdr::from_bits(2, vec![1]).unwrap()))
            )
            .is_err()
        );
        assert!(x.add(6, query, bits(&[])).is_err());
        assert!(x.seal().is_err());
        let path = x.path.directory().unwrap();
        drop(x);
        assert_eq!(std::fs::read_dir(path).unwrap().count(), 0);
    }

    #[test]
    fn graph_search_respects_a_large_candidate_set() {
        // hannoy 0.3 scans small filtered sets. Keep >1000 *valid*
        // candidates so this test exercises filtering during HNSW traversal.
        let tmp = tempfile::tempdir().unwrap();
        let x = index(tmp.path());
        let feature = bits(&[101]);
        x.add(0, vec![1.0, 0.0, 0.0], feature.clone()).unwrap();
        x.add(1, vec![1.0, 0.0, 0.0], bits(&[404])).unwrap();
        for id in 2..=1025 {
            let angle = (id as f32) / 512.0;
            x.add(id, vec![angle.cos(), angle.sin(), 0.1], feature.clone())
                .unwrap();
        }
        x.seal().unwrap();
        let allowed = (1..=1025).rev().collect();
        let hits = x
            .query(vec![1.0, 0.0, 0.0], 5, Some((allowed, feature)))
            .unwrap();
        assert_eq!(hits.len(), 5);
        assert!(
            hits.iter()
                .all(|hit| hit.id >= 2 && hit.distance.is_finite())
        );
        assert!(hits.windows(2).all(|v| v[0].distance <= v[1].distance));
    }

    #[test]
    fn invalid_rows_do_not_poison_a_new_batch() {
        let tmp = tempfile::tempdir().unwrap();
        let x = index(tmp.path());
        assert!(x.query(vec![1.0, 0.0, 0.0], 1, None).is_err());
        assert!(x.seal().is_err());
        for invalid in [
            vec![],
            vec![0.0; 3],
            vec![1.0; 4],
            vec![f32::INFINITY; 3],
            vec![f32::NAN; 3],
        ] {
            assert!(x.add(7, invalid, bits(&[1])).is_err());
        }
        assert!(
            x.add(7, vec![1.0; 3], Sdr::from_bits(128, vec![1]).unwrap())
                .is_err()
        );
        x.add(7, vec![f32::MAX; 3], bits(&[1])).unwrap();
        assert!(x.add(7, vec![1.0; 3], bits(&[1])).is_err());
        x.seal().unwrap();
        let top = x.query(vec![f32::MIN_POSITIVE; 3], 2, None).unwrap();
        assert_eq!(top.len(), 1);
        assert_eq!(top[0].id, 7);
        assert!(top[0].distance.is_finite());
    }

    #[test]
    fn cancelled_build_drops_private_files() {
        let tmp = tempfile::tempdir().unwrap();
        let x = index(tmp.path());
        let path = x.path.directory().unwrap();
        x.add(7, vec![1.0; 3], bits(&[1])).unwrap();
        x.cancel.store(true, Ordering::Relaxed);
        assert!(x.seal().is_err());
        assert_eq!(std::fs::read_dir(path).unwrap().count(), 0);
    }
}
