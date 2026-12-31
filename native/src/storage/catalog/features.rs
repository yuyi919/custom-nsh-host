//! Disjoint bit ranges: lexical sketch, interpretable visual concepts, optional CLIP.
use super::terms::tokenize;
use anyhow::{Result, ensure};
use image::{DynamicImage, ImageFormat, imageops::FilterType};
use roaring::RoaringBitmap;
use std::{collections::BTreeSet, io::Cursor};

const VISUAL: u32 = 1 << 20;
pub(super) const SEMANTIC: u32 = 2 << 20;
pub(super) const MAGNITUDE: u32 = SEMANTIC + 8192;

// Three independent slots per word. Bound the cold sketch to 256 distinct tokens;
// exact word recall still comes from the full in-memory BM25 document.
pub(super) fn signatures(text: &str, query: bool) -> impl Iterator<Item = [u32; 3]> {
    let mut sample = BTreeSet::new();
    tokenize(text, query, |word| {
        let hash = blake3::hash(word.as_bytes());
        let bytes = hash.as_bytes();
        sample.insert(u64::from_le_bytes(bytes[..8].try_into().unwrap()));
        if sample.len() > 256 {
            sample.pop_last();
        }
    });
    sample.into_iter().map(|key| {
        std::array::from_fn(|i| ((i as u32) << 16) | ((key >> (16 * i)) as u32 & 0xffff))
    })
}

pub(super) fn lexical(text: &str, query: bool) -> RoaringBitmap {
    signatures(text, query).flatten().collect()
}

pub(super) fn encode(bits: &RoaringBitmap) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(bits.serialized_size());
    bits.serialize_into(&mut out)?;
    Ok(out)
}
pub(super) fn decode(bytes: &[u8]) -> Result<RoaringBitmap> {
    if bytes.is_empty() {
        return Ok(RoaringBitmap::new());
    }
    Ok(RoaringBitmap::deserialize_from(bytes)?)
}

pub(super) struct Visual {
    pub width: u32,
    pub height: u32,
    pub thumbnail: Vec<u8>,
    pub image: Vec<u8>,
}

pub(super) fn derive(webp: &[u8]) -> Result<Visual> {
    let (w, h) =
        image::ImageReader::with_format(Cursor::new(webp), ImageFormat::WebP).into_dimensions()?;
    ensure!(
        w > 0 && h > 0 && u64::from(w) * u64::from(h) <= 24_100_000,
        "截图尺寸无效"
    );
    let picture = image::load_from_memory_with_format(webp, ImageFormat::WebP)?;
    let mut thumbnail = Cursor::new(Vec::new());
    picture
        .thumbnail(96, 80)
        .to_rgb8()
        .write_to(&mut thumbnail, ImageFormat::Png)?;
    let bytes = thumbnail.into_inner();
    ensure!(bytes.len() <= 32768, "缩略图超过 32 KiB");
    let image = encode(&pixels(&picture))?;
    Ok(Visual {
        width: w,
        height: h,
        thumbnail: bytes,
        image,
    })
}

const COLORS: &[&str] = &[
    "黑 black",
    "白 white",
    "灰 gray grey",
    "红 red",
    "橙 橘 orange",
    "黄 金 yellow gold",
    "绿 green",
    "青 cyan teal turquoise",
    "蓝 blue",
    "紫 purple violet",
    "粉 pink magenta",
    "棕 褐 brown",
];
const REGIONS: &[&str] = &[
    "",
    "上方 顶部 上部 上半 top header",
    "下方 底部 下部 下半 bottom footer",
    "左侧 左边 左半 left",
    "右侧 右边 右半 right",
    "中央 中间 中心 center centre",
];
const TONES: &[&str] = &[
    "深色 暗色 夜间 黑暗 暗调 dark night",
    "浅色 明亮 亮色 浅底 light bright",
    "鲜艳 高饱和 彩色 vivid colorful colourful",
    "灰度 素色 低饱和 monochrome muted grayscale",
    "高对比 contrast",
    "长图 长页 tall portrait",
    "横版 宽屏 横图 landscape wide",
];
const TONE: u32 = VISUAL + 256;

