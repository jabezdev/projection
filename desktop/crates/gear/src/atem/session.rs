use std::collections::VecDeque;
use std::time::{Duration, Instant};

use tokio::net::UdpSocket;
use tokio::sync::{mpsc, watch};
use tokio::time::timeout;

use super::packet::{self, flag};
use super::send::AtemCommand;
use super::state::{learn, AtemStatus};
use crate::link::Health;

const HELLO_TRIES: usize = 3;
const HELLO_WAIT: Duration = Duration::from_secs(1);
const SILENCE: Duration = Duration::from_secs(5);
const RESEND_AFTER: Duration = Duration::from_millis(300);
const RESENDS: u8 = 3;
const TICK: Duration = Duration::from_millis(100);

struct Outgoing {
    id: u16,
    bytes: Vec<u8>,
    sent: Instant,
    tries: u8,
}

async fn connect(host: &str, port: u16) -> Result<(UdpSocket, u16), String> {
    let unreachable = || format!("Cannot reach the ATEM at {host}. Check the address, and that this computer is on the switcher's network.");
    let socket = UdpSocket::bind("0.0.0.0:0").await.map_err(|e| e.to_string())?;
    socket.connect((host, port)).await.map_err(|_| unreachable())?;
    let mut buffer = [0u8; 2048];
    for _ in 0..HELLO_TRIES {
        socket.send(&packet::hello()).await.map_err(|_| unreachable())?;
        let Ok(Ok(read)) = timeout(HELLO_WAIT, socket.recv(&mut buffer)).await else { continue };
        let Some((header, payload)) = packet::parse(&buffer[..read]) else { continue };
        if packet::is_hello_reply(&header, payload) {
            socket.send(&packet::ack(header.session, 0)).await.map_err(|e| e.to_string())?;
            return Ok((socket, header.session));
        }
    }
    Err(unreachable())
}

pub async fn run(host: &str, port: u16, commands: &mut mpsc::Receiver<AtemCommand>, status: &watch::Sender<AtemStatus>) -> Result<(), String> {
    let (socket, session) = connect(host, port).await?;
    while commands.try_recv().is_ok() {}
    status.send_modify(|s| *s = AtemStatus { health: Health::connecting("Connected, reading the switcher."), ..AtemStatus::default() });
    let mut outbox: VecDeque<Outgoing> = VecDeque::new();
    let mut next_id: u16 = 1;
    let mut heard = Instant::now();
    let mut buffer = [0u8; 2048];
    let mut tick = tokio::time::interval(TICK);
    loop {
        tokio::select! {
            read = socket.recv(&mut buffer) => {
                let read = read.map_err(|e| format!("The connection to the ATEM broke ({e})."))?;
                heard = Instant::now();
                let Some((header, payload)) = packet::parse(&buffer[..read]) else { continue };
                if header.flags & flag::ACK_REQUEST != 0 {
                    socket.send(&packet::ack(session, header.id)).await.map_err(|e| e.to_string())?;
                }
                if header.flags & flag::ACK_REPLY != 0 {
                    if let Some(at) = outbox.iter().position(|o| o.id == header.ack) {
                        outbox.drain(..=at);
                    }
                }
                status.send_modify(|s| {
                    for (name, data) in packet::commands(payload) {
                        if learn(s, &name, data) {
                            s.health = Health::connected("Connected to the ATEM.");
                        }
                    }
                });
            }
            command = commands.recv() => {
                let Some(command) = command else { return Ok(()) };
                let id = next_id;
                next_id = if next_id >= 0x7fff { 1 } else { next_id + 1 };
                let bytes = packet::build(flag::ACK_REQUEST, session, 0, id, &command.bytes());
                socket.send(&bytes).await.map_err(|e| e.to_string())?;
                outbox.push_back(Outgoing { id, bytes, sent: Instant::now(), tries: 0 });
            }
            _ = tick.tick() => {
                if heard.elapsed() > SILENCE {
                    return Err("The ATEM stopped answering.".into());
                }
                for pending in outbox.iter_mut().filter(|o| o.sent.elapsed() > RESEND_AFTER) {
                    if pending.tries >= RESENDS {
                        return Err("The ATEM stopped answering.".into());
                    }
                    pending.tries += 1;
                    pending.sent = Instant::now();
                    let mut again = pending.bytes.clone();
                    again[0] |= flag::RETRANSMIT << 3;
                    socket.send(&again).await.map_err(|e| e.to_string())?;
                }
            }
        }
    }
}
