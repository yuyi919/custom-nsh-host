use fff_search::{
    FilePickerOptions, FuzzySearchOptions, PaginationArgs, QueryParser, SharedFilePicker,
    SharedFrecency, file_picker::FilePicker,
};
use nsh_core::prelude::*;
use std::{sync::Mutex, time::Duration};

#[native_module("dschat-native")]
fn native(registry: &mut Registry) {
    registry.module::<Fff>();
}

/// Fuzzy search over one watched workspace at a time.
#[module]
pub struct Fff;

#[module]
impl Fff {
    /// Return up to 50 relative file paths. Pass an absolute directory.
    pub async fn search(root: String, query: String) -> Result<Vec<String>, String> {
        tokio::task::spawn_blocking(move || find(root, &query))
            .await
            .map_err(|err| err.to_string())?
    }
}

// Serialize workspace changes and queries off the UI thread.
static INDEX: Mutex<Option<(String, SharedFilePicker)>> = Mutex::new(None);

fn find(root: String, query: &str) -> Result<Vec<String>, String> {
    let path = std::path::Path::new(&root);
    if !path.is_absolute() || !path.is_dir() {
        return Err("Expected an absolute workspace directory".into());
    }
    let mut index = INDEX.lock().map_err(|_| "Search index unavailable")?;
    if index.as_ref().is_none_or(|(dir, _)| dir != &root) {
        let shared = SharedFilePicker::default();
        FilePicker::new_with_shared_state(
            shared.clone(),
            SharedFrecency::default(),
            FilePickerOptions {
                base_path: root.clone(),
                watch: true,
                follow_symlinks: false,
                ..Default::default()
            },
        )
        .map_err(|e| e.to_string())?;
        if let Some((_, old)) = index.replace((root, shared)) {
            old.cancel();
        }
    }
    let (_, shared) = index.as_ref().ok_or("Missing search index")?;
    if !shared.wait_for_scan(Duration::from_secs(30)) {
        return Err("Initial scan timed out".into());
    }
    let guard = shared.read().map_err(|e| e.to_string())?;
    let picker = guard.as_ref().ok_or("Missing file picker")?;
    let parser = QueryParser::default();
    let results = picker.fuzzy_search(
        &parser.parse(query),
        None,
        FuzzySearchOptions {
            pagination: PaginationArgs {
                offset: 0,
                limit: 50,
            },
            ..Default::default()
        },
    );
    Ok(results
        .items
        .iter()
        .map(|item| item.relative_path(picker))
        .collect())
}

#[test]
fn search_workspace() {
    assert!(find(".".into(), "lib").is_err());
    let root = env!("CARGO_MANIFEST_DIR");
    for file in ["lib.rs", "Cargo.toml"] {
        assert!(
            find(root.into(), file)
                .unwrap()
                .iter()
                .any(|s| s.ends_with(file))
        );
    }
}
