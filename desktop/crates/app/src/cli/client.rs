use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(5);
const DEFAULT_PORT: u16 = 8080;

pub struct Connection {
    pub host: String,
    pub port: u16,
    pub token: Option<String>,
}

pub trait Backend {
    fn call(&self, method: &str, path: &str, body: Option<&str>) -> Result<(u16, String), String>;
}

pub fn saved_port(data_dir: &Path) -> u16 {
    std::fs::read_to_string(data_dir.join(crate::settings::CONFIG_FILENAME))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|config| config.get("ws_port").and_then(|port| port.as_u64()))
        .and_then(|port| u16::try_from(port).ok())
        .unwrap_or(DEFAULT_PORT)
}

pub fn request_text(method: &str, path: &str, host: &str, token: Option<&str>, body: Option<&str>) -> String {
    let body = body.unwrap_or("");
    let auth = token.map(|t| format!("Authorization: Bearer {t}\r\n")).unwrap_or_default();
    let kind = if method == "POST" { "Content-Type: application/json\r\n" } else { "" };
    format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\n{auth}{kind}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
}

pub fn split_response(raw: &str) -> Result<(u16, String), String> {
    let (head, body) = raw.split_once("\r\n\r\n").ok_or("PALTO sent an answer this program cannot read")?;
    let status = head.split(' ').nth(1).and_then(|code| code.parse().ok()).ok_or("PALTO sent an answer this program cannot read")?;
    Ok((status, body.to_string()))
}

impl Backend for Connection {
    fn call(&self, method: &str, path: &str, body: Option<&str>) -> Result<(u16, String), String> {
        let target = format!("{}:{}", self.host, self.port);
        let address = target.to_socket_addrs().ok().and_then(|mut found| found.next()).ok_or_else(|| format!("{target} is not an address"))?;
        let mut stream = TcpStream::connect_timeout(&address, TIMEOUT).map_err(|_| {
            format!("PALTO is not answering on {target}. Start PALTO on that computer. If you changed its remote port, add --port with the number from Settings, Remote.")
        })?;
        let _ = stream.set_read_timeout(Some(TIMEOUT));
        let _ = stream.set_write_timeout(Some(TIMEOUT));
        stream.write_all(request_text(method, path, &target, self.token.as_deref(), body).as_bytes()).map_err(|e| e.to_string())?;
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw).map_err(|e| format!("PALTO stopped answering: {e}"))?;
        split_response(&String::from_utf8_lossy(&raw))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_carry_the_token_and_body() {
        let text = request_text("POST", "/api/v1/actions", "127.0.0.1:8080", Some("abc"), Some(r#"{"action":"next"}"#));
        assert!(text.starts_with("POST /api/v1/actions HTTP/1.1\r\n"));
        assert!(text.contains("Authorization: Bearer abc\r\n") && text.contains("Content-Type: application/json\r\n") && text.contains("Content-Length: 17\r\n"));
        assert!(text.ends_with("\r\n\r\n{\"action\":\"next\"}"));
        assert!(!request_text("GET", "/x", "h", None, None).contains("Authorization"));
    }

    #[test]
    fn answers_split_into_status_and_body() {
        assert_eq!(split_response("HTTP/1.1 403 Forbidden\r\nX: y\r\n\r\n{\"error\":\"no\"}"), Ok((403, "{\"error\":\"no\"}".into())));
        assert!(split_response("garbage").is_err());
    }

    #[test]
    fn the_port_comes_from_the_saved_settings() {
        let dir = std::env::temp_dir().join(format!("palto-cli-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(saved_port(&dir), DEFAULT_PORT);
        std::fs::write(dir.join(crate::settings::CONFIG_FILENAME), r#"{"ws_port": 9191}"#).unwrap();
        assert_eq!(saved_port(&dir), 9191);
    }
}
