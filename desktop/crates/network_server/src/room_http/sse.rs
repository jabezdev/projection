use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use protocol::EngineEvent;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::{broadcast, watch};

const KEEP_ALIVE: Duration = Duration::from_secs(15);
const SETTLE: Duration = Duration::from_millis(80);
pub(super) const MAX_VIEWERS: usize = 150;

static VIEWERS: AtomicUsize = AtomicUsize::new(0);

pub(super) struct Seat;

impl Seat {
    pub(super) fn take() -> Option<Seat> {
        (VIEWERS.fetch_add(1, Ordering::SeqCst) < MAX_VIEWERS).then(|| Seat).or_else(|| {
            VIEWERS.fetch_sub(1, Ordering::SeqCst);
            None
        })
    }
}

impl Drop for Seat {
    fn drop(&mut self) {
        VIEWERS.fetch_sub(1, Ordering::SeqCst);
    }
}

pub(super) async fn run(
    mut stream: TcpStream,
    mut room: watch::Receiver<u64>,
    mut events: broadcast::Receiver<EngineEvent>,
    mut render: impl FnMut(Option<&EngineEvent>) -> Option<String>,
) -> anyhow::Result<()> {
    let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: keep-alive\r\nX-Accel-Buffering: no\r\n\r\n";
    stream.write_all(head.as_bytes()).await?;
    let mut sent = String::new();
    if let Some(first) = render(None) {
        stream.write_all(format!("data: {first}\n\n").as_bytes()).await?;
        sent = first;
    }
    let mut ping = tokio::time::interval(KEEP_ALIVE);
    ping.tick().await;
    let mut scratch = [0u8; 64];
    loop {
        let mut next: Option<String> = None;
        tokio::select! {
            changed = room.changed() => {
                if changed.is_err() { break; }
                next = render(None);
            }
            event = events.recv() => match event {
                Ok(event) => next = render(Some(&event)),
                Err(broadcast::error::RecvError::Lagged(_)) => next = render(None),
                Err(broadcast::error::RecvError::Closed) => break,
            },
            _ = ping.tick() => stream.write_all(b": keep-alive\n\n").await?,
            read = stream.read(&mut scratch) => {
                if read? == 0 { break; }
                continue;
            }
        }
        if next.is_none() {
            continue;
        }
        tokio::time::sleep(SETTLE).await;
        loop {
            match events.try_recv() {
                Ok(event) => next = render(Some(&event)).or(next),
                Err(broadcast::error::TryRecvError::Lagged(_)) => next = render(None).or(next),
                Err(_) => break,
            }
        }
        if room.has_changed().unwrap_or(false) {
            room.borrow_and_update();
            next = render(None).or(next);
        }
        if let Some(payload) = next.filter(|p| *p != sent) {
            stream.write_all(format!("data: {payload}\n\n").as_bytes()).await?;
            sent = payload;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_so_many_viewers_get_a_seat() {
        let seats: Vec<_> = (0..MAX_VIEWERS + 10).filter_map(|_| Seat::take()).collect();
        assert!(seats.len() <= MAX_VIEWERS);
        let taken = seats.len();
        drop(seats);
        assert!(Seat::take().is_some(), "a seat frees up when a viewer leaves ({taken})");
    }
}
