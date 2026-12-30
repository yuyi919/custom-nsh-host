use fff_search::{
    FilePickerOptions, FuzzySearchOptions, PaginationArgs, QueryParser, SharedFilePicker,
    SharedFrecency, file_picker::FilePicker,
};
use nsh_core::prelude::*;
use std::{sync::Mutex, time::Duration};

mod audio;
mod background;
mod files;
mod storage;
mod terminal;
mod wasm;

#[native_module("baldron-nsh-native")]
fn native(registry: &mut Registry) {
    registry
        .class::<audio::AudioDeck>()
        .module::<files::FileTools>();
    registry.module::<Fff>().class::<wasm::WasmInstance>();
    storage::register(registry);
    registry
        .register::<nsh_ghostty::GhosttyProvider>()
        .register::<nsh_ghostty::GhosttyTerminal>()
        .module::<nsh_ghostty::Ghostty>()
        .class::<nsh_ghostty::GhosttySession>()
        .class::<terminal::LocalPty>();
    #[cfg(all(windows, feature = "quick-search"))]
    registry.module::<quick::QuickSearch>();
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

#[cfg(all(windows, feature = "quick-search"))]
mod quick;

// Serialize workspace changes and queries off the UI thread.
static INDEX: Mutex<Option<(String, SharedFilePicker)>> = Mutex::new(None);

fn find(root: String, query: &str) -> Result<Vec<String>, String> {
    search_files(root, query, false)
}

fn search_files(root: String, query: &str, _with_pinyin: bool) -> Result<Vec<String>, String> {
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
    let paths: Vec<_> = results
        .items
        .iter()
        .map(|item| item.relative_path(picker))
        .collect();
    #[cfg(all(windows, feature = "quick-search"))]
    if _with_pinyin {
        return Ok(quick::merge(picker, query, paths));
    }
    Ok(paths)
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

#[cfg(all(windows, feature = "quick-search"))]
#[test]
fn shared_index() {
    let root = env!("CARGO_MANIFEST_DIR").to_owned();
    let results = search_files(root, "zwcs", true).unwrap();
    assert_eq!(
        results
            .iter()
            .filter(|s| s.ends_with("中文测试.txt"))
            .count(),
        1
    );
    assert!(!quick_search::apps_ready());
}

/// The same registries used by the running desktop host drive the npm imports.
pub fn describe_host(sets: &[Registry]) -> String {
    nsh_core::element::description::Description::of(sets).to_json()
}
