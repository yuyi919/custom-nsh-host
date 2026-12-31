use crate::{
    cdp::{Cdp, alive},
    child::Child,
    model::{Capture, Photo, Snapshot, validate_url},
};
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use image::ImageFormat;
use serde_json::json;
use std::{
    env, fs,
    io::Cursor,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::AtomicBool,
    thread,
    time::{Duration, Instant},
};

pub(crate) fn private_tempdir(prefix: &str) -> Result<tempfile::TempDir> {
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    builder.prefix(prefix);
    #[cfg(test)]
    let profile = builder.tempdir()?;
    // The host also cleans the private job directory if we have to be killed.
    #[cfg(not(test))]
    let profile = builder.tempdir_in(env::current_dir()?)?;
    Ok(profile)
}

fn executable() -> Result<PathBuf> {
    if let Some(file) = env::var_os("BOOKMARK_BROWSER") {
        let path = PathBuf::from(file);
        ensure!(
            path.is_absolute() && path.is_file(),
            "BOOKMARK_BROWSER 需要指向已安装的浏览器绝对路径"
        );
        return Ok(path);
    }
    let mut candidates = Vec::<PathBuf>::new();
    #[cfg(windows)]
    for root in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Some(dir) = env::var_os(root) {
            for file in [
                "Google/Chrome/Application/chrome.exe",
                "Microsoft/Edge/Application/msedge.exe",
            ] {
                candidates.push(Path::new(&dir).join(file));
            }
        }
    }
    #[cfg(target_os = "macos")]
    for app in ["Google Chrome", "Microsoft Edge", "Chromium"] {
        let binary = format!("{app}.app/Contents/MacOS/{app}");
        candidates.push(Path::new("/Applications").join(&binary));
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join("Applications").join(binary));
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    for name in [
        "google-chrome-stable",
        "google-chrome",
        "microsoft-edge",
        "microsoft-edge-stable",
        "chromium",
        "chromium-browser",
    ] {
        for dir in
            env::split_paths(&env::var_os("PATH").unwrap_or_default()).filter(|p| p.is_absolute())
        {
            candidates.push(dir.join(name));
        }
    }
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .context("找不到 Chrome 或 Edge，请安装浏览器或设置 BOOKMARK_BROWSER")
}

fn launch(profile: &Path) -> Result<Child> {
    let mut cmd = Command::new(executable()?);
    let mut profile_arg = std::ffi::OsString::from("--user-data-dir=");
    profile_arg.push(profile);
    cmd.arg(profile_arg)
        .args([
            "--headless=new",
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-background-networking",
            "--disable-extensions",
            "--disable-sync",
            "--mute-audio",
            "--remote-debugging-address=127.0.0.1",
            "--remote-debugging-port=0",
            "about:blank",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null());
    if env::var_os("BOOKMARK_BROWSER_DEBUG").is_none() {
        cmd.stderr(Stdio::null());
    }
    Child::spawn(cmd)
}

fn port_file(child: &mut Child, profile: &Path, stop: &AtomicBool) -> Result<(u16, String)> {
    let until = Instant::now() + Duration::from_secs(15);
    loop {
        alive(until, stop)?;
        if let Some(status) = child.status()? {
            bail!("浏览器提前退出 ({status})，请检查安装和运行环境");
        }
        if let Ok(s) = fs::read_to_string(profile.join("DevToolsActivePort")) {
            let mut lines = s.lines();
            if let (Some(port), Some(path)) = (lines.next(), lines.next())
                && path.len() > "/devtools/browser/".len()
            {
                return Ok((port.parse()?, path.to_string()));
            }
        }
        thread::sleep(Duration::from_millis(30));
    }
}

// Preserve layout. This is a presentation option, never a redaction or a network filter.
const HIDE: &str = r#"(() => {
  const style = document.createElement('style');
  style.textContent = 'img, picture, video, canvas, svg, input[type=image], object[type^="image/"] {visibility:hidden!important} *,*::before,*::after {background-image:none!important}';
  document.head.appendChild(style);
  return !!style.sheet;
})()"#;

