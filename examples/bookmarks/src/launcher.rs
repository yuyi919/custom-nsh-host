use crate::{
    child::Child,
    workers::{Queue, Request, Workers},
};
use anyhow::{Context, Result, ensure};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};
use serde_json::{Value, json};
use std::{
    env, fs,
    net::Ipv4Addr,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

#[derive(Clone)]
struct Endpoint {
    host: String,
    token: String,
    queue: Queue,
}

impl Endpoint {
    fn authorized(&self, headers: &HeaderMap) -> bool {
        !headers.contains_key("origin")
            && headers
                .get("host")
                .is_some_and(|h| h.as_bytes() == self.host.as_bytes())
            && headers
                .get("x-bookmark-session")
                .is_some_and(|h| h.as_bytes() == self.token.as_bytes())
    }
}

async fn rpc(
    State(app): State<Endpoint>,
    headers: HeaderMap,
    Json(request): Json<Request>,
) -> Response {
    if !app.authorized(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    match app.queue.submit(request).await {
        Ok(result) => Json(json!({"result":result})).into_response(),
        Err(error) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":format!("{error:#}")})),
        )
            .into_response(),
    }
}

/// Narrow the manifest to this run's socket and the image directory of this library.
/// Source files, SQLite, browser profiles and the token never enter the generated project.
fn stage(ui: &Path, out: &Path, root: &Path, port: u16) -> Result<()> {
    for rel in ["", "src"] {
        fs::create_dir_all(out.join(rel))?;
        for entry in fs::read_dir(ui.join(rel))? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_file()
                && matches!(
                    path.extension().and_then(|s| s.to_str()),
                    Some("ts" | "tsx" | "svg")
                )
            {
                fs::copy(&path, out.join(rel).join(entry.file_name()))?;
            }
        }
    }
    let mut manifest: Value = serde_json::from_slice(&fs::read(ui.join("nsh.json"))?)?;
    let caps = &mut manifest["capabilities"];
    caps["fs"]["read"] = json!([root.join("images")]);
    caps["network"]["http"][0]["port"] = json!(port);
    fs::write(out.join("nsh.json"), serde_json::to_vec_pretty(&manifest)?)?;
    Ok(())
}

fn data_dir() -> Result<PathBuf> {
    Ok(dirs::data_local_dir()
        .context("没有用户级数据目录")?
        .join("dev.baldron.bookmarks"))
}

#[tokio::main(worker_threads = 2)]
pub async fn run() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let test = args.first().is_some_and(|a| a == "--test-ui");
    ensure!(
        args.is_empty() || (test && args.len() <= 2),
        "用法：nsh-bookmarks [--test-ui [测试名称]]"
    );
    let staging = crate::objects::private_tempdir("nsh-books-ui-")?;
    let root = if test {
        staging.path().join("test-library")
    } else {
        data_dir()?
    };
    let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
    let project = staging.path().join("reader");
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let address = listener.local_addr()?;
    stage(&ui, &project, &root, address.port())?;
    let _fixture = if test {
        let server = crate::test_site::Fixture::new(include_str!("demo.html").to_owned());
        fs::write(
            project.join("src/fixture.ts"),
            format!(
                "export const fixtureUrl = {:?}; export const screenshotDir = {};",
                server.url,
                serde_json::to_string(&env::var("BOOKMARK_TEST_SHOTS").unwrap_or_default())?
            ),
        )?;
        Some(server)
    } else {
        None
    };
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("无法初始化本地会话，{e}"))?;
    let token = blake3::Hash::from_bytes(bytes).to_hex().to_string();
    let workers = Workers::start(&root)?;
    let endpoint = Endpoint {
        host: address.to_string(),
        token: token.clone(),
        queue: workers.queue.clone(),
    };
    let routes = Router::new()
        .route("/rpc", post(rpc))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .with_state(endpoint);
    let mut server = tokio::spawn(async move { axum::serve(listener, routes).await });
    let mut cmd = Command::new(env::var_os("NSH_BIN").unwrap_or_else(|| "nsh".into()));
    cmd.current_dir(project)
        .env("BOOKMARK_RPC", format!("http://{address}/rpc"))
        .env("BOOKMARK_SESSION", token);
    if test {
        cmd.args(["test", "--target", env::consts::OS]);
        if let Some(filter) = args.get(1) {
            cmd.args(["--filter", filter]);
        }
    } else {
        cmd.arg("run");
    }
    let result = async {
        let mut child = Child::spawn(cmd).context("请安装 NSH 0.11.1 或设置 NSH_BIN")?;
        loop {
            tokio::select! {
                ended=&mut server=>{ended??; anyhow::bail!("本地书签服务已停止");}
                _=tokio::signal::ctrl_c()=>return Ok(()),
                _=tokio::time::sleep(Duration::from_millis(100))=>{
                    if let Some(status)=child.status()? {
                        ensure!(status.success(),"NSH 退出，{status}");
                        return Ok(());
                    }
                }
            }
        }
    }
    .await;
    server.abort();
    workers.stop()?;
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn only_session_and_loopback_authority_can_read_or_write() -> Result<()> {
        let root = tempfile::tempdir()?;
        let workers = Workers::start(root.path())?;
        let endpoint = Endpoint {
            host: "127.0.0.1:45451".into(),
            token: "fixture".into(),
            queue: workers.queue.clone(),
        };
        let mut headers = HeaderMap::new();
        headers.insert("host", endpoint.host.parse()?);
        assert!(!endpoint.authorized(&headers));
        headers.insert("x-bookmark-session", endpoint.token.parse()?);
        assert!(endpoint.authorized(&headers));
        headers.insert("origin", "https://example.invalid".parse()?);
        assert!(!endpoint.authorized(&headers));
        headers.remove("origin");
        headers.insert("host", "example.invalid".parse()?);
        assert!(!endpoint.authorized(&headers));
        workers.stop()
    }
}
