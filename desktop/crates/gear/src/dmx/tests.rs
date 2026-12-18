use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::UdpSocket;

use super::*;
use crate::link::LinkState;

fn settings() -> DmxSettings {
    DmxSettings {
        enabled: true,
        scenes: vec![
            Scene { name: "Worship".into(), levels: vec![Level { channel: 1, value: 200 }], fade_ms: 0 },
            Scene { name: "Slow".into(), levels: vec![Level { channel: 1, value: 100 }], fade_ms: 300 },
        ],
        ..DmxSettings::default()
    }
}

async fn listener() -> (UdpSocket, SocketAddr) {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let address = socket.local_addr().unwrap();
    (socket, address)
}

async fn first_channel(socket: &UdpSocket, wanted: impl Fn(u8) -> bool) -> u8 {
    let mut buffer = [0u8; 1024];
    for _ in 0..100 {
        let read = tokio::time::timeout(Duration::from_secs(2), socket.recv(&mut buffer)).await.expect("no packet").unwrap();
        if buffer[..8] == *b"Art-Net\0" && read == 18 + 512 && wanted(buffer[18]) {
            return buffer[18];
        }
    }
    panic!("never saw the expected level");
}

#[test]
fn the_destination_defaults_to_broadcast_and_rejects_names() {
    let mut s = settings();
    assert_eq!(output::destination(&s).unwrap().to_string(), "255.255.255.255:6454");
    s.protocol = Protocol::Sacn;
    assert_eq!(output::destination(&s).unwrap().to_string(), "239.255.0.1:5568");
    s.host = "lights.local".into();
    assert!(output::destination(&s).is_err());
    let link = DmxLink::spawn(s);
    assert_eq!(link.status().health.state, LinkState::Failed);
    link.send(DmxCommand::Blackout);
}

#[tokio::test]
async fn a_scene_goes_out_at_once_and_blackout_clears_it() {
    let (socket, address) = listener().await;
    let link = DmxLink::spawn_to(settings(), address);
    first_channel(&socket, |level| level == 0).await;
    link.send(DmxCommand::Scene("Worship".into()));
    first_channel(&socket, |level| level == 200).await;
    assert_eq!(link.status().scene.as_deref(), Some("Worship"));
    link.send(DmxCommand::Blackout);
    first_channel(&socket, |level| level == 0).await;
    assert_eq!(link.status().scene, None);
}

#[tokio::test]
async fn a_fade_passes_through_the_middle_and_an_unknown_scene_is_reported() {
    let (socket, address) = listener().await;
    let link = DmxLink::spawn_to(settings(), address);
    link.send(DmxCommand::Scene("Slow".into()));
    let middle = first_channel(&socket, |level| level > 10 && level < 90).await;
    assert!(middle > 10);
    first_channel(&socket, |level| level == 100).await;
    link.send(DmxCommand::Scene("Missing".into()));
    for _ in 0..100 {
        if link.status().problem.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(link.status().problem.as_deref(), Some("There is no lighting scene called Missing."));
}