fn color([r, g, b]: [u8; 3]) -> usize {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let hi = r.max(g).max(b);
    let lo = r.min(g).min(b);
    let delta = hi - lo;
    if hi < 50. {
        return 0;
    }
    if delta < hi * 0.14 {
        return if lo > 214. { 1 } else { 2 };
    }
    let hue = 60.
        * if hi == r {
            ((g - b) / delta).rem_euclid(6.)
        } else if hi == g {
            (b - r) / delta + 2.
        } else {
            (r - g) / delta + 4.
        };
    if !(14. ..348.).contains(&hue) {
        if g > 110. && b > 115. && r > 195. {
            10
        } else {
            3
        }
    } else if hue < 42. {
        if hi < 173. { 11 } else { 4 }
    } else if hue < 69. {
        5
    } else if hue < 159. {
        6
    } else if hue < 194. {
        7
    } else if hue < 255. {
        8
    } else if hue < 294. {
        9
    } else {
        10
    }
}

pub(super) fn pixels(photo: &DynamicImage) -> RoaringBitmap {
    const N: u32 = 72;
    let sample = photo.resize_exact(N, N, FilterType::Triangle).to_rgb8();
    let mut counts = [[0usize; 12]; 6];
    let mut area = [0usize; 6];
    let (mut brightness, mut colored, mut dark, mut light) = (0u32, 0u32, 0u32, 0u32);
    for (x, y, p) in sample.enumerate_pixels() {
        let class = color(p.0);
        let [r, g, b] = p.0.map(u32::from);
        let l = (r * 2126 + g * 7152 + b * 722) / 10000;
        brightness += l;
        colored += u32::from(class >= 3);
        dark += u32::from(l < 65);
        light += u32::from(l > 190);
        let regions = [
            true,
            y < N / 3,
            y >= N * 2 / 3,
            x < N / 3,
            x >= N * 2 / 3,
            (N / 3..N * 2 / 3).contains(&x) && (N / 3..N * 2 / 3).contains(&y),
        ];
        for (i, yes) in regions.iter().enumerate() {
            if *yes {
                counts[i][class] += 1;
                area[i] += 1;
            }
        }
    }
    let mut bits = RoaringBitmap::new();
    for (region, classes) in counts.iter().enumerate() {
        for (i, &n) in classes.iter().enumerate() {
            let minimum = if region == 0 { 5 } else { 22 };
            if n * 100 >= area[region] * minimum {
                bits.insert(VISUAL + region as u32 * 32 + i as u32);
            }
        }
    }
    let n = N * N;
    for (i, yes) in [
        brightness / n < 88,
        brightness / n > 185,
        colored * 100 >= n * 40,
        colored * 100 < n * 6,
        dark > n / 6 && light > n / 6,
        photo.height() * 3 >= photo.width() * 4,
        photo.width() * 3 >= photo.height() * 4,
    ]
    .into_iter()
    .enumerate()
    {
        if yes {
            bits.insert(TONE + i as u32);
        }
    }
    bits
}

// Recognize bounded English words and explicit Chinese color names. A bare
// single character inside 金融, 青春 or 红楼梦 is not a color constraint.
fn alias_at(text: &str, at: usize, names: &[&str]) -> Option<(usize, usize)> {
    let tail = &text[at..];
    let before = text[..at].chars().next_back();
    for (index, row) in names.iter().enumerate() {
        for word in row.split_whitespace() {
            let Some(after) = tail.strip_prefix(word) else {
                continue;
            };
            let next = after.chars().next();
            if word.is_ascii() {
                if before.is_some_and(|c| c.is_ascii_alphabetic())
                    || next.is_some_and(|c| c.is_ascii_alphabetic())
                {
                    continue;
                }
            } else if word.chars().count() == 1 {
                if after.starts_with('色') {
                    return Some((index, word.len() + '色'.len_utf8()));
                }
                if !after.starts_with('底')
                    && !after.starts_with("背景")
                    && (before.is_some_and(char::is_alphanumeric)
                        || next.is_some_and(char::is_alphanumeric))
                {
                    continue;
                }
            }
            return Some((index, word.len()));
        }
    }
    None
}

/// Return hard pixel constraints and whether there is an additional description.
/// Bind each color to its own region. Support both "top red" and "red top".
pub(super) fn visual_query(query: &str) -> (RoaringBitmap, bool) {
    let text = query.to_lowercase();
    let mut bits = RoaringBitmap::new();
    let mut regions = Vec::new();
    let mut colors = Vec::new();
    let mut description = false;
    let mut at = 0;
    while at < text.len() {
        if let Some((i, len)) = alias_at(&text, at, TONES) {
            bits.insert(TONE + i as u32);
            at += len;
        } else if let Some((i, len)) = alias_at(&text, at, REGIONS) {
            regions.push((at, i));
            at += len;
        } else if let Some((i, len)) = alias_at(&text, at, COLORS) {
            colors.push((at, i));
            at += len;
        } else {
            let c = text[at..].chars().next().unwrap();
            description |= c.is_alphanumeric();
            at += c.len_utf8();
        }
    }
    let suffix = colors
        .first()
        .zip(regions.first())
        .is_some_and(|(a, b)| a.0 < b.0);
    for (position, class) in colors {
        let region = if suffix {
            regions.iter().find(|(offset, _)| *offset > position)
        } else {
            regions.iter().rev().find(|(offset, _)| *offset < position)
        }
        .map_or(0, |(_, region)| *region);
        bits.insert(VISUAL + region as u32 * 32 + class as u32);
    }
    (bits, description)
}

