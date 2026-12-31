//! LMDB lifecycle rules shared by persistent stores and disposable indexes.
use anyhow::{Result, ensure};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

pub(super) const CLOSE_LIMIT: Duration = Duration::from_secs(2);
pub(super) const MIB: usize = 1 << 20;
pub(super) const MAX_MAP: usize = 256 * MIB;

// heed 0.23 registers Env::path() as a canonical path but looks up close
// events by literal key. On Windows an 8.3 temp dir and its long spelling
// must resolve to the same key, including heed's normalization of UNC paths.
pub(super) fn env_key(path: &Path) -> Result<PathBuf> {
    let path = path.canonicalize()?;
    #[cfg(windows)]
    let path = url::Url::from_file_path(&path)
        .and_then(|url| url.to_file_path())
        .map_err(|_| anyhow::anyhow!("cannot normalize the LMDB directory"))?;
    Ok(path)
}

pub(super) fn check_closed(path: &Path) -> Result<()> {
    if let Some(event) = heed::env_closing_event(env_key(path)?) {
        ensure!(
            event.wait_timeout(CLOSE_LIMIT),
            "environment is still closing"
        );
    }
    Ok(())
}

/// Small allocations on Windows, where reserving an LMDB map may extend the file.
/// Only for an unshared Env behind an exclusive process lock.
///
/// # Safety
/// No other process, Env clone, reader, transaction or borrowed page may be live.
pub(super) unsafe fn grow_exclusive(env: &mut heed::Env) -> Result<()> {
    let current = env.info().map_size;
    ensure!(current < MAX_MAP, "derived index reached the 256 MiB limit");
    let size = (current + current.clamp(MIB, 8 * MIB))
        .next_multiple_of(MIB)
        .min(MAX_MAP);
    // SAFETY: caller guarantees exclusive access.
    unsafe { env.resize(size)? };
    Ok(())
}
