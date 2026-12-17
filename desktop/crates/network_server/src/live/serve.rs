use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use log::{error, info, warn};
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;
use tokio_tungstenite::tungstenite::Message;

use super::page::PAGE;
use super::prefixed::Prefixed;
use super::{Certificate, Hub, MAX_FRAME, SLOTS};
use crate::http::{self, Request};

const HEAD_LIMIT: usize = 16 * 1024;
const STEP: Duration = Duration::from_secs(10);
const RECHECK: Duration = Duration::from_secs(2);
const REBIND: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    pub listening: Option<SocketAddr>,
    pub error: Option<String>,
}

#[derive(Deserialize)]
struct Hello {
    name: String,
    #[serde(default)]
    screen: bool,
}

#[derive(Deserialize)]
struct Incoming {
    hello: Option<Hello>,
}

pub async fn run(hub: Arc<Hub>, mut port: watch::Receiver<Option<u16>>, identity: Certificate, status: Arc<Mutex<Status>>, mut shutdown: watch::Receiver<bool>) -> anyhow::Result<()> {
    let acceptor = identity.acceptor()?;
    loop {
        let wanted = *port.borrow_and_update();
        let listener = match wanted {
            Some(port) => match TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await {
                Ok(listener) => {
                    info!("Phone sender page listening on port {port}");
                    *status.lock().expect("sender status poisoned") = Status { listening: listener.local_addr().ok(), error: None };
                    Some(listener)
                }
                Err(e) => {
                    error!("Phone sender page cannot listen on {port}: {e}");
                    *status.lock().expect("sender status poisoned") = Status { listening: None, error: Some(format!("Port {port} is not available ({e}). Close the program using it.")) };
                    None
                }
            },
            None => {
                *status.lock().expect("sender status poisoned") = Status::default();
                None
            }
        };
        loop {
            tokio::select! {
                _ = shutdown.changed() => return Ok(()),
                changed = port.changed() => {
                    if changed.is_err() {
                        return Ok(());
                    }
                    break;
                }
                _ = tokio::time::sleep(REBIND), if listener.is_none() && wanted.is_some() => break,
                accepted = async { listener.as_ref().expect("guarded").accept().await }, if listener.is_some() => {
                    match accepted {
                        Ok((stream, peer)) => {
                            let (hub, acceptor, changes) = (hub.clone(), acceptor.clone(), port.clone());
                            tokio::spawn(async move {
                                if let Err(e) = connection(stream, acceptor, hub, changes).await {
                                    log::debug!("Sender connection from {peer}: {e:#}");
                                }
                            });
                        }
                        Err(e) => warn!("Accepting a sender connection: {e}"),
                    }
                }
            }
        }
    }
}

async fn read_head<S: AsyncReadExt + Unpin>(stream: &mut S) -> anyhow::Result<(Vec<u8>, Request)> {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 2048];
    loop {
        let read = tokio::time::timeout(STEP, stream.read(&mut chunk)).await??;
        anyhow::ensure!(read > 0, "connection closed");
        buffer.extend_from_slice(&chunk[..read]);
        if let Some(request) = http::parse(&buffer) {
            return Ok((buffer, request.map_err(|e| anyhow::anyhow!(e))?));
        }
        anyhow::ensure!(buffer.len() < HEAD_LIMIT, "request head too large");
    }
}

async fn respond<S: AsyncWriteExt + Unpin>(stream: &mut S, status: &str, content_type: &str, body: &[u8]) -> anyhow::Result<()> {
    let head = format!("HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n", body.len());
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(body).await?;
    stream.shutdown().await?;
    Ok(())
}

fn slot_of(request: &Request, hub: &Hub) -> Option<usize> {
    let slot: usize = request.param("slot")?.parse().ok()?;
    ((1..=SLOTS).contains(&slot) && hub.allows(request.param("key")?)).then_some(slot)
}

async fn connection(stream: TcpStream, acceptor: TlsAcceptor, hub: Arc<Hub>, port: watch::Receiver<Option<u16>>) -> anyhow::Result<()> {
    let mut tls = tokio::time::timeout(STEP, acceptor.accept(stream)).await??;
    let (head, request) = read_head(&mut tls).await?;
    if !hub.enabled() {
        return respond(&mut tls, "403 Forbidden", "text/plain", b"Sending video is turned off in PALTO").await;
    }
    let Some(slot) = slot_of(&request, &hub) else {
        return respond(&mut tls, "403 Forbidden", "text/plain; charset=utf-8", "This link is not valid any more. Scan the code again in PALTO.".as_bytes()).await;
    };
    if request.is_websocket() && request.path == "/ws" {
        return sender(Prefixed::new(head, tls), slot, hub, port).await;
    }
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/send") => respond(&mut tls, "200 OK", "text/html; charset=utf-8", PAGE).await,
        _ => respond(&mut tls, "404 Not Found", "text/plain", b"Not found").await,
    }
}

async fn sender<S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin>(stream: S, slot: usize, hub: Arc<Hub>, mut port: watch::Receiver<Option<u16>>) -> anyhow::Result<()> {
    let config = WebSocketConfig::default().max_message_size(Some(MAX_FRAME)).max_frame_size(Some(MAX_FRAME));
    let socket = tokio_tungstenite::accept_async_with_config(stream, Some(config)).await?;
    let (mut sink, mut source) = socket.split();
    let (mut wanted, _) = hub.watch(slot).ok_or_else(|| anyhow::anyhow!("no such slot"))?;
    sink.send(Message::Text(serde_json::json!({ "send": *wanted.borrow_and_update() }).to_string().into())).await?;
    let mut id = None;
    let mut recheck = tokio::time::interval(RECHECK);
    let result: anyhow::Result<()> = async {
        loop {
            tokio::select! {
                message = source.next() => {
                    match message.transpose()? {
                        None | Some(Message::Close(_)) => break,
                        Some(Message::Text(text)) => {
                            if let Some(hello) = serde_json::from_str::<Incoming>(&text).ok().and_then(|m| m.hello) {
                                let name: String = hello.name.chars().filter(|c| !c.is_control()).take(40).collect();
                                id = hub.join(slot, name, hello.screen);
                            }
                        }
                        Some(Message::Binary(bytes)) => {
                            if id.is_some_and(|id| hub.current(slot, id)) {
                                hub.deliver(slot, &bytes);
                            }
                        }
                        Some(_) => {}
                    }
                }
                changed = wanted.changed() => {
                    changed?;
                    let send = *wanted.borrow_and_update();
                    sink.send(Message::Text(serde_json::json!({ "send": send }).to_string().into())).await?;
                }
                changed = port.changed() => {
                    changed?;
                    if port.borrow().is_none() || !hub.enabled() {
                        break;
                    }
                }
                _ = recheck.tick() => {
                    if id.is_some_and(|id| !hub.current(slot, id)) {
                        break;
                    }
                }
            }
        }
        Ok(())
    }
    .await;
    if let Some(id) = id {
        hub.leave(slot, id);
    }
    let _ = sink.close().await;
    result
}
