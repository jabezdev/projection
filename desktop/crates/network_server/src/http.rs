use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::pairing::Pairing;
use crate::signage::{self, SignagePayload};
use crate::Identity;

const MAX_HEAD: usize = 16 * 1024;
const MAX_BODY: usize = 4 * 1024;
pub const READ_TIMEOUT: Duration = Duration::from_secs(10);

const FILES: &[(&str, &str, &[u8])] = &[
    ("/", "text/html; charset=utf-8", include_bytes!("../remote/index.html")),
    ("/slides.js", "text/javascript; charset=utf-8", include_bytes!("../remote/slides.js")),
    ("/remote.js", "text/javascript; charset=utf-8", include_bytes!("../remote/remote.js")),
    ("/remote.css", "text/css; charset=utf-8", include_bytes!("../remote/remote.css")),
    ("/manifest.webmanifest", "application/manifest+json", include_bytes!("../remote/manifest.webmanifest")),
    ("/icon.svg", "image/svg+xml", include_bytes!("../remote/icon.svg")),
    ("/geist.woff2", "font/woff2", include_bytes!("../remote/geist.woff2")),
];

const SIGNAGE_FILES: &[(&str, &str, &[u8])] = &[
    ("/signage", "text/html; charset=utf-8", include_bytes!("../signage/index.html")),
    ("/signage/", "text/html; charset=utf-8", include_bytes!("../signage/index.html")),
    ("/signage.css", "text/css; charset=utf-8", include_bytes!("../signage/signage.css")),
    ("/signage.js", "text/javascript; charset=utf-8", include_bytes!("../signage/signage.js")),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub query: String,
    pub headers: Vec<(String, String)>,
    pub head_len: usize,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }

    pub fn is_websocket(&self) -> bool {
        self.header("upgrade").is_some_and(|v| v.eq_ignore_ascii_case("websocket"))
    }

    pub fn param(&self, name: &str) -> Option<&str> {
        self.query.split('&').filter_map(|pair| pair.split_once('=')).find(|(k, _)| *k == name).map(|(_, v)| v)
    }
}

pub fn parse(bytes: &[u8]) -> Option<Result<Request, &'static str>> {
    let end = bytes.windows(4).position(|w| w == b"\r\n\r\n")? + 4;
    let Ok(text) = std::str::from_utf8(&bytes[..end]) else { return Some(Err("not text")) };
    let mut lines = text.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (Some(method), Some(target), Some(version)) = (first.next(), first.next(), first.next()) else {
        return Some(Err("bad request line"));
    };
    if !version.starts_with("HTTP/1.") {
        return Some(Err("unsupported HTTP version"));
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let headers = lines
        .filter(|line| !line.is_empty())
        .filter_map(|line| line.split_once(':'))
        .map(|(n, v)| (n.trim().to_string(), v.trim().to_string()))
        .collect();
    Some(Ok(Request { method: method.to_string(), path: path.to_string(), query: query.to_string(), headers, head_len: end }))
}

