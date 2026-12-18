mod congregation;
mod guest;
mod live;
mod phone;
mod reply;
mod sse;
mod upload;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use tokio::net::TcpStream;

use crate::guard::Refusal;
use crate::http::{respond, Request};
use crate::Shared;

pub const ROOM_PREFIX: &str = "/room/";
pub const GUEST_PREFIX: &str = "/guest/";
pub const PHONE_PREFIX: &str = "/api/v1/room/";

pub(crate) fn wants(request: &Request) -> bool {
    [ROOM_PREFIX, GUEST_PREFIX, PHONE_PREFIX].iter().any(|prefix| request.path.starts_with(prefix))
}

pub(crate) async fn serve(mut stream: TcpStream, peer: SocketAddr, request: Request, shared: &Arc<Shared>) -> anyhow::Result<()> {
    let Some(room) = shared.room.as_ref() else {
        return respond(&mut stream, "404 Not Found", "text/plain", b"Not found").await;
    };
    match shared.guard.admit(peer.ip(), Instant::now()) {
        Err(Refusal::Locked) => return respond(&mut stream, "429 Too Many Requests", "text/plain; charset=utf-8", b"Too many wrong links from this phone. Try again in 15 minutes.").await,
        Err(Refusal::Slow) => return respond(&mut stream, "429 Too Many Requests", "text/plain; charset=utf-8", b"Too many requests. Slow down.").await,
        Ok(()) => {}
    }
    let path = request.path.clone();
    if let Some(rest) = path.strip_prefix(PHONE_PREFIX) {
        return phone::serve(stream, peer, request, shared, room, rest.trim_end_matches('/')).await;
    }
    if let Some(rest) = path.strip_prefix(GUEST_PREFIX) {
        let (token, what) = rest.split_once('/').unwrap_or((rest, ""));
        return guest::serve(stream, request, shared, room, token, what.trim_end_matches('/')).await;
    }
    let rest = path.strip_prefix(ROOM_PREFIX).unwrap_or_default();
    let (key, what) = rest.split_once('/').unwrap_or((rest, ""));
    if !room.congregation_open(key) {
        shared.guard.failed(peer.ip(), Instant::now());
        return respond(&mut stream, "404 Not Found", "text/plain; charset=utf-8", b"This link is not open. Scan the code shown in church again.").await;
    }
    congregation::serve(stream, peer, request, shared, room, what.trim_end_matches('/')).await
}
