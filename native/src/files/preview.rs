//! Bounded, read-only previews. No external programs, remote resources or extraction.
use super::*;
use base64::prelude::*;
use image::{ImageDecoder, ImageFormat, ImageReader, metadata::Orientation};
use std::io::{Cursor, Read};

const TEXT: usize = 32 * 1024;
const IMAGE: u64 = 16 * 1024 * 1024;
const IMAGE_EDGE: u32 = 8192;
const PIXELS: u64 = 16_000_000;

#[derive(Default, Debug, Clone, PartialEq, JsObject)]
pub struct FilePreview {
    pub kind: String,
    pub format: String,
    pub text: String,
    pub thumbnail: String,
    pub width: u32,
    pub height: u32,
    pub bytes: f64,
    pub truncated: bool,
}

fn dimensions(w: u32, h: u32) -> Result<(), String> {
    if w == 0 || h == 0 || w > IMAGE_EDGE || h > IMAGE_EDGE || u64::from(w) * u64::from(h) > PIXELS
    {
        return Err("Preview: image exceeds 8192 per edge or 16 megapixels".into());
    }
    Ok(())
}

fn image_preview(data: &[u8], format: ImageFormat, result: &mut FilePreview) -> Result<(), String> {
    let mut reader = ImageReader::with_format(Cursor::new(data), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(IMAGE_EDGE);
    limits.max_image_height = Some(IMAGE_EDGE);
    limits.max_alloc = Some(96 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader
        .into_decoder()
        .map_err(|_| "Preview: damaged or oversized image header")?;
    let (mut width, mut height) = decoder.dimensions();
    dimensions(width, height)?;
    if decoder.total_bytes() > 96 * 1024 * 1024 {
        return Err("Preview: image exceeds 96 MiB decoded".into());
    }
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let bitmap = image::DynamicImage::from_decoder(decoder)
        .map_err(|_| "Preview: corrupt or oversized image")?;
    let rotate = matches!(
        orientation,
        Orientation::Rotate90
            | Orientation::Rotate270
            | Orientation::Rotate90FlipH
            | Orientation::Rotate270FlipH
    );
    let mut thumbnail = if rotate {
        let small = bitmap.thumbnail(width.min(248), height.min(420));
        std::mem::swap(&mut width, &mut height);
        small
    } else {
        bitmap.thumbnail(width.min(420), height.min(248))
    };
    thumbnail.apply_orientation(orientation);
    let mut png = Cursor::new(Vec::new());
    thumbnail
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|_| "Preview: thumbnail failed")?;
    result.kind = "image".into();
    result.format = format!("{format:?}");
    result.width = width;
    result.height = height;
    result.thumbnail = format!(
        "data:image/png;base64,{}",
        BASE64_STANDARD.encode(png.get_ref())
    );
    Ok(())
}

fn text_prefix(data: &[u8], truncated: bool) -> Result<&str, String> {
    let text = match std::str::from_utf8(data) {
        Ok(text) => text,
        Err(err) if truncated && err.error_len().is_none() => {
            std::str::from_utf8(&data[..err.valid_up_to()]).map_err(|_| "Preview: invalid UTF-8")?
        }
        Err(_) => return Err("Preview: unsupported encoding, UTF-8 required".into()),
    };
    if text.contains('\0') {
        return Err("Preview: binary content".into());
    }
    Ok(text.trim_start_matches('\u{feff}'))
}

fn table(text: &str, delimiter: u8, result: &mut FilePreview) -> Result<(), String> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());
    let mut rows = Vec::new();
    for (i, record) in reader.records().enumerate() {
        if i == 20 {
            result.truncated = true;
            break;
        }
        let record = record.map_err(|_| "Preview: invalid table data")?;
        result.truncated |= record.len() > 8;
        let mut values = Vec::new();
        for cell in record.iter().take(8) {
            result.truncated |= cell.chars().count() > 64;
            values.push(
                cell.chars()
                    .take(64)
                    .map(|c| if c.is_control() { ' ' } else { c })
                    .collect::<String>(),
            );
        }
        rows.push(values.join("  │  "));
    }
    result.kind = "table".into();
    result.text = rows.join("\n");
    Ok(())
}

