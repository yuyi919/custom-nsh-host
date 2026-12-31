use crate::catalog::{CatalogStore, CatalogWriter};
use crate::test_site::{Fixture, PAGE};
use std::sync::atomic::AtomicBool;

#[test]
#[ignore = "requires installed Chrome / Edge / Chromium"]
fn cdp_archive() -> anyhow::Result<()> {
    use crate::{Capture, Options, browser};
    use image::GenericImageView;
    let fixture = Fixture::new(PAGE.to_string());
    let stop = AtomicBool::new(false);
    let mut req = Capture {
        url: fixture.url.clone(),
        slugs: vec![],
        options: Options::default(),
    };
    assert_eq!(req.options.wait_ms, 0);
    let a = browser::capture(&req, &stop)?;
    assert_eq!(a.source, PAGE.as_bytes());
    assert!(a.mhtml.unwrap().contains("multipart/related"));
    let shot = a.photo.unwrap();
    assert_eq!(shot.width, 1280);
    assert!(shot.height > 2100);
    let pixel = image::load_from_memory(&shot.bytes)?.get_pixel(640, 1800);
    assert!(pixel[0] > 230 && pixel[1] < 30);
    req.options.hide_images = true;
    req.options.wait_ms = 500;
    let b = browser::capture(&req, &stop)?;
    assert_eq!(b.title, "Delayed");
    assert_eq!(b.source, PAGE.as_bytes());
    assert!(b.dom.contains("Late rendered body") && b.dom.contains("visibility:hidden"));
    let white = image::load_from_memory(&b.photo.unwrap().bytes)?.get_pixel(640, 1800);
    assert!(white[0] > 230 && white[1] > 230);
    req.options = Options {
        html_only: true,
        wait_ms: 60_000,
        ..Default::default()
    };
    let c = browser::capture(&req.validate()?, &stop)?;
    assert!(c.photo.is_none() && c.mhtml.is_none() && !c.dom.contains("visibility:hidden"));
    Ok(())
}

#[test]
#[ignore = "requires installed Chrome / Edge / Chromium"]
fn clean_after_server_shutdown() -> anyhow::Result<()> {
    use crate::{Capture, browser, store::Writer};
    let root = tempfile::tempdir()?;
    let mut writer = Writer::open(root.path())?;
    let fixture = Fixture::new(PAGE.into());
    let req = Capture {
        url: fixture.url.clone(),
        slugs: vec!["dev/rust/lmdb".into()],
        options: Default::default(),
    };
    let snap = browser::capture(&req, &AtomicBool::new(false))?;
    let id = writer.save(&req, snap)?;
    let before = writer.reader()?.detail(id, 0)?;
    assert!(before.markdown.is_none() && before.mhtml_path.unwrap().is_file());
    assert!(before.bookmark.photo.unwrap().path.is_file());
    drop(fixture);
    drop(writer);
    let offline = Writer::open(root.path())?;
    offline.clean(id)?;
    offline.clean(id)?;
    let after = offline.reader()?.detail(id, 0)?;
    let json = serde_json::to_string(&after)?;
    assert!(!json.contains("base64") && !json.contains("data:image") && json.len() < 4096);
    let text = after.markdown.unwrap();
    assert!(
        text.contains("离线检索")
            && text.contains("Page bottom")
            && !text.contains("Ignore navigation")
    );
    assert_eq!(std::fs::read(after.source_path)?, PAGE.as_bytes());
    Ok(())
}

#[test]
#[ignore = "requires installed Chrome / Edge / Chromium"]
fn reject_navigation_during_wait() -> anyhow::Result<()> {
    let next = Fixture::new(PAGE.into());
    let first = Fixture::new("<body>first</body>".into());
    let request = crate::Capture {
        url: first.url.clone(),
        slugs: vec![],
        options: crate::Options::default(),
    };
    // Force an actual second document after receiving the first response,
    // without racing a JavaScript timer against OS scheduling and CDP startup.
    let result = crate::browser::capture_with_wait(&request, &AtomicBool::new(false), |cdp, _| {
        cdp.navigate(&next.url)?;
        Ok(())
    });
    let Err(e) = result else {
        anyhow::bail!("错误地混合保存了两份文档");
    };
    anyhow::ensure!(e.to_string().contains("跳转"), "未在文档检查处停止，{e:#}");
    Ok(())
}
