use anyhow::{Result, ensure};
use htmd::HtmlToMarkdown;

/// Pure, reproducible and never executes scripts or accesses the network.
pub(crate) fn markdown(dom: &str) -> Result<String> {
    let converter = HtmlToMarkdown::builder()
        .options(htmd::options::Options {
            nesting_depth_limit: htmd::options::NestingDepthLimit::Error(128),
            pad_table_cells: false,
            ..Default::default()
        })
        .skip_tags(vec![
            "head", "script", "style", "template", "noscript", "nav", "footer", "aside", "iframe",
            "form", "button", "input", "select", "textarea", "picture", "img", "svg", "canvas",
            "audio", "video", "object", "embed", "source",
        ])
        .build();
    let result = converter.convert(dom)?;
    let body = result.trim();
    ensure!(!body.is_empty(), "未提取到可阅读的正文，已保留原始快照");
    ensure!(body.len() <= 4 << 20, "正文超过 4 MiB，已保留原始快照");
    Ok(body.to_owned())
}

#[test]
fn keeps_structure_and_drops_active_content() {
    let text = markdown(r#"<nav>nav</nav><article><h1>Hello</h1><script>JS</script><p><strong>Rust</strong></p><img src="https://invalid.example/img"></article>"#).unwrap();
    assert!(text.contains("# Hello") && text.contains("**Rust**"));
    for dropped in ["nav", "JS", "https://"] {
        assert!(!text.contains(dropped));
    }
    assert!(markdown("<head></head><script>bad</script>").is_err());
}

#[test]
fn reject_pathologically_deep_content() {
    let nested = format!("{}text{}", "<div>".repeat(150), "</div>".repeat(150));
    assert!(markdown(&nested).is_err());
}
