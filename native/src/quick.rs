use super::*;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet},
};

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AppHit {
    pub name: String,
    pub path: String,
}

#[module]
pub struct QuickSearch;

#[module]
impl QuickSearch {
    /// Read-only status. Does not enumerate shortcuts.
    pub fn apps_ready() -> bool {
        quick_search::apps_ready()
    }

    /// Only the first nonblank application query enumerates shortcuts.
    pub async fn apps(query: String) -> Result<Vec<AppHit>, String> {
        tokio::task::spawn_blocking(move || {
            quick_search::search_apps(&query)
                .into_iter()
                .map(|(name, path)| AppHit { name, path })
                .collect()
        })
        .await
        .map_err(|e| e.to_string())
    }

    /// Same relative paths and workspace as Fff.search, plus pinyin hits.
    pub async fn files(root: String, query: String) -> Result<Vec<String>, String> {
        tokio::task::spawn_blocking(move || search_files(root, &query, true))
            .await
            .map_err(|e| e.to_string())?
    }
}

// Interleave rankings instead of comparing scores from different matchers.
pub(super) fn merge(picker: &FilePicker, query: &str, paths: Vec<String>) -> Vec<String> {
    let tokens: Vec<_> = query.split_whitespace().map(str::to_lowercase).collect();
    if tokens.is_empty() || !query.is_ascii() {
        return paths;
    }
    let mut top = BinaryHeap::new();
    for file in picker.get_files().iter().chain(picker.get_overflow_files()) {
        if file.is_deleted() {
            continue;
        }
        if let Some(score) = quick_search::pinyin_score(&file.file_name(picker), &tokens) {
            top.push(Reverse((score, file.relative_path(picker))));
            if top.len() > 50 {
                top.pop();
            }
        }
    }
    let mut extra = top
        .into_sorted_vec()
        .into_iter()
        .map(|Reverse((_, path))| path);
    let mut base = paths.into_iter();
    let mut seen = HashSet::new();
    let mut output = Vec::new();
    loop {
        let pair = [base.next(), extra.next()];
        if pair.iter().all(Option::is_none) {
            return output;
        }
        for path in pair.into_iter().flatten() {
            if seen.insert(path.clone()) {
                output.push(path);
                if output.len() == 50 {
                    return output;
                }
            }
        }
    }
}
