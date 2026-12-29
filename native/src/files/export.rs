//! Explicit create-only exports. Never extract an archive or replace an existing file.
use super::*;
use cap_std::fs::OpenOptions;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Cursor, Read, Seek, SeekFrom, Write},
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

const EXPORT_LIMIT: u64 = 32 * 1024 * 1024;
const HASH_LIMIT: u64 = 1024 * 1024 * 1024;
const ZIP_LIMIT: u64 = 64 * 1024 * 1024;

fn validate(name: &str) -> Result<(), String> {
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    if name.is_empty()
        || name.len() > 240
        || name.ends_with([' ', '.'])
        || name.chars().any(char::is_control)
        || name.contains(['/', '\\', ':', '"', '<', '>', '|', '?', '*'])
        || matches!(
            stem.as_str(),
            "CON" | "NUL" | "AUX" | "PRN" | "CONIN$" | "CONOUT$"
        )
        || (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.chars().count() == 4
            && stem.ends_with([
                '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '¹', '²', '³',
            ])
    {
        return Err("Export: expected one portable file name".into());
    }
    Ok(())
}

fn destination(scope: &Scope, name: &str) -> Result<(Dir, String), String> {
    validate(name)?;
    if !scope.data.is_absolute() {
        return Err("Export: app data directory unavailable".into());
    }
    let base = scope.data.join("exports");
    let dest = base.join(name);
    scope.authorize(&base, true)?;
    scope.authorize(&dest, true)?;
    // Bootstrap the trusted NSH data root only after a write grant.
    fs::create_dir_all(&scope.data).map_err(|_| "Export: cannot create data directory")?;
    let data = Dir::open_ambient_dir(&scope.data, cap_std::ambient_authority())
        .map_err(|_| "Export: data directory unavailable")?;
    if let Err(err) = data.create_dir("exports")
        && err.kind() != io::ErrorKind::AlreadyExists
    {
        return Err("Export: cannot create exports directory".into());
    }
    let meta = data
        .symlink_metadata("exports")
        .map_err(|_| "Export: cannot inspect directory")?;
    let root = nsh_core::access::canonicalize(&scope.data)
        .map_err(|_| "Export: invalid data directory")?
        .join("exports");
    if !meta.is_dir() || meta.is_symlink() || scope.authorize(&base, true)? != root {
        return Err("Export: exports must be a real directory".into());
    }
    let output = data
        .open_dir("exports")
        .map_err(|_| "Export: cannot open exports directory")?;
    Ok((output, display(&root.join(name))?))
}

fn conflict(err: io::Error) -> String {
    if err.kind() == io::ErrorKind::AlreadyExists {
        "Export: destination already exists"
    } else {
        "Export: cannot create destination"
    }
    .into()
}

pub(super) fn folder(scope: &Scope, name: &str) -> Result<String, String> {
    let (out, path) = destination(scope, name)?;
    out.create_dir(name).map_err(conflict)?;
    Ok(path)
}

fn write(scope: &Scope, name: &str, bytes: &[u8]) -> Result<String, String> {
    let (out, path) = destination(scope, name)?;
    let mut file = out
        .open_with(name, OpenOptions::new().create_new(true).write(true))
        .map_err(conflict)?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|_| "Export: write failed, the new file may be incomplete")?;
    Ok(path)
}

fn content(file: fs::File, len: u64, limit: u64) -> Result<Vec<u8>, String> {
    if len > limit {
        return Err("Export: input exceeds 32 MiB".into());
    }
    let mut data = Vec::with_capacity(len as usize);
    file.take(len + 1)
        .read_to_end(&mut data)
        .map_err(|_| "Export: input read failed")?;
    if data.len() as u64 != len {
        return Err("Export: source length changed".into());
    }
    Ok(data)
}

pub(super) fn copy(scope: &Scope, path: &Path, name: &str) -> Result<String, String> {
    validate(name)?;
    let (_, file, len) = scope.regular(path)?;
    write(scope, name, &content(file, len, EXPORT_LIMIT)?)
}

