//! Projections know only committed snapshots, never the application or a browser.
use super::{features, fulltext::FullText, model::*, postings::Postings};
use anyhow::{Result, ensure};
use roaring::RoaringBitmap;
use std::{collections::BTreeMap, path::Path};

pub(super) enum Query {
    Text {
        text: String,
        mode: String,
        projection: Option<Result<RoaringBitmap, String>>,
    },
    Similar(Id),
    Sparse {
        slot: u32,
        bits: std::sync::Arc<RoaringBitmap>,
    },
}

pub(super) trait SearchIndex {
    fn catch_up(&mut self, view: &dyn CatalogSnapshot) -> Result<CatalogHits>;
    fn search(&self, q: Query, limit: usize, hits: &mut CatalogHits) -> Result<()>;
}

pub(super) struct LocalIndex {
    text: FullText,
    bits: Postings,
}

impl LocalIndex {
    pub fn open(root: &Path, view: &dyn CatalogSnapshot) -> Result<Self> {
        let point = view.watermark()?;
        let mut bits = Postings::open(root, &point)?;
        if !bits.matches_history(view)? {
            drop(bits);
            Postings::clear(root)?;
            bits = Postings::open(root, &point)?;
        }
        Ok(Self {
            bits,
            text: FullText::empty()?,
        })
    }

    fn text(&self, q: &str, k: usize) -> Result<Vec<Id>> {
        let exact = self.text.rank(q, k * 2)?;
        let mut near = self.bits.lexical(q, k)?;
        // Hash collisions can never add a document absent from the exact results.
        near.retain(|id| exact.contains(id));
        Ok(fuse(&[(&exact, 1.), (&near, 0.35)], k))
    }

    fn image(
        &self,
        q: &str,
        k: usize,
        projection: Option<Result<RoaringBitmap, String>>,
    ) -> Result<(Vec<Id>, String)> {
        let (words, more) = features::visual_query(q);
        let filter = if words.is_empty() {
            None
        } else {
            Some(self.bits.matches_all(PIXELS, &words)?)
        };
        let mut note = match (&filter, more) {
            (Some(_), false) => "按截图的颜色、明暗或布局筛选".to_owned(),
            (Some(_), true) => "仅按可识别的颜色、明暗或布局筛选，其余描述未参与排序。".to_owned(),
            (None, _) => "未启用语义模型。可用“红色”“顶部蓝色”“深色”或“长图”等视觉词。".to_owned(),
        };
        if more
            && !filter.as_ref().is_some_and(RoaringBitmap::is_empty)
            && let Some(output) = projection
        {
            match output {
                Err(message) => note = format!("模型未就绪，视觉词仍可用。{message}"),
                Ok(query) => {
                    let ids = self.bits.semantic(&query, filter.as_ref(), k)?;
                    if !ids.is_empty() {
                        return Ok((
                            ids,
                            if filter.is_some() {
                                "已按画面属性筛选，再用本地 CLIP 排序"
                            } else {
                                "本地 CLIP 语义相似度排序"
                            }
                            .to_owned(),
                        ));
                    }
                    note = "暂无语义结果，仅保留可识别的画面匹配。可用「重新清洗」补算特征。"
                        .to_owned();
                }
            }
        }
        Ok((
            filter
                .map(|ids| ids.iter().take(k).collect())
                .unwrap_or_default(),
            note,
        ))
    }
}

impl SearchIndex for LocalIndex {
    fn catch_up(&mut self, view: &dyn CatalogSnapshot) -> Result<CatalogHits> {
        let rev = view.watermark()?.rev;
        let mut hits = CatalogHits {
            ids: vec![],
            notice: None,
            rev: rev as f64,
            full_text_changes: 0,
            posting_changes: 0,
        };
        loop {
            let after = self.text.rev.min(self.bits.rev);
            if after == rev {
                break;
            }
            ensure!(after < rev, "catalog revision went backwards");
            let changes = view.changes(after, rev, 64)?;
            let Some(last) = changes.last() else {
                anyhow::bail!("missing catalog revision")
            };
            // Old stamps may have aged out. Interrupted replays without a witness
            // will safely restart from zero. The latest revision always has one.
            let stamp = view.stamp(last.rev)?;
            ensure!(
                last.rev < rev || stamp.is_some(),
                "missing revision witness"
            );
            hits.posting_changes += self.bits.apply_stamped(&changes, stamp)? as u32;
            hits.full_text_changes += self.text.apply(&changes)?;
        }
        Ok(hits)
    }

    fn search(&self, q: Query, k: usize, hits: &mut CatalogHits) -> Result<()> {
        hits.ids = match q {
            Query::Similar(id) => self.bits.similar(id, k)?,
            Query::Sparse { slot, bits } => self.bits.overlap(slot, &bits, None, k)?,
            Query::Text {
                text,
                mode,
                projection,
            } => match mode.as_str() {
                "text" => self.text(&text, k)?,
                "image" | "hybrid" => {
                    let (ids, note) = self.image(&text, k, projection)?;
                    hits.notice = Some(note);
                    if mode == "hybrid" {
                        fuse(&[(&self.text(&text, k)?, 1.), (&ids, 1.)], k)
                    } else {
                        ids
                    }
                }
                _ => anyhow::bail!("invalid search mode"),
            },
        };
        Ok(())
    }
}

fn fuse(lists: &[(&[Id], f64)], k: usize) -> Vec<Id> {
    let mut scores = BTreeMap::<Id, f64>::new();
    for &(ids, weight) in lists {
        for (rank, &id) in ids.iter().enumerate() {
            *scores.entry(id).or_default() += weight / (61. + rank as f64);
        }
    }
    let mut results: Vec<_> = scores.into_iter().collect();
    results.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    results.into_iter().take(k).map(|e| e.0).collect()
}