// Deterministic signed sparse projections and winner-take-all sparsification.
// A change in weights, crop policy or projection requires a new feature version.
pub(super) fn project(v: &[f32]) -> Result<RoaringBitmap> {
    ensure!(
        v.len() == 512 && v.iter().all(|x| x.is_finite() && x.abs() <= 1e6),
        "无效的语义向量"
    );
    let mut seed = 0xb7e15163u32;
    let mut scores = Vec::with_capacity(8192);
    for i in 0..8192u32 {
        let mut score = 0.;
        for _ in 0..32 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let x = v[(seed as usize) & 511];
            score += if seed & 512 != 0 { x } else { -x };
        }
        scores.push((score, i));
    }
    scores.select_nth_unstable_by(192, |a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut bits: RoaringBitmap = scores[..192].iter().map(|p| SEMANTIC + p.1).collect();
    // Keep signed one-of-256 magnitude bins in the forward code ONLY. Inverting
    // these near-unique values wastes space and makes adjacent bins unrelated.
    let peak = v.iter().map(|x| x.abs()).fold(0f32, f32::max);
    ensure!(peak > 0., "空语义向量");
    for (d, &value) in v.iter().enumerate() {
        let signed = (value * 127. / peak).round() as i32;
        bits.insert(MAGNITUDE + d as u32 * 256 + (signed + 128) as u32);
    }
    Ok(bits)
}

pub(super) fn cosine(a: &RoaringBitmap, b: &RoaringBitmap) -> f32 {
    let mut left = [0i32; 512];
    let bins = |x: u32| ((x / 256) as usize, (x % 256) as i32 - 128);
    let (mut dot, mut aa, mut bb) = (0, 0, 0);
    for bit in a.range(MAGNITUDE..MAGNITUDE + 512 * 256) {
        let (i, q) = bins(bit - MAGNITUDE);
        left[i] = q;
        aa += q * q;
    }
    for bit in b.range(MAGNITUDE..MAGNITUDE + 512 * 256) {
        let (i, d) = bins(bit - MAGNITUDE);
        dot += left[i] * d;
        bb += d * d;
    }
    dot as f32 / ((aa as f32) * (bb as f32)).sqrt().max(1.)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visual_queries_come_from_pixels_only() {
        let photo = DynamicImage::ImageRgb8(image::RgbImage::from_fn(120, 150, |_, y| {
            if y < 75 {
                image::Rgb([255, 0, 0])
            } else {
                image::Rgb([0, 0, 255])
            }
        }));
        let bits = pixels(&photo);
        for good in [
            "红色",
            "red",
            "上方红色",
            "BLUE bottom",
            "蓝色",
            "彩色",
            "顶部红色底部蓝色",
            "red top blue bottom",
        ] {
            let query = visual_query(good).0;
            assert!(!query.is_empty() && query.is_subset(&bits), "{good}");
        }
        for bad in ["绿色", "顶部蓝色", "bottom red", "credit", "不存在的描述"] {
            assert!(bits.is_disjoint(&visual_query(bad).0), "{bad}");
        }
        for phrase in ["金融", "青春", "红楼梦", "credit", "blueberry"] {
            let (q, more) = visual_query(phrase);
            assert!(q.is_empty() && more, "{phrase}");
        }
        assert_eq!(visual_query("灰度").0.len(), 1);
        assert_eq!(visual_query("黑暗").0.len(), 1);
        assert!(!visual_query("顶部红色").1);
        assert!(visual_query("a red train").1);
        assert!(lexical("red 顶部蓝色", true).is_disjoint(&bits));
    }

    #[test]
    fn small_version_independent_roaring_roundtrip() -> Result<()> {
        let tokens = (0..3000)
            .map(|i| format!("term{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        let bits = lexical(&tokens, false);
        assert!(bits.len() <= 768);
        assert_eq!(bits, decode(&encode(&bits)?)?);
        Ok(())
    }
}
