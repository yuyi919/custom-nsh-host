#[cfg(feature = "clip")]
mod clip;
pub(crate) mod features;
mod fulltext;
mod postings;
mod service;
mod terms;

use crate::{
    catalog::{CatalogStore, Revision},
    model::Id,
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
pub(crate) use service::{Service, spawn};
use std::{collections::BTreeMap, path::Path, sync::Mutex};

#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Mode {
    #[default]
    Text,
    Image,
    Hybrid,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Query {
    pub text: String,
    #[serde(default)]
    pub mode: Mode,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Update {
    rev: Revision,
    full_text_changes: usize,
    posting_changes: usize,
}

#[derive(Serialize, Default)]
struct Ranking {
    ids: Vec<Id>,
    notice: Option<String>,
}

#[derive(Serialize)]
struct Results {
    #[serde(flatten)]
    ranking: Ranking,
    update: Update,
}

/// A disk or ANN backend implements this contract. No UI or library DTO
/// contains a Tantivy, LMDB, ONNX or Roaring handle.
trait SearchIndex {
    fn catch_up(&mut self, store: &dyn CatalogStore, gate: &Mutex<()>) -> Result<Update>;
    fn search(&mut self, query: &Query, limit: usize) -> Result<Ranking>;
}

struct LocalIndex {
    text: fulltext::FullText,
    bits: postings::Postings,
    #[cfg(feature = "clip")]
    encoder: Option<clip::TextEncoder>,
}

impl LocalIndex {
    fn open(root: &Path, store: &dyn CatalogStore) -> Result<Self> {
        let view = store.snapshot()?;
        let watermark = view.watermark()?;
        let mut bits = postings::Postings::open(root, &watermark)?;
        if !bits.matches_history(view.as_ref())? {
            drop(bits);
            postings::Postings::clear(root)?;
            bits = postings::Postings::open(root, &watermark)?;
        }
        Ok(Self {
            bits,
            text: fulltext::FullText::empty()?,
            #[cfg(feature = "clip")]
            encoder: None,
        })
    }

    fn text(&self, q: &str, k: usize) -> Result<Vec<Id>> {
        let exact = self.text.rank(q, k * 2)?;
        // A sparse sketch can collide. Only boost candidates supported by real terms.
        let mut near = self.bits.lexical(q, k)?;
        near.retain(|id| exact.contains(id));
        Ok(fuse(&[(&exact, 1.), (&near, 0.35)], k))
    }

    fn image(&mut self, q: &str, k: usize) -> Result<Ranking> {
        let (words, description) = features::visual_query(q);
        let filter = if words.is_empty() {
            None
        } else {
            Some(self.bits.matches_all(&words)?)
        };
        let fallback = match &filter {
            Some(ids) => Ranking {
                ids: ids.iter().take(k).collect(),
                notice: Some(
                    if description {
                        "仅按可识别的颜色、明暗或布局筛选，其余描述未参与排序。"
                    } else {
                        "按截图的颜色、明暗或布局筛选"
                    }
                    .into(),
                ),
            },
            None => Ranking {
                notice: Some("未启用语义模型。可用“红色”“顶部蓝色”“深色”或“长图”等视觉词。".into()),
                ..Default::default()
            },
        };
        if !description || filter.as_ref().is_some_and(|ids| ids.is_empty()) {
            return Ok(fallback);
        }
        #[cfg(feature = "clip")]
        let fallback = {
            let mut fallback = fallback;
            let encoding = (|| -> Result<_> {
                if self.encoder.is_none() {
                    self.encoder = clip::TextEncoder::open()?;
                }
                self.encoder
                    .as_mut()
                    .map(|model| model.encode(q))
                    .transpose()
            })();
            match encoding {
                Ok(Some(query)) => {
                    let ids = self.bits.semantic(&query, filter.as_ref(), k)?;
                    if !ids.is_empty() {
                        let note = if filter.is_some() {
                            "已按画面属性筛选，再用本地 CLIP 排序"
                        } else {
                            "本地 CLIP 语义相似度排序"
                        };
                        return Ok(Ranking {
                            ids,
                            notice: Some(note.into()),
                        });
                    }
                    fallback.notice = Some(
                        "暂无语义结果，仅保留可识别的画面匹配。可用「重新清洗」补算特征。".into(),
                    );
                }
                Ok(None) => {}
                Err(e) => fallback.notice = Some(format!("模型未就绪，视觉词仍可用。{e}")),
            }
            fallback
        };
        Ok(fallback)
    }
}

impl SearchIndex for LocalIndex {
    fn catch_up(&mut self, store: &dyn CatalogStore, gate: &Mutex<()>) -> Result<Update> {
        let view = store.snapshot()?;
        let rev = view.watermark()?.rev;
        let mut update = Update {
            rev,
            ..Default::default()
        };
        // The RAM index starts from 0 on every warm-up. The persisted index may
        // already include most changes. Coalesced tombstones advance both cursors.
        loop {
            let after = self.text.rev.min(self.bits.rev);
            if after == rev {
                break;
            }
            ensure!(after < rev, "目录水位早于派生索引");
            let changes = view.changes(after, rev, 64)?;
            ensure!(!changes.is_empty(), "目录变更序列中断");
            let stamp = view.stamp(changes.last().unwrap().rev)?;
            // The SQLite WAL view remains stable while writers interleave between batches.
            let _hold = gate.lock().map_err(|_| anyhow::anyhow!("写入线程异常"))?;
            update.posting_changes += self.bits.apply_stamped(&changes, stamp)?;
            update.full_text_changes += self.text.apply(&changes)?;
        }
        Ok(update)
    }

    fn search(&mut self, q: &Query, k: usize) -> Result<Ranking> {
        match q.mode {
            Mode::Text => Ok(Ranking {
                ids: self.text(&q.text, k)?,
                notice: None,
            }),
            Mode::Image => self.image(&q.text, k),
            Mode::Hybrid => {
                let mut visual = self.image(&q.text, k)?;
                let text = self.text(&q.text, k)?;
                visual.ids = fuse(&[(&text, 1.), (&visual.ids, 1.)], k);
                Ok(visual)
            }
        }
    }
}

fn fuse(lists: &[(&[Id], f64)], k: usize) -> Vec<Id> {
    // RRF: modality-specific scores need not share a scale.
    let mut totals = BTreeMap::<Id, f64>::new();
    for &(ids, weight) in lists {
        for (rank, &id) in ids.iter().enumerate() {
            *totals.entry(id).or_default() += weight / (60. + (rank + 1) as f64);
        }
    }
    let mut entries: Vec<_> = totals.into_iter().collect();
    entries.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    entries.into_iter().take(k).map(|(id, _)| id).collect()
}

#[test]
fn reciprocal_rank_rewards_cross_channel_matches() {
    assert_eq!(fuse(&[(&[3, 2], 1.), (&[1, 2], 1.)], 3), [2, 1, 3]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        catalog::CatalogWriter,
        model::Photo,
        store::{Writer, tests::sample},
    };
    use image::{ImageFormat, Rgb, RgbImage};
    use std::io::Cursor;

    fn insert(writer: &mut Writer, body: &str, color: Option<[u8; 3]>) -> Result<Id> {
        insert_pixels(
            writer,
            body,
            color.map(|pixel| RgbImage::from_pixel(120, 240, Rgb(pixel))),
        )
    }

    fn insert_pixels(writer: &mut Writer, body: &str, photo: Option<RgbImage>) -> Result<Id> {
        let (input, mut snap) = sample(body);
        if let Some(picture) = photo {
            let mut webp = Cursor::new(vec![]);
            picture.write_to(&mut webp, ImageFormat::WebP)?;
            snap.photo = Some(Photo {
                bytes: webp.into_inner(),
                width: picture.width(),
                height: picture.height(),
            });
        }
        let id = writer.save(&input, snap)?;
        writer.clean(id)?;
        if let Some(bytes) = writer.picture(id)? {
            let visual = features::derive(&bytes)?;
            assert!(visual.thumbnail.len() <= 32768);
            assert!(image::load_from_memory(&visual.thumbnail)?.height() <= 80);
            writer.save_visual(id, &visual)?;
        }
        Ok(id)
    }

    #[cfg(feature = "clip")]
    #[test]
    #[ignore = "requires pinned local model files and ONNX Runtime"]
    fn real_shared_projection_through_catalog_and_search() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut writer = Writer::open(root.path())?;
        let red = insert(&mut writer, "<p>same</p>", Some([245, 0, 0]))?;
        let board = insert_pixels(
            &mut writer,
            "<p>same</p>",
            Some(RgbImage::from_fn(224, 224, |x, y| {
                Rgb([if (x / 28 + y / 28) % 2 == 0 { 0 } else { 255 }; 3])
            })),
        )?;
        let text = insert(&mut writer, "<p>a checkerboard pattern</p>", None)?;
        let rd = writer.reader()?;
        let mut engine = LocalIndex::open(root.path(), &rd)?;
        assert_eq!(engine.catch_up(&rd, &Mutex::new(()))?.posting_changes, 3);
        let phrase = "a checkerboard pattern";
        assert!(features::visual_query(phrase).0.is_empty());
        let found = engine.search(
            &Query {
                mode: Mode::Image,
                text: phrase.into(),
            },
            10,
        )?;
        eprintln!("visual results {:?} for {phrase}", found.ids);
        assert!(found.notice.unwrap().contains("CLIP"));
        assert_eq!(found.ids.first(), Some(&board));
        assert!(!found.ids.contains(&text));
        assert_eq!(engine.image("a solid red background", 10)?.ids, [red]);
        assert_eq!(
            engine
                .image("a black and white checkerboard pattern", 10)?
                .ids,
            [board]
        );
        assert_eq!(engine.text(phrase, 10)?, [text]);
        let mixed = engine.search(
            &Query {
                mode: Mode::Hybrid,
                text: phrase.into(),
            },
            10,
        )?;
        assert!(mixed.ids.contains(&board) && mixed.ids.contains(&text));
        Ok(())
    }

    #[test]
    fn a_fork_of_the_same_backup_cannot_reuse_stale_postings() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().join("shared");
        let db = root.join("library.sqlite");
        drop(Writer::open(&root)?);
        let backup = tmp.path().join("clean.sqlite");
        std::fs::copy(&db, &backup)?;
        let mut last = None;
        for (index, color) in [[245, 0, 0], [0, 0, 245]].into_iter().enumerate() {
            if index != 0 {
                std::fs::copy(&backup, &db)?;
            }
            let mut w = Writer::open(&root)?;
            let id = insert(&mut w, "<p>same</p>", Some(color))?;
            let rd = w.reader()?;
            let point = rd.snapshot()?.watermark()?;
            if let Some(previous) = last {
                assert_eq!(previous, point);
            }
            last = Some(point);
            let mut engine = LocalIndex::open(&root, &rd)?;
            assert_eq!(engine.catch_up(&rd, &Mutex::new(()))?.posting_changes, 1);
            let actual = engine.image("red", 5)?.ids;
            assert_eq!(actual, if index == 0 { vec![id] } else { vec![] });
        }
        Ok(())
    }

    #[test]
    fn only_pixel_evidence_in_image_mode_and_incremental_cold_open() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut writer = Writer::open(root.path())?;
        let red = insert(&mut writer, "<p>Rust 仓库</p>", Some([247, 0, 0]))?;
        let blue = insert(&mut writer, "<p>Rust 仓库</p>", Some([0, 0, 247]))?;
        let both = insert(&mut writer, "<p>红色 样本</p>", Some([247, 0, 0]))?;
        let text = insert(&mut writer, "<p>红色 样本</p>", None)?;
        assert!(!root.path().join("derived-postings").exists());
        let rd = writer.reader()?;
        let mut index = LocalIndex::open(root.path(), &rd)?;
        let initial = index.catch_up(&rd, &Mutex::new(()))?;
        assert_eq!((initial.posting_changes, initial.full_text_changes), (4, 4));
        let rank = |ix: &mut LocalIndex, mode, text: &str| -> Result<Vec<u32>> {
            Ok(ix
                .search(
                    &Query {
                        mode,
                        text: text.into(),
                    },
                    20,
                )?
                .ids)
        };
        assert_eq!(rank(&mut index, Mode::Image, "红色")?, [red, both]);
        assert_eq!(rank(&mut index, Mode::Image, "blue")?, [blue]);
        assert_eq!(rank(&mut index, Mode::Text, "红色")?, [both, text]);
        let mixed = rank(&mut index, Mode::Hybrid, "红色")?;
        assert_eq!(mixed[0], both);
        assert!(mixed.contains(&red) && mixed.contains(&text) && !mixed.contains(&blue));
        assert_eq!(index.catch_up(&rd, &Mutex::new(()))?.posting_changes, 0);
        drop(index);
        writer.remove(red)?;
        writer.retag(blue, vec!["update/test".into()])?;
        let mut index = LocalIndex::open(root.path(), &rd)?;
        let incremental = index.catch_up(&rd, &Mutex::new(()))?;
        assert_eq!(incremental.posting_changes, 2);
        assert_eq!(incremental.full_text_changes, 4);
        assert_eq!(rank(&mut index, Mode::Image, "红色")?, [both]);
        assert_eq!(rank(&mut index, Mode::Text, "update")?, [blue]);
        drop(index);
        postings::Postings::clear(root.path())?;
        let mut index = LocalIndex::open(root.path(), &rd)?;
        assert_eq!(index.catch_up(&rd, &Mutex::new(()))?.posting_changes, 4);
        assert_eq!(rank(&mut index, Mode::Image, "红色")?, [both]);
        assert_eq!(rd.list()?.0.len(), 3);
        Ok(())
    }
}
