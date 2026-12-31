use axum::{Router, response::Html, routing::get};
use std::{net::TcpListener, thread};
use tokio::sync::oneshot;

/// Everything in this page, including the image and late DOM change, works offline.
#[cfg(test)]
pub(crate) const PAGE: &str = r#"<!doctype html><html><head><meta charset="utf-8"><title>Local archive</title></head>
<body style="margin:0;background:white">
<nav>Ignore navigation</nav><article><h1>离线检索</h1><p>Rust and LMDB</p>
<img style="display:block;width:100%;height:2100px" src="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='1280' height='2100'%3E%3Crect fill='red' width='1280' height='2100'/%3E%3C/svg%3E">
<p>Page bottom</p></article>
<script>setTimeout(()=>{document.title='Delayed';document.querySelector('p').textContent='Late rendered body'},250)</script>
</body></html>"#;

pub(crate) struct Fixture {
    pub url: String,
    stop: Option<oneshot::Sender<()>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Fixture {
    pub fn new(body: String) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let (stop, shutdown) = oneshot::channel();
        let handle = thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async move {
                let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                // Chrome may speculatively preconnect before writing any HTTP
                // bytes. Read complete requests and handle idle sockets concurrently.
                let app = Router::new().route("/", get(move || async move { Html(body) }));
                tokio::select! {
                    result = async { axum::serve(listener, app).await } => result.unwrap(),
                    _ = shutdown => {}
                }
            });
        });
        Self {
            url,
            stop: Some(stop),
            handle: Some(handle),
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        self.handle.take().unwrap().join().unwrap();
    }
}

#[test]
fn idle_preconnect_and_fragmented_headers() -> anyhow::Result<()> {
    use std::{
        io::{Read, Write},
        net::TcpStream,
        time::Duration,
    };
    let site = Fixture::new("offline page".into());
    let address = site.url.trim_start_matches("http://").trim_end_matches('/');
    let mut preconnect = TcpStream::connect(address)?;
    let mut second = TcpStream::connect(address)?;
    for stream in [&mut second, &mut preconnect] {
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        stream.write_all(b"GET / HTTP/1.1\r\nHost: ")?;
        stream.write_all(b"localhost\r\nConnection: close\r\n\r\n")?;
        let mut response = String::new();
        stream.read_to_string(&mut response)?;
        assert!(response.starts_with("HTTP/1.1 200") && response.ends_with("offline page"));
    }
    Ok(())
}
