use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const LIMIT: usize = 64 * 1024;
const WAIT: Duration = Duration::from_secs(5);
const DEFAULT_PORT: u16 = 8080;

pub fn address_of(text: &str) -> Result<String, String> {
    let text = text.trim().trim_start_matches("http://").trim_start_matches("ws://").trim_end_matches('/');
    if text.is_empty() || text.contains(['/', ' ', '@', '?']) || text.contains("://") {
        return Err("Type the address shown on the other computer, for example 192.168.1.20:8080".into());
    }
    let (host, port) = match text.rsplit_once(':') {
        Some((host, port)) if !host.is_empty() => (host, port.parse::<u16>().map_err(|_| "The port must be a number from 1024 to 65535")?),
        _ => (text, DEFAULT_PORT),
    };
    if port < 1024 {
        return Err("The port must be a number from 1024 to 65535".into());
    }
    Ok(format!("{host}:{port}"))
}

async fn call(address: &str, method: &str, path: &str, body: &str) -> Result<(u16, Value), String> {
    let work = async {
        let mut stream = TcpStream::connect(address).await.map_err(|e| format!("Cannot reach {address}: {e}"))?;
        let request = format!("{method} {path} HTTP/1.1\r\nHost: {address}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        stream.write_all(request.as_bytes()).await.map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        stream.take(LIMIT as u64).read_to_end(&mut bytes).await.map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(&bytes);
        let status = text.split(' ').nth(1).and_then(|s| s.parse().ok()).ok_or("That address did not answer like PALTO")?;
        let json = text.split("\r\n\r\n").nth(1).and_then(|b| serde_json::from_str(b).ok()).unwrap_or(Value::Null);
        Ok((status, json))
    };
    tokio::time::timeout(WAIT, work).await.map_err(|_| format!("{address} did not answer. Check the address and that network access is on there."))?
}

pub async fn pair(address: &str, code: &str, name: &str) -> Result<String, String> {
    let body = serde_json::json!({ "code": code.trim(), "name": name }).to_string();
    let (status, json) = call(address, "POST", "/api/pair", &body).await?;
    match (status, json.get("token").and_then(Value::as_str)) {
        (200, Some(token)) => Ok(token.to_string()),
        _ => Err(json.get("error").and_then(Value::as_str).unwrap_or("The other computer refused to pair").to_string()),
    }
}

pub async fn ping(address: &str, token: &str) -> Result<String, String> {
    let (status, json) = call(address, "GET", &format!("/api/check?token={token}"), "").await?;
    if json.get("app").and_then(Value::as_str) != Some("palto") {
        return Err("That address is not a PALTO computer".into());
    }
    if status == 401 {
        return Err("The other computer no longer knows this one. Pair again.".into());
    }
    Ok(json.get("name").and_then(Value::as_str).unwrap_or("PALTO").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_cleaned_and_checked() {
        assert_eq!(address_of("192.168.1.20:8080").unwrap(), "192.168.1.20:8080");
        assert_eq!(address_of(" http://palto.local:9000/ ").unwrap(), "palto.local:9000");
        assert_eq!(address_of("192.168.1.20").unwrap(), "192.168.1.20:8080");
        assert!(address_of("").is_err());
        assert!(address_of("host:80").is_err());
        assert!(address_of("host:abc").is_err());
        assert!(address_of("https://example.com/path").is_err());
        assert!(address_of("a b").is_err());
    }

    #[tokio::test]
    async fn a_silent_address_gives_a_clear_error() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap().to_string();
        drop(listener);
        let error = pair(&address, "123456", "Back room").await.unwrap_err();
        assert!(error.contains("Cannot reach"), "{error}");
    }
}
