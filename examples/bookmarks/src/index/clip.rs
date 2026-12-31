//! Optional CPU-only Xenova/clip-vit-base-patch32, pinned offline. No runtime downloads.
use super::features::{MAGNITUDE, SEMANTIC};
use anyhow::{Context, Result, ensure};
use image::{DynamicImage, imageops::FilterType};
use ort::{session::Session, value::Tensor};
use roaring::RoaringBitmap;
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};
use tokenizers::Tokenizer;

const TOKENIZER: (&str, &str) = (
    "tokenizer.json",
    "f7f3b7af117d467b58374797691a6438d3e6b9e9cef800dfd5dced7f697a90cd",
);
const VISION: (&str, &str) = (
    "vision_model_quantized.onnx",
    "583fd1110a514667812fee7d684952aaf82a99b959760c8d7dca7e0ab9839299",
);
const TEXT: (&str, &str) = (
    "text_model_quantized.onnx",
    "73baab855d406190da9faa498cfedf65f15cf309f4cc7385b7b032e6d08e5c3a",
);

fn folder() -> Option<PathBuf> {
    env::var_os("BOOKMARK_CLIP_DIR").map(PathBuf::from)
}

fn verified(root: &Path, (name, digest): (&str, &str)) -> Result<Vec<u8>> {
    ensure!(root.is_absolute(), "BOOKMARK_CLIP_DIR 应为绝对路径");
    let file = root.join(name);
    let size = fs::metadata(&file)
        .with_context(|| format!("缺少本机文件 {name}"))?
        .len();
    ensure!(size <= 100_000_000, "模型文件大小异常");
    let bytes = fs::read(file)?;
    ensure!(
        format!("{:x}", Sha256::digest(&bytes)) == digest,
        "{name} 校验失败"
    );
    Ok(bytes)
}

fn init_runtime() -> Result<()> {
    static RUNTIME: OnceLock<Result<(), String>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            let Some(path) = env::var_os("ORT_DYLIB_PATH").map(PathBuf::from) else {
                return Err("缺少 ORT_DYLIB_PATH".into());
            };
            if !path.is_absolute() || !path.is_file() {
                return Err("请指定本机 ONNX Runtime 动态库绝对路径".into());
            }
            ort::init_from(path)
                .map(|b| {
                    b.commit();
                })
                .map_err(|e| e.to_string())
        })
        .clone()
        .map_err(anyhow::Error::msg)
}

fn load(path: &Path, asset: (&str, &str)) -> Result<Session> {
    let bytes = verified(path, asset)?;
    init_runtime()?;
    Ok(Session::builder()?
        .with_intra_threads(2)
        .map_err(|e| anyhow::anyhow!("{e}"))?
        .commit_from_memory(&bytes)?)
}

pub(super) struct TextEncoder {
    tokenizer: Tokenizer,
    session: Session,
}

impl TextEncoder {
    pub fn open() -> Result<Option<Self>> {
        let Some(root) = folder() else {
            return Ok(None);
        };
        let tokenizer = Tokenizer::from_bytes(verified(&root, TOKENIZER)?)
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        Ok(Some(Self {
            tokenizer,
            session: load(&root, TEXT)?,
        }))
    }
    pub fn encode(&mut self, text: &str) -> Result<RoaringBitmap> {
        let tokens = self
            .tokenizer
            .encode(text, true)
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut ids: Vec<i64> = tokens
            .get_ids()
            .iter()
            .map(|id| i64::from(*id))
            .take(77)
            .collect();
        if ids.len() == 77 {
            ids[76] = 49407;
        }
        let outputs = self
            .session
            .run(ort::inputs!["input_ids"=>Tensor::from_array(([1,ids.len()],ids))?])?;
        let (_, v) = outputs["text_embeds"].try_extract_tensor::<f32>()?;
        project(v)
    }
}

pub(super) fn image(image: &DynamicImage) -> Result<Option<RoaringBitmap>> {
    let Some(root) = folder() else {
        return Ok(None);
    };
    // A single central square discards most of a long page. Sample up to three bands.
    let (w, h) = (image.width(), image.height());
    let side = w.min(h);
    let gap = w.max(h) - side;
    let positions = if gap > side / 3 {
        vec![0, gap / 2, gap]
    } else {
        vec![gap / 2]
    };
    let mut session = load(&root, VISION)?;
    let mut pooled = [0f32; 512];
    for offset in positions {
        let crop = image.crop_imm(
            if w > h { offset } else { 0 },
            if h > w { offset } else { 0 },
            side,
            side,
        );
        let frame = crop
            .resize_exact(224, 224, FilterType::CatmullRom)
            .to_rgb8();
        let mut buffer = vec![0f32; 224 * 224 * 3];
        for (n, p) in frame.pixels().enumerate() {
            for c in 0..3 {
                buffer[c * 224 * 224 + n] = (p[c] as f32 / 255.
                    - [0.48145466, 0.4578275, 0.40821073][c])
                    / [0.26862954, 0.2613026, 0.2757771][c];
            }
        }
        let input = Tensor::from_array(([1, 3, 224, 224], buffer))?;
        let outputs = session.run(ort::inputs!["pixel_values"=>input])?;
        let (_, v) = outputs["image_embeds"].try_extract_tensor::<f32>()?;
        let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        ensure!(v.len() == 512 && norm > 0., "无效的图像向量");
        for (to, x) in pooled.iter_mut().zip(v) {
            *to += x / norm;
        }
    }
    Ok(Some(project(&pooled)?))
}

// Deterministic signed sparse projections and winner-take-all sparsification.
// A change in weights, crop policy or projection requires a new feature version.
fn project(v: &[f32]) -> Result<RoaringBitmap> {
    ensure!(
        v.len() == 512 && v.iter().all(|x| x.is_finite()),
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
    #[ignore = "requires pinned local model files and ONNX Runtime"]
    fn real_shared_projection() -> Result<()> {
        let mut encoder = TextEncoder::open()?.context("请设置 BOOKMARK_CLIP_DIR")?;
        let query = encoder.encode("a black and white checkerboard pattern")?;
        let other = encoder.encode("a solid red background")?;
        let board = DynamicImage::ImageRgb8(image::RgbImage::from_fn(224, 224, |x, y| {
            image::Rgb([if (x / 28 + y / 28) % 2 == 0 { 0 } else { 255 }; 3])
        }));
        let red = DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
            224,
            224,
            image::Rgb([245, 0, 0]),
        ));
        let a = image(&board)?.unwrap();
        let b = image(&red)?.unwrap();
        let overlap = |q: &RoaringBitmap, d: &RoaringBitmap| (q & d).range(..MAGNITUDE).count();
        let counts = (
            overlap(&query, &a),
            overlap(&query, &b),
            overlap(&other, &a),
            overlap(&other, &b),
        );
        eprintln!("query × pixels overlap {counts:?}");
        assert_eq!(a.len(), 192 + 512);
        assert!(counts.0 > 0 && counts.3 > 0);
        let scores = (
            cosine(&query, &a),
            cosine(&query, &b),
            cosine(&other, &a),
            cosine(&other, &b),
        );
        eprintln!("reranked {scores:?}");
        assert!(scores.0 > scores.1);
        // CLIP alone did NOT distinguish solid red reliably. The image channel
        // must use the measurable color predicate for this exact same input.
        let red_query = super::super::features::visual_query("a solid red background").0;
        assert!(!red_query.is_empty());
        assert!(red_query.is_subset(&super::super::features::pixels(&red)));
        assert!(red_query.is_disjoint(&super::super::features::pixels(&board)));
        Ok(())
    }
}