pub async fn peek_request(stream: &TcpStream) -> anyhow::Result<Request> {
    let deadline = Instant::now() + READ_TIMEOUT;
    let mut buffer = vec![0u8; MAX_HEAD];
    loop {
        let read = tokio::time::timeout_at(deadline.into(), stream.peek(&mut buffer)).await??;
        anyhow::ensure!(read > 0, "connection closed");
        if let Some(request) = parse(&buffer[..read]) {
            return request.map_err(|e| anyhow::anyhow!(e));
        }
        anyhow::ensure!(read < MAX_HEAD, "request head too large");
        anyhow::ensure!(Instant::now() < deadline, "request too slow");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn respond(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) -> anyhow::Result<()> {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(body).await?;
    stream.shutdown().await?;
    Ok(())
}

fn json_error(message: &str) -> Vec<u8> {
    serde_json::json!({ "error": message }).to_string().into_bytes()
}

#[derive(serde::Deserialize)]
struct PairRequest {
    code: String,
    #[serde(default)]
    name: String,
}

pub async fn forbidden(mut stream: TcpStream) -> anyhow::Result<()> {
    respond(&mut stream, "403 Forbidden", "text/plain", b"Turn on network access in PALTO").await
}

pub async fn signage_forbidden(mut stream: TcpStream) -> anyhow::Result<()> {
    respond(&mut stream, "403 Forbidden", "text/plain", b"Turn on digital signage in PALTO").await
}

pub async fn serve_signage(mut stream: TcpStream, request: Request, payload: SignagePayload) -> anyhow::Result<()> {
    let mut head = vec![0u8; request.head_len];
    tokio::time::timeout(READ_TIMEOUT, stream.read_exact(&mut head)).await??;
    if request.method != "GET" {
        return respond(&mut stream, "405 Method Not Allowed", "text/plain", b"Method not allowed").await;
    }
    if request.path == "/api/signage" {
        let body = serde_json::to_vec(&payload)?;
        return respond(&mut stream, "200 OK", "application/json", &body).await;
    }
    if request.path == "/api/signage/logo" {
        if let Some((ct, bytes)) = payload.show_logo.then_some(payload.logo_path.as_deref()).flatten().and_then(signage::read_allowed_image) {
            return respond(&mut stream, "200 OK", ct, &bytes).await;
        }
        return respond(&mut stream, "404 Not Found", "text/plain", b"Not found").await;
    }
    if let Some(id) = request.path.strip_prefix("/api/signage/image/") {
        let slide = payload.slides.iter().find(|s| s.id == id);
        if let Some((ct, bytes)) = slide.and_then(|s| s.image_path.as_deref()).and_then(signage::read_allowed_image) {
            return respond(&mut stream, "200 OK", ct, &bytes).await;
        }
        return respond(&mut stream, "404 Not Found", "text/plain", b"Not found").await;
    }
    match SIGNAGE_FILES.iter().find(|(p, ..)| *p == request.path) {
        Some((_, ct, body)) => respond(&mut stream, "200 OK", ct, body).await,
        None => respond(&mut stream, "404 Not Found", "text/plain", b"Not found").await,
    }
}

pub fn check(identity: &Identity, paired: bool) -> Vec<u8> {
    serde_json::json!({
        "app": "palto",
        "paired": paired,
        "name": identity.name,
        "version": identity.version,
        "feed_versions": [protocol::FEED_VERSION],
    })
    .to_string()
    .into_bytes()
}

pub async fn serve(mut stream: TcpStream, request: Request, pairing: &Pairing, identity: &Identity, now_ms: impl Fn() -> i64) -> anyhow::Result<()> {
    let mut head = vec![0u8; request.head_len];
    tokio::time::timeout(READ_TIMEOUT, stream.read_exact(&mut head)).await??;
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", path) => {
            if path == "/api/check" {
                let known = request.param("token").is_some_and(|token| pairing.authorize(token, now_ms()).is_some());
                let status = if known { "200 OK" } else { "401 Unauthorized" };
                return respond(&mut stream, status, "application/json", &check(identity, known)).await;
            }
            match FILES.iter().find(|(p, ..)| *p == path || (*p == "/" && path == "/index.html")) {
                Some((_, content_type, body)) => respond(&mut stream, "200 OK", content_type, body).await,
                None => respond(&mut stream, "404 Not Found", "text/plain", b"Not found").await,
            }
        }
        ("POST", "/api/pair") => {
            let length: usize = request.header("content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
            if length > MAX_BODY {
                return respond(&mut stream, "413 Payload Too Large", "application/json", &json_error("Request too large")).await;
            }
            let mut body = vec![0u8; length];
            tokio::time::timeout(READ_TIMEOUT, stream.read_exact(&mut body)).await??;
            let Ok(pair) = serde_json::from_slice::<PairRequest>(&body) else {
                return respond(&mut stream, "400 Bad Request", "application/json", &json_error("Send a code")).await;
            };
            match pairing.pair(&pair.code, &pair.name, Instant::now(), now_ms()) {
                Ok(token) => respond(&mut stream, "200 OK", "application/json", serde_json::json!({ "token": token }).to_string().as_bytes()).await,
                Err(e) => respond(&mut stream, "403 Forbidden", "application/json", &json_error(&e.to_string())).await,
            }
        }
        _ => respond(&mut stream, "405 Method Not Allowed", "text/plain", b"Method not allowed").await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_websocket_upgrade_with_its_token() {
        let raw = b"GET /ws?token=abc&x=1 HTTP/1.1\r\nHost: palto.local:8080\r\nUpgrade: websocket\r\nOrigin: http://palto.local:8080\r\n\r\nrest";
        let request = parse(raw).unwrap().unwrap();
        assert_eq!((request.method.as_str(), request.path.as_str()), ("GET", "/ws"));
        assert_eq!(request.param("token"), Some("abc"));
        assert!(request.is_websocket());
        assert_eq!(request.header("origin"), Some("http://palto.local:8080"));
        assert_eq!(request.head_len, raw.len() - 4);
        assert!(parse(b"GET / HTTP/1.1\r\nHost: x\r\n").is_none(), "incomplete heads wait for more");
        assert!(parse(b"NONSENSE\r\n\r\n").unwrap().is_err());
    }
}