fn snap(
    cdp: &mut Cdp<'_>,
    request: &Capture,
    after_load: impl FnOnce(&mut Cdp<'_>) -> Result<()>,
) -> Result<Snapshot> {
    cdp.attach()?;
    let (loader, body) = cdp.navigate(&request.url)?;
    let raw = body["body"].as_str().context("缺少原始 HTML")?;
    let source = if body["base64Encoded"] == true {
        STANDARD.decode(raw)?
    } else {
        raw.as_bytes().to_vec()
    };
    ensure!(source.len() <= 16 << 20, "原始 HTML 超过 16 MiB");
    after_load(cdp)?;
    cdp.verify_document(&loader)?;
    if request.options.hide_images {
        ensure!(
            cdp.eval(HIDE)? == true,
            "页面拒绝隐藏图片，未生成不符合要求的快照"
        );
    }
    let page = cdp.eval(
        "({href:location.href,title:document.title,dom:document.documentElement.outerHTML})",
    )?;
    let final_url = validate_url(page["href"].as_str().context("网页没有地址")?)?.to_string();
    let title = page["title"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .chars()
        .take(300)
        .collect::<String>();
    let dom = page["dom"].as_str().context("页面没有 DOM")?;
    ensure!(dom.len() <= 16 << 20, "渲染后的 HTML 超过 16 MiB");
    let (photo, mhtml) = if request.options.html_only {
        (None, None)
    } else {
        let photo = full_page(cdp)?;
        let data = cdp.call("Page.captureSnapshot", json!({"format":"mhtml"}))?;
        let doc = data["data"].as_str().context("MHTML 快照为空")?;
        ensure!(doc.len() <= 64 << 20, "MHTML 超过 64 MiB");
        (Some(photo), Some(doc.to_owned()))
    };
    cdp.verify_document(&loader)?;
    Ok(Snapshot {
        title: if title.is_empty() {
            final_url.clone()
        } else {
            title
        },
        final_url,
        source,
        dom: dom.to_owned(),
        mhtml,
        photo,
    })
}

fn scale_for(width: f64, height: f64) -> f64 {
    // WebP caps each axis at 16,383. Also bound the decoded surface on dense pages.
    (16_000. / width.max(height))
        .min((24_000_000. / (width * height)).sqrt())
        .min(1.)
}

fn full_page(cdp: &mut Cdp<'_>) -> Result<Photo> {
    let metrics = cdp.call("Page.getLayoutMetrics", json!({}))?;
    let size = &metrics["cssContentSize"];
    let w = size["width"].as_f64().context("页面宽度不可用")?.ceil();
    let h = size["height"].as_f64().context("页面高度不可用")?.ceil();
    ensure!(
        w > 0. && h > 0. && w.max(h) <= 1_000_000.,
        "页面超出可截图范围"
    );
    let result = cdp.call(
        "Page.captureScreenshot",
        json!({
            "format":"webp","quality":85,"captureBeyondViewport":true,"fromSurface":true,
            "clip":{"x":0,"y":0,"width":w,"height":h,"scale":scale_for(w,h)}
        }),
    )?;
    let bytes = STANDARD.decode(result["data"].as_str().context("缺少 WebP 数据")?)?;
    let (width, height) = image::ImageReader::with_format(Cursor::new(&bytes), ImageFormat::WebP)
        .into_dimensions()?;
    ensure!(
        u64::from(width) * u64::from(height) <= 24_100_000,
        "截图超出解码限制"
    );
    Ok(Photo {
        bytes,
        width,
        height,
    })
}

pub(crate) fn capture(req: &Capture, stop: &AtomicBool) -> Result<Snapshot> {
    capture_with_wait(req, stop, |_, deadline| {
        let until = Instant::now() + Duration::from_millis(req.options.wait_ms.into());
        while Instant::now() < until {
            alive(deadline, stop)?;
            thread::sleep(
                until
                    .saturating_duration_since(Instant::now())
                    .min(Duration::from_millis(50)),
            );
        }
        Ok(())
    })
}

/// The post-load step is isolated from reading the original response and
/// taking a snapshot. Both sides of it must still refer to the same loader.
pub(crate) fn capture_with_wait(
    req: &Capture,
    stop: &AtomicBool,
    wait: impl FnOnce(&mut Cdp<'_>, Instant) -> Result<()>,
) -> Result<Snapshot> {
    let profile = private_tempdir("nsh-bookmarks-")?;
    let mut child = launch(profile.path())?;
    let (port, path) = port_file(&mut child, profile.path(), stop)?;
    let deadline = Instant::now()
        + Duration::from_secs(60)
        + Duration::from_millis(req.options.wait_ms.into());
    let mut cdp = Cdp::connect(port, &path, deadline, stop)?;
    let result = snap(&mut cdp, req, |cdp| wait(cdp, deadline));
    cdp.close();
    // Let Chromium flush and reap its children before the process group fallback.
    for _ in 0..20 {
        if matches!(child.status(), Ok(Some(_))) {
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scales_both_axes_without_cropping() {
        for (w, h) in [
            (1280., 840.),
            (1900., 90000.),
            (80000., 500.),
            (15000., 15000.),
        ] {
            let k = scale_for(w, h);
            assert!(k > 0. && k <= 1. && k * w.max(h) <= 16001. && k * k * w * h <= 24_000_001.);
        }
    }
}
