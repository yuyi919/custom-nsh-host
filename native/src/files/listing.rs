use super::*;
use std::cmp::Ordering as Order;

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct FilePlace {
    pub name: String,
    pub path: String,
}
pub(super) fn places(scope: &Scope) -> Vec<FilePlace> {
    let mut places = vec![];
    let mut add = |name: &str, path: Option<PathBuf>| {
        if let Some(path) = path
            .and_then(|p| scope.read(&p).ok())
            .filter(|p| std::fs::read_dir(p).is_ok())
            && let Ok(path) = display(&path)
            && !places.iter().any(|p: &FilePlace| p.path == path)
        {
            places.push(FilePlace {
                name: name.into(),
                path,
            })
        }
    };
    if scope.access.allows_home_dir() {
        add("home", scope.paths.home_dir.clone().or_else(dirs::home_dir));
        add("desktop", dirs::desktop_dir());
        add("documents", dirs::document_dir());
        add("downloads", dirs::download_dir());
        add("music", dirs::audio_dir());
        add("pictures", dirs::picture_dir());
        add("videos", dirs::video_dir());
    }
    add("app", scope.paths.plugin_dir.clone());
    add("data", Some(scope.data.clone()));
    places
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub kind: String,
    pub icon: String,
    pub bytes: f64,
    pub modified: f64,
    pub readonly: bool,
}
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct FilePage {
    pub path: String,
    pub parent: String,
    pub entries: Vec<FileEntry>,
    pub total: u32,
    pub skipped: u32,
    pub truncated: bool,
}

const MAX_NAMES: usize = 20_000;
const PAGE: usize = 60;

// Work with ASCII digits directly. No parsing into a machine integer and
// therefore no overflow or precision loss on long numeric filenames.
pub(super) fn natural(a: &str, b: &str) -> Order {
    let (mut left, mut right) = (a.as_bytes(), b.as_bytes());
    while let (Some(x), Some(y)) = (left.first(), right.first()) {
        if x.is_ascii_digit() && y.is_ascii_digit() {
            let n = left.iter().take_while(|b| b.is_ascii_digit()).count();
            let m = right.iter().take_while(|b| b.is_ascii_digit()).count();
            let v = &left[..n];
            let w = &right[..m];
            let v = &v[v.iter().take_while(|&&x| x == b'0').count()..];
            let w = &w[w.iter().take_while(|&&x| x == b'0').count()..];
            let order = v.len().cmp(&w.len()).then_with(|| v.cmp(w)).then(n.cmp(&m));
            if order != Order::Equal {
                return order;
            }
            left = &left[n..];
            right = &right[m..];
        } else {
            let order = x.to_ascii_lowercase().cmp(&y.to_ascii_lowercase());
            if order != Order::Equal {
                return order;
            }
            left = &left[1..];
            right = &right[1..];
        }
    }
    left.len().cmp(&right.len()).then_with(|| a.cmp(b))
}

pub(super) fn icon(name: &str) -> &'static str {
    let ext = Path::new(name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match ext.as_str() {
        "rs" | "ts" | "tsx" | "js" | "jsx" | "mjs" | "py" | "css" | "html" | "c" | "h" | "java"
        | "go" | "mbt" | "wasm" => "code",
        "txt" | "md" | "docx" | "pdf" | "rtf" | "log" | "xml" | "yaml" | "yml" | "toml" => "text",
        "csv" | "tsv" | "xlsx" | "json" => "table",
        "zip" | "gz" | "tar" | "xz" | "7z" | "rar" | "tgz" => "archive",
        "mp3" | "flac" | "aac" | "m4a" | "ogg" | "wav" => "audio",
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "svg" | "bmp" => "image",
        "mkv" | "mov" | "mp4" | "avi" | "webm" => "video",
        _ => "file",
    }
}

pub(super) fn list(scope: &Scope, path: &Path, offset: u32) -> Result<FilePage, String> {
    let (root, dir) = scope.directory(path)?;
    let mut rows = Vec::new();
    let mut skipped = 0;
    let mut truncated = false;
    for (i, entry) in dir
        .entries()
        .map_err(|_| "FileTools: directory cannot be enumerated")?
        .enumerate()
    {
        if i >= MAX_NAMES {
            truncated = true;
            break;
        }
        let Ok(entry) = entry else {
            skipped += 1;
            continue;
        };
        let (Ok(name), Ok(kind)) = (entry.file_name().into_string(), entry.file_type()) else {
            skipped += 1;
            continue;
        };
        rows.push((!kind.is_dir(), name));
    }
    rows.sort_unstable_by(|(a, x), (b, y)| a.cmp(b).then_with(|| natural(x, y)));
    let total = rows.len() as u32;
    let mut entries = Vec::new();
    for (_, name) in rows.into_iter().skip(offset as usize).take(PAGE) {
        let Ok(meta) = dir.symlink_metadata(&name) else {
            skipped += 1;
            continue;
        };
        let kind = if meta.is_symlink() {
            "link"
        } else if meta.is_dir() {
            "folder"
        } else if meta.is_file() {
            "file"
        } else {
            "special"
        };
        let icon = if kind == "file" { icon(&name) } else { kind };
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.into_std().duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0., |d| d.as_secs_f64());
        entries.push(FileEntry {
            path: display(&root.join(&name))?,
            name,
            kind: kind.into(),
            icon: icon.into(),
            bytes: if meta.is_file() {
                meta.len() as f64
            } else {
                0.
            },
            modified,
            readonly: meta.permissions().readonly(),
        });
    }
    Ok(FilePage {
        path: display(&root)?,
        parent: root
            .parent()
            .and_then(|p| scope.read(p).ok())
            .and_then(|p| display(&p).ok())
            .unwrap_or_default(),
        entries,
        total,
        skipped,
        truncated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn natural_numeric_names_and_page_limits() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let scope = grant(root);
        assert_eq!(list(&scope, root, 0).unwrap().total, 0);
        assert!(list(&scope, root.parent().unwrap(), 0).is_err());
        assert!(list(&scope, &root.join("missing"), 0).is_err());
        fs::create_dir(root.join("测试")).unwrap();
        for i in 0..100 {
            fs::write(root.join(format!("track{i}.WAV")), [3u8; 4]).unwrap();
        }
        let page = list(&scope, root, 0).unwrap();
        assert_eq!(page.entries[0].kind, "folder");
        assert_eq!(page.entries[3].name, "track2.WAV");
        assert_eq!(page.entries[3].icon, "audio");
        assert_eq!(page.entries[3].bytes, 4.);
        assert_eq!(page.entries.len(), PAGE);
        assert_eq!(list(&scope, root, PAGE as u32).unwrap().entries.len(), 41);
        assert!(page.parent.is_empty());
        assert!(natural("a2", "a02").is_lt());
        assert!(natural("第9张", "第100000000000000000000000000000张").is_lt());
    }

    #[test]
    fn locations_only_disclose_allowed_folders() {
        let root = tempfile::tempdir().unwrap();
        let mut scope = grant(root.path());
        assert!(places(&scope).iter().any(|p| p.name == "home"));
        Arc::make_mut(&mut scope.access).declared.home_dir = false;
        assert!(!places(&scope).iter().any(|p| p.name == "home"));
        Arc::make_mut(&mut scope.access).granted = Some(Default::default());
        assert!(places(&scope).is_empty());
    }
}
