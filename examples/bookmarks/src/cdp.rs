//! Only connect to DevToolsActivePort in the fresh profile created for this capture.
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    net::{Ipv4Addr, SocketAddrV4, TcpStream},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket, protocol::WebSocketConfig};

pub(crate) struct Cdp<'a> {
    ws: WebSocket<TcpStream>,
    session: Option<String>,
    seq: u64,
    deadline: Instant,
    cancelled: &'a AtomicBool,
    // Navigation events can arrive before the Page.navigate reply.
    documents: HashMap<String, Value>,
    loaded: Vec<String>,
}

pub(crate) fn alive(deadline: Instant, cancelled: &AtomicBool) -> Result<()> {
    ensure!(!cancelled.load(Ordering::Relaxed), "归档已取消");
    ensure!(Instant::now() < deadline, "浏览器抓取超时");
    Ok(())
}

impl<'a> Cdp<'a> {
    pub(crate) fn connect(
        port: u16,
        path: &str,
        deadline: Instant,
        cancelled: &'a AtomicBool,
    ) -> Result<Self> {
        ensure!(
            path.starts_with("/devtools/browser/") && path.len() < 256,
            "无效的本地调试路径"
        );
        let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
        let tcp = TcpStream::connect_timeout(&addr.into(), Duration::from_secs(3))?;
        tcp.set_read_timeout(Some(Duration::from_secs(3)))?;
        tcp.set_write_timeout(Some(Duration::from_secs(3)))?;
        let config = WebSocketConfig::default()
            .max_message_size(Some(96 << 20))
            .max_frame_size(Some(96 << 20));
        let (ws, _) = tungstenite::client::client_with_config(
            format!("ws://{addr}{path}"),
            tcp,
            Some(config),
        )
        .map_err(|e| anyhow::anyhow!("CDP 握手失败，{e}"))?;
        ws.get_ref()
            .set_read_timeout(Some(Duration::from_millis(300)))?;
        Ok(Self {
            ws,
            session: None,
            seq: 0,
            deadline,
            cancelled,
            documents: HashMap::new(),
            loaded: vec![],
        })
    }

    pub(crate) fn attach(&mut self) -> Result<()> {
        self.call("Browser.setDownloadBehavior", json!({"behavior":"deny"}))?;
        let tab = self.call("Target.createTarget", json!({"url":"about:blank"}))?;
        let reply = self.call(
            "Target.attachToTarget",
            json!({"targetId":tab["targetId"], "flatten":true}),
        )?;
        self.session = Some(reply["sessionId"].as_str().context("缺少页面会话")?.into());
        self.call("Page.enable", json!({}))?;
        self.call(
            "Network.enable",
            json!({"maxTotalBufferSize": 33554432, "maxResourceBufferSize":16777216}),
        )?;
        self.call("Page.setLifecycleEventsEnabled", json!({"enabled":true}))?;
        self.call("Emulation.setScrollbarsHidden", json!({"hidden":true}))?;
        self.call(
            "Emulation.setDeviceMetricsOverride",
            json!({
                "width":1280,"height":864,"mobile":false,"deviceScaleFactor":1
            }),
        )?;
        Ok(())
    }

    fn read(&mut self) -> Result<Value> {
        loop {
            alive(self.deadline, self.cancelled)?;
            match self.ws.read() {
                Ok(Message::Text(text)) => {
                    let v: Value = serde_json::from_str(&text)?;
                    if v.get("id").is_some() {
                        return Ok(v);
                    }
                    if v["sessionId"].as_str() != self.session.as_deref() {
                        continue;
                    }
                    let p = &v["params"];
                    if let Some(loader) = p["loaderId"].as_str() {
                        match v["method"].as_str() {
                            Some("Network.responseReceived") if p["type"] == "Document" => {
                                self.documents.insert(loader.to_string(), p.clone());
                            }
                            Some("Page.lifecycleEvent") if p["name"] == "load" => {
                                self.loaded.push(loader.to_string())
                            }
                            _ => (),
                        }
                    }
                    return Ok(Value::Null);
                }
                Err(tungstenite::Error::Io(e))
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) => {}
                Err(e) => return Err(e).context("浏览器连接中断"),
                Ok(_) => (),
            }
        }
    }

    pub(crate) fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        alive(self.deadline, self.cancelled)?;
        self.seq += 1;
        let mut command = json!({"id":self.seq,"method":method,"params":params});
        if let Some(session) = &self.session {
            command["sessionId"] = json!(session);
        }
        self.ws.send(Message::text(command.to_string()))?;
        loop {
            let mut message = self.read()?;
            if message["id"].as_u64() != Some(self.seq) {
                continue;
            }
            if let Some(e) = message.get("error") {
                bail!("{method} 失败，{}", e["message"]);
            }
            return Ok(message["result"].take());
        }
    }

    pub(crate) fn navigate(&mut self, url: &str) -> Result<(String, Value)> {
        let page = self.call("Page.navigate", json!({"url":url}))?;
        if let Some(reason) = page["errorText"].as_str() {
            bail!("页面导航失败，{reason}");
        }
        ensure!(page["isDownload"] != true, "无法归档下载链接");
        let id = page["loaderId"].as_str().context("没有收到新页面")?;
        while !self.loaded.iter().any(|s| s == id) || !self.documents.contains_key(id) {
            self.read()?;
        }
        let doc = self.documents.remove(id).context("缺少 HTML 响应")?;
        ensure!(
            matches!(
                doc["response"]["mimeType"].as_str(),
                Some("text/html" | "application/xhtml+xml")
            ),
            "链接未返回 HTML 页面"
        );
        let body = self
            .call(
                "Network.getResponseBody",
                json!({"requestId":doc["requestId"]}),
            )
            .context("原始 HTML 正文不可用")?;
        Ok((id.to_owned(), body))
    }

    pub(crate) fn verify_document(&mut self, loader: &str) -> Result<()> {
        let info = self.call("Page.getFrameTree", json!({}))?;
        ensure!(
            info["frameTree"]["frame"]["loaderId"] == loader,
            "页面在抓取期间跳转，请归档最终网址"
        );
        Ok(())
    }

    pub(crate) fn eval(&mut self, expression: &str) -> Result<Value> {
        let mut reply = self.call(
            "Runtime.evaluate",
            json!({"expression":expression,"returnByValue":true,"awaitPromise":true}),
        )?;
        ensure!(reply.get("exceptionDetails").is_none(), "无法读取页面 DOM");
        Ok(reply["result"]["value"].take())
    }

    pub(crate) fn close(&mut self) {
        self.session = None;
        let _ = self
            .ws
            .send(Message::text(r#"{"id":0,"method":"Browser.close"}"#));
    }
}
