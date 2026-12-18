use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::watch;

use crate::http::Request;

pub const OUTPUT_PREFIX: &str = "/output/";
const KEEP_ALIVE: Duration = Duration::from_secs(15);

pub enum PageReply {
    NotFound,
    Forbidden,
    Body { content_type: &'static str, bytes: Arc<Vec<u8>> },
    Events { versions: watch::Receiver<u64> },
}

pub trait OutputPages: Send + Sync {
    fn reply(&self, path: &str, request: &Request) -> PageReply;
}

pub async fn send_body(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) -> anyhow::Result<()> {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(body).await?;
    stream.shutdown().await?;
    Ok(())
}

pub async fn serve_reply(mut stream: TcpStream, reply: PageReply) -> anyhow::Result<()> {
    match reply {
        PageReply::NotFound => send_body(&mut stream, "404 Not Found", "text/plain", b"Not found").await,
        PageReply::Forbidden => send_body(&mut stream, "403 Forbidden", "text/plain", b"Open the address shown in PALTO").await,
        PageReply::Body { content_type, bytes } => send_body(&mut stream, "200 OK", content_type, &bytes).await,
        PageReply::Events { versions } => events(stream, versions).await,
    }
}

async fn events(mut stream: TcpStream, mut versions: watch::Receiver<u64>) -> anyhow::Result<()> {
    let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: keep-alive\r\nX-Accel-Buffering: no\r\n\r\n";
    stream.write_all(head.as_bytes()).await?;
    let first = *versions.borrow_and_update();
    stream.write_all(format!("data: {first}\n\n").as_bytes()).await?;
    let mut ping = tokio::time::interval(KEEP_ALIVE);
    ping.tick().await;
    let mut scratch = [0u8; 64];
    loop {
        tokio::select! {
            changed = versions.changed() => {
                if changed.is_err() {
                    break;
                }
                let version = *versions.borrow_and_update();
                stream.write_all(format!("data: {version}\n\n").as_bytes()).await?;
            }
            _ = ping.tick() => stream.write_all(b": keep-alive\n\n").await?,
            read = stream.read(&mut scratch) => {
                if read? == 0 {
                    break;
                }
            }
        }
    }
    Ok(())
}

pub fn wants(request: &Request) -> bool {
    request.method == "GET" && request.path.starts_with(OUTPUT_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::parse;

    fn request(target: &str) -> Request {
        parse(format!("GET {target} HTTP/1.1\r\nHost: x\r\n\r\n").as_bytes()).unwrap().unwrap()
    }

    #[test]
    fn only_output_paths_belong_to_the_pages() {
        assert!(wants(&request("/output/output-3/frame?key=abc")));
        assert!(!wants(&request("/remote.js")));
        assert!(!wants(&request("/outputs")));
    }

    #[tokio::test]
    async fn events_send_each_new_version_until_the_viewer_leaves() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (sender, receiver) = watch::channel(1u64);
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            serve_reply(stream, PageReply::Events { versions: receiver }).await
        });
        let mut client = TcpStream::connect(addr).await.unwrap();
        let mut seen = Vec::new();
        let mut chunk = [0u8; 512];
        sender.send(2).unwrap();
        while !String::from_utf8_lossy(&seen).contains("data: 2") {
            let n = tokio::time::timeout(Duration::from_secs(5), client.read(&mut chunk)).await.unwrap().unwrap();
            assert!(n > 0, "the stream stays open");
            seen.extend_from_slice(&chunk[..n]);
        }
        assert!(String::from_utf8_lossy(&seen).contains("text/event-stream"));
        drop(client);
        drop(sender);
        let _ = tokio::time::timeout(Duration::from_secs(5), server).await.expect("the server stops").unwrap();
    }
}
