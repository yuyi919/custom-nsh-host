//! Read-only subset of VeloFiles quick-search. No services, launch or elevation.
mod apps;
mod matcher;
mod pinyin_util;

use apps::AppRecord;
use matcher::score_candidate;
use pinyin_util::{pinyin_full, pinyin_initials};
use std::sync::OnceLock;

static APPS: OnceLock<Vec<AppRecord>> = OnceLock::new();

pub fn apps_ready() -> bool {
    APPS.get().is_some()
}

pub fn search_apps(query: &str) -> Vec<(String, String)> {
    lookup(&APPS, query, apps::scan_applications)
}

fn lookup(
    cache: &OnceLock<Vec<AppRecord>>,
    query: &str,
    scan: impl FnOnce() -> Vec<AppRecord>,
) -> Vec<(String, String)> {
    let tokens: Vec<_> = query.split_whitespace().map(str::to_lowercase).collect();
    if tokens.is_empty() {
        return vec![];
    }
    let mut results = Vec::new();
    for app in cache.get_or_init(scan) {
        if let Some(score) = score_candidate(
            &app.name,
            &app.keywords_lower,
            app.pinyin_init.as_deref(),
            app.pinyin_all.as_deref(),
            &tokens,
        ) {
            results.push((score + app.priority, app));
        }
    }
    results.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    results
        .into_iter()
        .take(50)
        .map(|(_, app)| (app.name.to_string(), app.path.to_string()))
        .collect()
}

/// Refine FFF's existing file list without another filesystem walk.
pub fn pinyin_score(name: &str, tokens: &[String]) -> Option<i32> {
    let initials = pinyin_initials(name)?;
    score_candidate(
        name,
        "",
        Some(&initials),
        pinyin_full(name).as_deref(),
        tokens,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lazy_and_cached() {
        let cache = OnceLock::new();
        assert!(lookup(&cache, " ", || panic!()).is_empty());
        assert!(cache.get().is_none());
        lookup(&cache, "x", Vec::new);
        lookup(&cache, "y", || panic!());
        assert!(cache.get().is_some());
    }
    #[test]
    fn app_match_is_read_only() {
        let cache = OnceLock::new();
        let results = lookup(&cache, "Command Prompt", apps::scan_applications);
        assert!(
            results
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case("Command Prompt"))
        );
        let again = lookup(&cache, "Command Prompt", || panic!("scanned twice"));
        assert_eq!(again, results);
    }

    #[test]
    fn chinese_files() {
        for token in ["zw", "zhongwen"] {
            assert!(pinyin_score("中文.txt", &[token.into()]).is_some());
        }
        assert!(!apps_ready());
    }
}
