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
    let stage = tempfile::tempdir()?;
    let site = Fixture::new(PAGE.into());
    let info = crate::import(
        serde_json::json!({"url":site.url}),
        stage.path(),
        &AtomicBool::new(false),
    )?;
    assert!(info.to_string().len() < 4096 && !info.to_string().contains("base64"));
    assert_eq!(
        std::fs::read(stage.path().join("asset-source.html"))?,
        PAGE.as_bytes()
    );
    assert!(stage.path().join("asset-photo.webp").is_file());
    assert!(stage.path().join("asset-mhtml.mhtml").is_file());
    drop(site);
    let request = serde_json::json!({"roles":["dom"],"files":{"dom":"asset-dom.html","photo":"asset-photo.webp"},"semantic":false});
    let offline = crate::transform(&request, stage.path())?;
    assert_eq!(offline, crate::transform(&request, stage.path())?);
    let text = offline["body"].as_str().unwrap();
    assert!(
        text.contains("离线检索")
            && text.contains("Page bottom")
            && !text.contains("Ignore navigation")
    );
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

#[test]
fn independent_roles_retain_old_body_and_salvage_available_dom() -> anyhow::Result<()> {
    let stage = tempfile::tempdir()?;
    let photo_only = serde_json::json!({"roles":["photo"],"files":{},"semantic":true});
    let patch = crate::transform(&photo_only, stage.path())?;
    assert!(patch.get("body").is_none());
    assert!(patch["warning"].as_str().unwrap().contains("截图"));
    std::fs::write(stage.path().join("asset-dom.html"), PAGE)?;
    let request = serde_json::json!({"roles":["dom","photo"],"files":{"dom":"asset-dom.html"},"semantic":true});
    let patch = crate::transform(&request, stage.path())?;
    assert!(patch["body"].as_str().unwrap().contains("离线检索"));
    assert!(patch["warning"].as_str().unwrap().contains("截图"));
    Ok(())
}
