//! Feature IDs live in their own coordinate space, separate from document IDs.
use super::JOBS;
use nsh_core::prelude::*;
use roaring::RoaringBitmap;
use std::sync::Arc;

const MAX_ACTIVE: u64 = 65_536;

/// Immutable sparse distributed representation. Only the original input crosses
/// into Rust. Set operations return another handle with its own lifetime.
#[class]
#[derive(Clone)]
pub struct Sdr {
    pub(super) width: u32,
    pub(super) bits: Arc<RoaringBitmap>,
    count: u32,
}

impl Sdr {
    pub(super) fn from_bits(width: u32, mut active: Vec<u32>) -> Result<Self, String> {
        if width == 0 || active.len() > MAX_ACTIVE as usize || active.iter().any(|&b| b >= width) {
            return Err("Sdr: expected a positive width and at most 65536 in-range indices".into());
        }
        // Roaring's container list is sorted. Descending container keys would
        // otherwise shift all preceding containers for every new high word.
        active.sort_unstable();
        active.dedup();
        Ok(Self {
            width,
            count: active.len() as u32,
            bits: Arc::new(active.into_iter().collect()),
        })
    }

    pub(super) fn snapshot(handle: &Instance<Self>) -> Result<Self, String> {
        if handle.is_disposed() {
            return Err("Sdr: disposed".into());
        }
        Ok(handle.with(Clone::clone))
    }

    async fn pair<T: Send + 'static>(
        this: Instance<Self>,
        other: Instance<Self>,
        op: impl FnOnce(&RoaringBitmap, &RoaringBitmap) -> T + Send + 'static,
    ) -> Result<T, String> {
        let a = Self::snapshot(&this)?;
        let b = Self::snapshot(&other)?;
        if a.width != b.width {
            return Err("Sdr: different widths".into());
        }
        JOBS.run(move || Ok(op(&a.bits, &b.bits))).await
    }

    async fn set(
        this: Instance<Self>,
        other: Instance<Self>,
        op: fn(&RoaringBitmap, &RoaringBitmap) -> RoaringBitmap,
    ) -> Result<Self, String> {
        let width = Self::snapshot(&this)?.width;
        Self::pair(this, other, move |a, b| {
            let bits = op(a, b);
            let count = bits.len();
            if count > MAX_ACTIVE {
                return Err("Sdr: result exceeds 65536 active bits".into());
            }
            Ok(Self {
                width,
                count: count as u32,
                bits: Arc::new(bits),
            })
        })
        .await?
    }
}

#[class]
impl Sdr {
    /// Bit positions are zero-based. Repeated positions count once.
    pub async fn create(width: u32, indices: Vec<u32>) -> Result<Self, String> {
        JOBS.run(move || Self::from_bits(width, indices)).await
    }

    /// Number of addressable feature positions.
    #[getter]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Number of active positions.
    #[getter]
    pub fn count(&self) -> u32 {
        self.count
    }

    /// Number of shared active positions, without materializing an intersection.
    pub async fn overlap(this: Instance<Self>, other: Instance<Sdr>) -> Result<u32, String> {
        Self::pair(this, other, |a, b| a.intersection_len(b) as u32).await
    }

    /// Intersection over union. Two empty SDRs have no defined score.
    pub async fn jaccard(
        this: Instance<Self>,
        other: Instance<Sdr>,
    ) -> Result<Option<f64>, String> {
        Self::pair(this, other, |a, b| {
            let common = a.intersection_len(b);
            let total = a.len() + b.len() - common;
            (total != 0).then(|| common as f64 / total as f64)
        })
        .await
    }

    /// Positions that are active in both SDRs.
    pub async fn intersect(this: Instance<Self>, other: Instance<Sdr>) -> Result<Self, String> {
        Self::set(this, other, |a, b| a & b).await
    }

    /// Positions active in either SDR.
    pub async fn union(this: Instance<Self>, other: Instance<Sdr>) -> Result<Self, String> {
        Self::set(this, other, |a, b| a | b).await
    }

    /// Positions active in this SDR only.
    pub async fn difference(this: Instance<Self>, other: Instance<Sdr>) -> Result<Self, String> {
        Self::set(this, other, |a, b| a - b).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn immutable_feature_refs_survive_independent_disposal() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        rt.block_on(async {
            let a = Instance::new(Sdr::create(8, vec![7, 0, 2, 2]).await.unwrap());
            let b = Instance::new(Sdr::create(8, vec![2, 3]).await.unwrap());
            assert_eq!(a.with(Sdr::count), 3);
            assert_eq!(Sdr::overlap(a.clone(), a.clone()).await.unwrap(), 3);
            assert_eq!(Sdr::overlap(a.clone(), b.clone()).await.unwrap(), 1);
            assert_eq!(
                Sdr::jaccard(a.clone(), b.clone()).await.unwrap(),
                Some(0.25)
            );
            assert_eq!(Sdr::union(a.clone(), b.clone()).await.unwrap().count(), 4);
            let intersection = Sdr::intersect(a.clone(), b.clone()).await.unwrap();
            let difference = Sdr::difference(a.clone(), b.clone()).await.unwrap();
            b.dispose();
            assert_eq!(intersection.bits.iter().collect::<Vec<_>>(), [2]);
            assert_eq!(difference.bits.iter().collect::<Vec<_>>(), [0, 7]);
            assert!(Sdr::overlap(a.clone(), b).await.is_err());
            let c = Instance::new(Sdr::create(7, vec![]).await.unwrap());
            assert!(Sdr::union(a, c.clone()).await.is_err());
            assert_eq!(Sdr::jaccard(c.clone(), c).await.unwrap(), None);
        });
    }

    #[test]
    fn validates_width_positions_and_capacity() {
        assert!(Sdr::from_bits(0, vec![]).is_err());
        assert!(Sdr::from_bits(8, vec![8]).is_err());
        assert!(Sdr::from_bits(8, vec![0; 65_537]).is_err());
    }
}
