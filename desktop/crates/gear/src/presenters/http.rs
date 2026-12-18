use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

use super::settings::Request;
use crate::link::{CONNECT_TIMEOUT, REPLY_TIMEOUT};

pub fn head(host: &str, port: u16, request: &Request) -> String {
    let method = if request.method.eq_ignore_ascii_case("POST") { "POST" } else { "GET" };
    let path = if request.path.starts_with('/') { request.path.clone() } else { format!("/{}", request.path) };
    let body = &request.body;
    let mut text = format!("{method} {path} HTTP/1.1\r\nHost: {host}:{port}\r\nUser-Agent: PALTO\r\nConnection: close\r\n");
    if method == "POST" {
        text.push_str(&format!("Content-Type: application/json\r\nContent-Length: {}\r\n", body.len()));
    }
    text.push_str("\r\n");
    if method == "POST" {
        text.push_str(body);
    }
    text
}

pub fn status(response: &str) -> Option<u16> {
    response.lines().next()?.split(' ').nth(1)?.parse().ok()
}

pub async fn send(host: &str, port: u16, request: &Request) -> Result<(), String> {
    let address = format!("{host}:{port}");
    let unreachable = || format!("Cannot reach {address}. Is the other program open, and its remote control switched on?");
    let mut stream = timeout(CONNECT_TIMEOUT, TcpStream::connect(&address)).await.map_err(|_| unreachable())?.map_err(|_| unreachable())?;
    stream.write_all(head(host, port, request).as_bytes()).await.map_err(|e| e.to_string())?;
    let mut bytes = vec![0u8; 512];
    let read = timeout(REPLY_TIMEOUT, stream.read(&mut bytes)).await.map_err(|_| format!("{address} did not answer."))?.map_err(|e| e.to_string())?;
    let response = String::from_utf8_lossy(&bytes[..read]);
    match status(&response) {
        Some(code) if (200..300).contains(&code) => Ok(()),
        Some(code) => Err(format!("{address} answered {code} to {} {}.", request.method, request.path)),
        None => Err(format!("{address} did not answer like a web server.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_are_plain_http_one_one() {
        let get = head("10.0.0.5", 1025, &Request { method: "get".into(), path: "v1/trigger/next".into(), body: String::new() });
        assert!(get.starts_with("GET /v1/trigger/next HTTP/1.1\r\nHost: 10.0.0.5:1025\r\n"));
        assert!(get.ends_with("\r\n\r\n"));
        let post = head("h", 1, &Request { method: "POST".into(), path: "/x".into(), body: "{}".into() });
        assert!(post.contains("Content-Length: 2\r\n") && post.ends_with("\r\n\r\n{}"));
    }

    #[test]
    fn the_status_line_is_read() {
        assert_eq!(status("HTTP/1.1 204 No Content\r\n\r\n"), Some(204));
        assert_eq!(status("nonsense"), None);
    }
}