pub(super) fn archive(scope: &Scope, paths: &[String], name: &str) -> Result<String, String> {
    validate(name)?;
    if !(1..=64).contains(&paths.len()) || !name.to_ascii_lowercase().ends_with(".zip") {
        return Err("Export: expected 1 to 64 files and a .zip name".into());
    }
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let mut seen = BTreeSet::new();
    let mut remaining = EXPORT_LIMIT;
    for input in paths {
        let (path, file, len) = scope.regular(Path::new(input))?;
        let leaf = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or("Export: invalid input name")?;
        validate(leaf)?;
        if !seen.insert(leaf.to_lowercase()) {
            return Err("Export: duplicate member name".into());
        }
        let bytes = content(file, len, remaining)?;
        remaining -= len;
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        zip.start_file(leaf, options)
            .map_err(|_| "Export: cannot start ZIP member")?;
        zip.write_all(&bytes)
            .map_err(|_| "Export: ZIP compression failed")?;
    }
    let data = zip.finish().map_err(|_| "Export: cannot finish archive")?;
    write(scope, name, data.get_ref())
}

pub(super) fn digest(scope: &Scope, path: &Path) -> Result<String, String> {
    let (_, mut file, len) = scope.regular(path)?;
    if len > HASH_LIMIT {
        return Err("Checksum: input exceeds 1 GiB".into());
    }
    let mut hash = Sha256::new();
    let mut buf = [0u8; 32 * 1024];
    let mut total = 0;
    loop {
        let n = file.read(&mut buf).map_err(|_| "Checksum: read failed")?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > len {
            return Err("Checksum: source length changed".into());
        }
        hash.update(&buf[..n]);
    }
    if total != len {
        return Err("Checksum: source length changed".into());
    }
    Ok(format!("{:x}", hash.finalize()))
}
pub(super) fn matches(scope: &Scope, path: &Path, expected: &str) -> Result<bool, String> {
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Checksum: expected 64 hexadecimal characters".into());
    }
    Ok(digest(scope, path)?.eq_ignore_ascii_case(expected))
}

// Check the ordinary, single-disk ZIP footer before asking the ZIP library to
// allocate the index. No ZIP64, prepended executables, or split volumes.
pub(super) fn open_zip(mut file: fs::File, len: u64) -> Result<ZipArchive<fs::File>, String> {
    if !(22..=ZIP_LIMIT).contains(&len) {
        return Err("ZIP: expected a ZIP file up to 64 MiB".into());
    }
    let tail = len.min(65_535 + 22);
    let mut data = vec![0u8; tail as usize];
    file.seek(SeekFrom::Start(len - tail))
        .and_then(|_| file.read_exact(&mut data))
        .map_err(|_| "ZIP: cannot read footer")?;
    let i = data
        .windows(4)
        .rposition(|v| v == b"PK\x05\x06")
        .ok_or("ZIP: missing directory")?;
    let footer = &data[i..];
    if footer.len() < 22 {
        return Err("ZIP: incomplete footer".into());
    }
    let short = |at| u16::from_le_bytes([footer[at], footer[at + 1]]) as u64;
    let long = |at| short(at) + (short(at + 2) << 16);
    if short(20) + 22 != footer.len() as u64
        || long(4) != 0
        || short(8) != short(10)
        || short(10) > 4096
        || long(12) > 2 * 1024 * 1024
        || long(12) + long(16) != len - tail + i as u64
    {
        return Err("ZIP: unsupported layout or index exceeds 4096 entries / 2 MiB".into());
    }
    file.rewind().map_err(|_| "ZIP: cannot seek")?;
    let mut archive = ZipArchive::new(file).map_err(|_| "ZIP: invalid archive")?;
    if archive.len() as u64 != short(10)
        || archive.has_duplicate_names()
        || archive
            .has_overlapping_entries()
            .map_err(|_| "ZIP: invalid entries")?
    {
        return Err("ZIP: inconsistent or overlapping entries".into());
    }
    Ok(archive)
}

