use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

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
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Fixture {
    pub fn new(body: String) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let handle = thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                if let Ok((mut stream, _)) = listener.accept() {
                    stream
                        .set_read_timeout(Some(Duration::from_millis(100)))
                        .unwrap();
                    if stream.read(&mut [0; 4096]).is_ok_and(|n| n > 0) {
                        let _ = write!(
                            stream,
                            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                            body.len()
                        );
                    }
                } else {
                    thread::sleep(Duration::from_millis(5));
                }
            }
        });
        Self {
            url,
            stop,
            handle: Some(handle),
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.handle.take().unwrap().join().unwrap();
    }
}
