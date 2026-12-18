use std::time::Duration;

use tokio::net::UdpSocket;
use tokio::sync::mpsc::UnboundedReceiver;

use super::packet::{self, command, flag};
use super::*;

const SESSION: u16 = 0x8123;

fn input(id: u16, name: &str) -> Vec<u8> {
    let mut data = id.to_be_bytes().to_vec();
    let mut long = name.as_bytes().to_vec();
    long.resize(20, 0);
    data.extend(long);
    data.extend_from_slice(b"CAM1");
    command(b"InPr", &data)
}

async fn switcher() -> (u16, UnboundedReceiver<Vec<u8>>) {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let port = socket.local_addr().unwrap().port();
    let (seen, received) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(async move {
        let mut buffer = [0u8; 2048];
        let mut sent = 0u16;
        loop {
            let Ok((read, from)) = socket.recv_from(&mut buffer).await else { return };
            let Some((header, payload)) = packet::parse(&buffer[..read]) else { continue };
            if header.flags & flag::NEW_SESSION != 0 {
                let reply = packet::build(flag::NEW_SESSION, SESSION, 0, 0, &[2, 0, 0, 0, 0, 0, 0, 0]);
                socket.send_to(&reply, from).await.unwrap();
                continue;
            }
            if header.flags & flag::ACK_REPLY != 0 && header.ack == 0 {
                let dump = [command(b"_pin", b"ATEM Test\0"), input(1, "Front"), input(2, "Back"), command(b"PrgI", &[0, 0, 0, 1]), command(b"InCm", &[1, 0, 0, 0])].concat();
                sent += 1;
                socket.send_to(&packet::build(flag::ACK_REQUEST, SESSION, 0, sent, &dump), from).await.unwrap();
                continue;
            }
            if header.flags & flag::ACK_REQUEST != 0 {
                socket.send_to(&packet::ack(SESSION, header.id), from).await.unwrap();
                for (name, data) in packet::commands(payload) {
                    let mut seen_command = name.to_vec();
                    seen_command.extend_from_slice(data);
                    let _ = seen.send(seen_command);
                }
            }
        }
    });
    (port, received)
}

async fn until(link: &AtemLink, done: impl Fn(&AtemStatus) -> bool) -> AtemStatus {
    for _ in 0..200 {
        let status = link.status();
        if done(&status) {
            return status;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("never reached the expected state: {:?}", link.status());
}

#[tokio::test]
async fn handshakes_reads_the_inputs_and_sends_commands() {
    let (port, mut received) = switcher().await;
    let link = AtemLink::spawn("127.0.0.1", port);
    let status = until(&link, |s| s.health.state == LinkState::Connected).await;
    assert_eq!(status.product, "ATEM Test");
    assert_eq!(status.sources.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Front", "Back"]);
    assert_eq!(status.program, Some(1));

    link.send(AtemCommand::Program(2));
    link.send(AtemCommand::Key { keyer: 1, on: true });
    assert_eq!(received.recv().await.unwrap(), [b'C', b'P', b'g', b'I', 0, 0, 0, 2]);
    assert_eq!(received.recv().await.unwrap(), [b'C', b'K', b'O', b'n', 0, 0, 1, 0]);
}

#[tokio::test]
async fn a_switcher_that_is_not_there_fails_politely_and_commands_do_not_block() {
    let port = UdpSocket::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap().port();
    let link = AtemLink::spawn("127.0.0.1", port);
    let status = until(&link, |s| s.health.state == LinkState::Failed).await;
    assert!(status.health.message.starts_with("Cannot reach the ATEM"));
    for _ in 0..100 {
        link.send(AtemCommand::Cut);
    }
}