pub(super) fn verify(scope: &Scope, path: &Path) -> Result<u32, String> {
    let (_, file, len) = scope.regular(path)?;
    let mut archive = open_zip(file, len)?;
    archive
        .validate_header_consistency()
        .map_err(|_| "ZIP: inconsistent local and central headers")?;
    let mut remaining = ZIP_LIMIT;
    let mut count = 0u32;
    for n in 0..archive.len() {
        let item = archive
            .by_index(n)
            .map_err(|_| "ZIP: unsupported or invalid member")?;
        let size = item.size();
        if item.encrypted()
            || item.is_symlink()
            || item.enclosed_name().is_none()
            || size > remaining
            || (item.is_dir() && size != 0)
        {
            return Err("ZIP: unsafe member or uncompressed content exceeds 64 MiB".into());
        }
        count += u32::from(item.is_file());
        // Reading through EOF triggers the ZIP reader's CRC check.
        let actual = io::copy(&mut item.take(size + 1), &mut io::sink())
            .map_err(|_| "ZIP: data or checksum mismatch")?;
        if actual != size {
            return Err("ZIP: member length mismatch".into());
        }
        remaining -= actual;
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_only_copy_and_digests() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let scope = grant(root);
        let input = root.join("中文.txt");
        fs::write(&input, b"abc").unwrap();
        let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(digest(&scope, &input).unwrap(), expected);
        assert!(matches(&scope, &input, &expected.to_uppercase()).unwrap());
        assert!(!matches(&scope, &input, &"0".repeat(64)).unwrap());
        assert!(matches(&scope, &input, "abc").is_err());
        let folder_name = "新建文件夹";
        let sub = folder(&scope, folder_name).unwrap();
        assert!(Path::new(&sub).is_dir());
        assert!(folder(&scope, folder_name).is_err());
        let saved = copy(&scope, &input, "copy.txt").unwrap();
        fs::write(&input, "changed").unwrap();
        assert!(
            copy(&scope, &input, "copy.txt")
                .unwrap_err()
                .contains("already exists")
        );
        assert_eq!(fs::read(saved).unwrap(), b"abc");
        assert!(copy(&scope, root, "folder").is_err());
        assert!(copy(&scope, root.parent().unwrap(), "x").is_err());
        assert!(copy(&scope, &root.join("missing"), "x").is_err());
        for s in [
            "", "..", ".", "/abs", "../out", "a\\x", "c:local", "NUL.txt", "z.", "CON", "LPT1",
            "a\0b",
        ] {
            assert!(folder(&scope, s).is_err(), "{s}");
        }
        let mut denied = scope.clone();
        Arc::make_mut(&mut denied.access).declared.fs.write.clear();
        assert!(copy(&denied, &input, "denied").is_err());
        assert!(folder(&denied, "denied").is_err());
        assert!(!root.join("exports/denied").exists());
    }

    #[test]
    fn consolidated_zip_and_corruption() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let scope = grant(root);
        let paths = ["一.txt", "二.png"].map(|n| {
            let path = root.join(n);
            fs::write(&path, [1u8; 129]).unwrap();
            display(&path).unwrap()
        });
        assert!(archive(&scope, &[], "empty.zip").is_err());
        assert!(archive(&scope, &paths, "bad").is_err());
        assert!(archive(&scope, &[paths[0].clone(), paths[0].clone()], "dup.zip").is_err());
        assert!(!root.join("exports/dup.zip").exists());
        let path = PathBuf::from(archive(&scope, &paths, "包.zip").unwrap());
        assert!(archive(&scope, &paths, "包.zip").is_err());
        assert_eq!(verify(&scope, &path).unwrap(), 2);
        let mut zip = ZipArchive::new(fs::File::open(&path).unwrap()).unwrap();
        let mut member = zip.by_index(0).unwrap();
        assert_eq!(member.name().unwrap(), "一.txt");
        let mut content = Vec::new();
        member.read_to_end(&mut content).unwrap();
        assert_eq!(content, [1u8; 129]);
        drop(member);
        drop(zip);
        let mut damaged = fs::read(path).unwrap();
        let bad_local = root.join("bad-local.zip");
        let mut local = damaged.clone();
        local[14] ^= 1; // local CRC only
        fs::write(&bad_local, local).unwrap();
        assert!(verify(&scope, &bad_local).is_err());
        let start = damaged.windows(4).position(|v| v == b"PK\x01\x02").unwrap();
        damaged[start + 16] ^= 1;
        let bad = root.join("bad.zip");
        fs::write(&bad, &damaged).unwrap();
        assert!(verify(&scope, &bad).is_err());
        // Both headers agree on the wrong CRC. Reading the contents must
        // still fail independently of validate_header_consistency().
        damaged[14] ^= 1;
        fs::write(&bad, damaged).unwrap();
        assert!(verify(&scope, &bad).is_err());
        fs::write(&bad, [0; 40]).unwrap();
        assert!(verify(&scope, &bad).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn symlink_exports_do_not_redirect_writes() {
        use std::os::unix::fs::symlink;
        let temp = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let scope = grant(temp.path());
        symlink(elsewhere.path(), temp.path().join("exports")).unwrap();
        assert!(folder(&scope, "no").is_err());
        assert!(!elsewhere.path().join("no").exists());
    }
}
