//! A single, bounded scan. Count logical bytes per name (including hard links).
use super::*;
use std::{collections::BTreeMap, time::Instant};

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct FileGroup {
    pub extension: String,
    pub files: u32,
    pub bytes: f64,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct LargeFile {
    pub path: String,
    pub bytes: f64,
}

#[derive(Default, Debug, Clone, PartialEq, JsObject)]
pub struct DiskReport {
    pub files: u32,
    pub directories: u32,
    pub skipped: u32,
    pub truncated: bool,
    pub bytes: f64,
    pub types: Vec<FileGroup>,
    pub other_files: u32,
    pub other_bytes: f64,
    pub largest: Vec<LargeFile>,
    pub elapsed_ms: f64,
}

struct Scan {
    report: DiskReport,
    groups: BTreeMap<String, (u32, u64)>,
    remaining: u32,
}

impl Scan {
    fn walk(&mut self, dir: &Dir, path: &Path, depth: u32) -> std::io::Result<()> {
        for child in dir.entries()? {
            if self.remaining == 0 {
                self.report.truncated = true;
                break;
            }
            self.remaining -= 1;
            let Ok(child) = child else {
                self.report.skipped += 1;
                continue;
            };
            let name = child.file_name();
            let Ok(meta) = dir.symlink_metadata(&name) else {
                self.report.skipped += 1;
                continue;
            };
            let full = path.join(&name);
            if meta.is_dir() && !meta.is_symlink() {
                if depth >= 64 {
                    self.report.skipped += 1;
                    self.report.truncated = true;
                    continue;
                }
                if dir
                    .open_dir(&name)
                    .and_then(|d| self.walk(&d, &full, depth + 1))
                    .is_err()
                {
                    self.report.skipped += 1;
                } else {
                    self.report.directories += 1;
                }
            } else if meta.is_file() && !meta.is_symlink() {
                let size = meta.len();
                self.report.files += 1;
                self.report.bytes += size as f64;
                let ext = full
                    .extension()
                    .and_then(|v| v.to_str())
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let group = self.groups.entry(ext).or_default();
                group.0 += 1;
                group.1 = group.1.saturating_add(size);
                let top = &mut self.report.largest;
                if (top.len() < 8 || size as f64 >= top[7].bytes)
                    && let Ok(path) = display(&full)
                {
                    top.push(LargeFile {
                        path,
                        bytes: size as f64,
                    });
                    top.sort_unstable_by(|a, b| {
                        b.bytes.total_cmp(&a.bytes).then(a.path.cmp(&b.path))
                    });
                    top.truncate(8);
                }
            } else {
                self.report.skipped += 1;
            }
        }
        Ok(())
    }
}

pub(super) fn analyze(scope: &Scope, path: &Path, limit: u32) -> Result<DiskReport, String> {
    if !(1..=50_000).contains(&limit) {
        return Err("Disk: entry limit must be 1 to 50000".into());
    }
    let started = Instant::now();
    let (root, dir) = scope.directory(path)?;
    let mut scan = Scan {
        report: DiskReport::default(),
        groups: BTreeMap::new(),
        remaining: limit,
    };
    scan.walk(&dir, &root, 0)
        .map_err(|_| "Disk: cannot enumerate root")?;
    let mut report = scan.report;
    report.types = scan
        .groups
        .into_iter()
        .map(|(extension, (files, bytes))| FileGroup {
            extension,
            files,
            bytes: bytes as f64,
        })
        .collect();
    report.types.sort_unstable_by(|a, b| {
        b.bytes
            .total_cmp(&a.bytes)
            .then(a.extension.cmp(&b.extension))
    });
    for item in report.types.iter().skip(12) {
        report.other_files += item.files;
        report.other_bytes += item.bytes;
    }
    report.types.truncate(12);
    report.elapsed_ms = started.elapsed().as_secs_f64() * 1000.;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn logical_sizes_top_lists_and_limits() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let scope = grant(root);
        fs::create_dir_all(root.join("子/b")).unwrap();
        fs::write(root.join("子/b/一.TXT"), [0; 42]).unwrap();
        fs::write(root.join("子/two.txt"), [1; 34]).unwrap();
        for n in 0..15 {
            fs::write(root.join(format!("file.{n}")), vec![0; n]).unwrap();
        }
        let report = analyze(&scope, root, 19).unwrap();
        assert_eq!(
            (report.files, report.directories, report.bytes),
            (17, 2, 181.)
        );
        assert_eq!(
            (report.types.len(), report.largest.len(), report.skipped),
            (12, 8, 0)
        );
        assert_eq!(
            (
                report.types[0].extension.as_str(),
                report.types[0].files,
                report.types[0].bytes
            ),
            ("txt", 2, 76.)
        );
        assert!(report.largest[0].path.ends_with("一.TXT"));
        assert_eq!((report.other_files, report.other_bytes), (4, 6.));
        assert!(!report.truncated);
        let partial = analyze(&scope, root, 3).unwrap();
        assert!(partial.truncated);
        assert_eq!(partial.files + partial.directories, 3);
        for n in [0, 50001] {
            assert!(analyze(&scope, root, n).is_err());
        }
        assert!(analyze(&scope, root.parent().unwrap(), 1).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn skip_cycles_special_and_unreadable() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        symlink(root, root.join("cycle")).unwrap();
        symlink(root.join("missing"), root.join("broken")).unwrap();
        let _socket = std::os::unix::net::UnixListener::bind(root.join("socket")).unwrap();
        let private = root.join("private");
        fs::create_dir(&private).unwrap();
        fs::set_permissions(&private, fs::Permissions::from_mode(0o000)).unwrap();
        let blocked = fs::read_dir(&private).is_err();
        let report = analyze(&grant(root), root, 50).unwrap();
        fs::set_permissions(&private, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(report.skipped, 3 + u32::from(blocked));
        assert_eq!(report.files, 0);
        assert!(!report.truncated);
    }
}