fn zip_preview(file: std::fs::File, len: u64, result: &mut FilePreview) -> Result<(), String> {
    let archive = export::open_zip(file, len)?;
    result.kind = "archive".into();
    let mut lines = vec![format!("{} entries", archive.len())];
    for i in 0..archive.len().min(24) {
        let item = archive
            .by_index_data(i)
            .map_err(|_| "Preview: invalid ZIP index")?;
        let name = item.name().map_err(|_| "Preview: invalid member name")?;
        result.truncated |= name.chars().count() > 180;
        let name = name
            .chars()
            .take(180)
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect::<String>();
        lines.push(format!("{:>9} B    {}", item.size(), name));
    }
    result.truncated |= archive.len() > 24;
    result.text = lines.join("\n");
    Ok(())
}

pub(super) fn preview(scope: &Scope, path: &Path) -> Result<FilePreview, String> {
    let (path, file, len) = scope.regular(path)?;
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let mut result = FilePreview {
        kind: "text".into(),
        format: ext.to_ascii_uppercase(),
        bytes: len as f64,
        ..Default::default()
    };
    if matches!(
        ext.as_str(),
        "zip" | "docx" | "pptx" | "xlsx" | "epub" | "odt" | "ods"
    ) {
        zip_preview(file, len, &mut result)?;
        return Ok(result);
    }
    let mut data = Vec::new();
    let mut limited = file.take(IMAGE + 1);
    limited
        .by_ref()
        .take(TEXT as u64 + 1)
        .read_to_end(&mut data)
        .map_err(|_| "Preview: cannot read header")?;
    if let Ok(format) = image::guess_format(&data)
        && matches!(
            format,
            ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP | ImageFormat::Gif
        )
    {
        if len > IMAGE {
            return Err("Preview: image exceeds 16 MiB".into());
        }
        limited
            .read_to_end(&mut data)
            .map_err(|_| "Preview: cannot read image")?;
        if data.len() as u64 != len {
            return Err("Preview: image length changed".into());
        }
        image_preview(&data, format, &mut result)?;
        return Ok(result);
    }
    if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif") {
        return Err("Preview: invalid image".into());
    }
    if !matches!(
        ext.as_str(),
        "" | "txt"
            | "md"
            | "mdx"
            | "rst"
            | "log"
            | "toml"
            | "ini"
            | "xml"
            | "svg"
            | "html"
            | "css"
            | "js"
            | "jsx"
            | "mjs"
            | "ts"
            | "tsx"
            | "py"
            | "rs"
            | "mbt"
            | "go"
            | "c"
            | "cpp"
            | "h"
            | "java"
            | "json"
            | "jsonl"
            | "yaml"
            | "yml"
            | "csv"
            | "tsv"
            | "sh"
            | "sql"
            | "lock"
            | "obj"
    ) {
        return Err("Preview: unsupported file format".into());
    }
    result.truncated = data.len() > TEXT;
    data.truncate(TEXT);
    let text = text_prefix(&data, result.truncated)?;
    match ext.as_str() {
        "json" if !result.truncated => {
            // Preserve duplicate keys, number tokens and the original order.
            // Re-serializing a Value would silently normalize the document.
            serde_json::from_str::<serde_json::Value>(text).map_err(|_| "Preview: invalid JSON")?;
            result.kind = "json".into();
            result.text = text.to_owned();
        }
        "csv" | "tsv" => table(text, if ext == "csv" { b',' } else { b'\t' }, &mut result)?,
        "obj" => {
            let count = |name: &str| {
                text.lines()
                    .filter(|l| l.split_ascii_whitespace().next() == Some(name))
                    .count()
            };
            result.kind = "model".into();
            result.text = format!(
                "{} vertices   ·   {} faces\n\n{}",
                count("v"),
                count("f"),
                text
            );
        }
        _ => {
            result.text = text.to_string();
            if ext.is_empty() {
                result.format = "UTF-8".into();
            }
        }
    }
    if result.text.len() > TEXT {
        result.truncated = true;
        result.text.truncate(result.text.floor_char_boundary(TEXT));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn text_boundaries_and_structured_documents() {
        let temp = tempfile::tempdir().unwrap();
        let scope = grant(temp.path());
        let load = |name: &str, bytes: &[u8]| {
            let p = temp.path().join(name);
            fs::write(&p, bytes).unwrap();
            preview(&scope, &p)
        };
        let text = "a".repeat(TEXT - 1) + "汉字";
        let p = load("切分.md", text.as_bytes()).unwrap();
        assert!(p.truncated);
        assert_eq!(p.text.len(), TEXT - 1);
        let data = load("doc.json", br#"{"tag":[12345]}"#).unwrap();
        assert_eq!(data.kind, "json");
        assert_eq!(data.text, r#"{"tag":[12345]}"#);
        let raw = r#"{"a":1234567890123456789012345,"a":1.2300,"flag":true}"#;
        assert_eq!(load("numbers.json", raw.as_bytes()).unwrap().text, raw);
        assert!(load("bad.json", b"{").is_err());
        let table = load("table.csv", "序号,结果\r\n1,\"a,b\"\n".as_bytes()).unwrap();
        assert_eq!(table.text, "序号  │  结果\n1  │  a,b");
        assert!(
            load("table.tsv", "a\tb\n".repeat(30).as_bytes())
                .unwrap()
                .truncated
        );
        assert!(load("image.png", b"invalid header").is_err());
        assert!(load("data.zip", &[0; 1024]).is_err());
        assert!(load("x.mp3", b"not a supported format").is_err());
        assert!(load("bad.txt", &[0xff, 0xff]).is_err());
        assert!(load("bad.txt", b"contains\0nul").is_err());
        let obj = load("mesh.obj", b"v 0 1 2\nv 3 4 5\nv 6 7 8\nf 1 2 3").unwrap();
        assert!(obj.text.starts_with("3 vertices   ·   1 faces"));
        let saved = export::archive(
            &scope,
            &[display(&temp.path().join("doc.json")).unwrap()],
            "test.zip",
        )
        .unwrap();
        let archive = preview(&scope, Path::new(&saved)).unwrap();
        assert!(archive.text.contains("doc.json"));
        assert_eq!(archive.kind, "archive");
    }
    #[test]
    fn jpeg_orientation_is_reflected_in_preview() {
        let mut jpeg = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(90, 40)
            .write_to(&mut jpeg, ImageFormat::Jpeg)
            .unwrap();
        // APP1 marker, EXIF, little-endian TIFF, one orientation entry (6).
        let app1=b"\xff\xe1\x00\x22Exif\x00\x00II\x2a\x00\x08\x00\x00\x00\x01\x00\x12\x01\x03\x00\x01\x00\x00\x00\x06\x00\x00\x00\x00\x00\x00\x00";
        jpeg.get_mut().splice(2..2, app1.iter().copied());
        let mut out = FilePreview::default();
        image_preview(jpeg.get_ref(), ImageFormat::Jpeg, &mut out).unwrap();
        assert_eq!((out.width, out.height), (40, 90));
        let thumb = BASE64_STANDARD
            .decode(
                out.thumbnail
                    .strip_prefix("data:image/png;base64,")
                    .unwrap(),
            )
            .unwrap();
        let decoded = image::load_from_memory(&thumb).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (40, 90));
    }

    #[test]
    fn bounded_image_decode_and_thumbnail() {
        let temp = tempfile::tempdir().unwrap();
        let scope = grant(temp.path());
        let p = temp.path().join("测试.bin");
        let mut buf = Cursor::new(Vec::new());
        image::DynamicImage::new_rgba8(980, 560)
            .write_to(&mut buf, ImageFormat::Png)
            .unwrap();
        fs::write(&p, buf.get_ref()).unwrap();
        let result = preview(&scope, &p).unwrap();
        assert_eq!((result.width, result.height), (980, 560));
        let bytes = BASE64_STANDARD
            .decode(
                result
                    .thumbnail
                    .strip_prefix("data:image/png;base64,")
                    .unwrap(),
            )
            .unwrap();
        let thumb = image::load_from_memory(&bytes).unwrap();
        assert!(thumb.width() <= 420 && thumb.height() <= 248);
        fs::write(&p, &buf.get_ref()[..34]).unwrap();
        assert!(preview(&scope, &p).is_err());
        let too_wide = temp.path().join("wide.png");
        image::DynamicImage::new_luma8(IMAGE_EDGE + 1, 1)
            .save(&too_wide)
            .unwrap();
        assert!(preview(&scope, &too_wide).is_err());
        assert!(dimensions(8193, 1).is_err());
        assert!(dimensions(8000, 3000).is_err());
        let huge = temp.path().join("huge.png");
        fs::write(&huge, buf.get_ref()).unwrap();
        fs::OpenOptions::new()
            .write(true)
            .open(&huge)
            .unwrap()
            .set_len(IMAGE + 1)
            .unwrap();
        assert!(preview(&scope, &huge).unwrap_err().contains("16 MiB"));
    }
}
