use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;

use crate::http::{json_error, respond, Request, MAX_BODY, READ_TIMEOUT};

pub(super) const IDLE: Duration = Duration::from_secs(20);

#[derive(Debug)]
pub(super) struct Reply {
    pub status: &'static str,
    pub body: Vec<u8>,
}

pub(super) fn ok(body: Value) -> Reply {
    Reply { status: "200 OK", body: body.to_string().into_bytes() }
}

pub(super) fn done() -> Reply {
    ok(json!({ "ok": true }))
}

pub(super) fn refuse(status: &'static str, message: &str) -> Reply {
    Reply { status, body: json_error(message) }
}

pub(super) fn bad(message: &str) -> Reply {
    refuse("400 Bad Request", message)
}

pub(super) async fn send(stream: &mut TcpStream, reply: Reply) -> anyhow::Result<()> {
    respond(stream, reply.status, "application/json", &reply.body).await
}

pub(super) async fn take_head(stream: &mut TcpStream, request: &Request) -> anyhow::Result<()> {
    let mut head = vec![0u8; request.head_len];
    tokio::time::timeout(READ_TIMEOUT, stream.read_exact(&mut head)).await??;
    Ok(())
}

pub(super) fn length_of(request: &Request) -> usize {
    request.header("content-length").and_then(|v| v.parse().ok()).unwrap_or(0)
}

pub(super) async fn json_body<T: DeserializeOwned>(stream: &mut TcpStream, request: &Request) -> anyhow::Result<Result<T, Reply>> {
    take_head(stream, request).await?;
    let length = length_of(request);
    if length > MAX_BODY {
        return Ok(Err(refuse("413 Payload Too Large", "That is too much to send at once")));
    }
    let mut body = vec![0u8; length];
    tokio::time::timeout(READ_TIMEOUT, stream.read_exact(&mut body)).await??;
    Ok(serde_json::from_slice(&body).map_err(|_| bad("PALTO did not understand that")))
}

pub(super) fn client_id(text: &str) -> Result<String, Reply> {
    if (8..=40).contains(&text.len()) && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        Ok(text.to_string())
    } else {
        Err(bad("This page lost its identity. Reload it."))
    }
}

pub(super) fn percent_decode(text: &str) -> String {
    crate::api::percent_decode(text)
}
