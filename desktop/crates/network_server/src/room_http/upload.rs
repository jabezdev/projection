use room::inbox::{safe_name, Sender, Upload};
use room::Room;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use super::reply::{bad, length_of, percent_decode, refuse, take_head, Reply, IDLE};
use crate::http::Request;
use crate::now_ms;

const CHUNK: usize = 64 * 1024;

pub(super) async fn receive(stream: &mut TcpStream, request: &Request, room: &Room, from: &str, guest: bool) -> anyhow::Result<Result<Upload, Reply>> {
    let name = percent_decode(request.param("name").unwrap_or_default());
    let length = length_of(request);
    let incoming = match room.write(|s| s.inbox.begin(&safe_name(&name), length as u64)) {
        Ok(incoming) => incoming,
        Err(message) => return Ok(Err(refuse("413 Payload Too Large", &message))),
    };
    if request.header("transfer-encoding").is_some() {
        room.write(|s| s.inbox.abandon(&incoming));
        return Ok(Err(bad("Send the file with a known size")));
    }
    take_head(stream, request).await?;
    let mut head = Vec::with_capacity(16);
    let copied = copy(stream, &incoming.part, length, &mut head).await;
    if let Err(e) = copied {
        room.write(|s| s.inbox.abandon(&incoming));
        return Err(e);
    }
    let finished = room.write(|s| s.inbox.finish(&incoming, &name, length as u64, &head, &Sender { from: from.into(), guest }, now_ms()));
    Ok(finished.map_err(|message| bad(&message)))
}

async fn copy(stream: &mut TcpStream, path: &std::path::Path, length: usize, head: &mut Vec<u8>) -> anyhow::Result<()> {
    let mut file = File::create(path).await?;
    let mut buffer = vec![0u8; CHUNK];
    let mut left = length;
    while left > 0 {
        let want = left.min(CHUNK);
        let read = tokio::time::timeout(IDLE, stream.read(&mut buffer[..want])).await??;
        anyhow::ensure!(read > 0, "the sender stopped before the file was complete");
        if head.len() < 16 {
            head.extend_from_slice(&buffer[..read.min(16 - head.len())]);
        }
        file.write_all(&buffer[..read]).await?;
        left -= read;
    }
    file.flush().await?;
    Ok(())
}
