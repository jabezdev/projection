use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

use super::*;
use crate::link::LinkState;

type Log = Arc<Mutex<Vec<String>>>;

async fn projector(password: Option<&'static str>) -> (u16, Log) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let log: Log = Arc::default();
    let seen = log.clone();
    tokio::spawn(async move {
        let power = Arc::new(Mutex::new("0".to_string()));
        while let Ok((stream, _)) = listener.accept().await {
            let (seen, power) = (seen.clone(), power.clone());
            tokio::spawn(async move {
                let (read, mut write) = stream.into_split();
                let greeting = if password.is_some() { "PJLINK 1 498e4a67\r" } else { "PJLINK 0\r" };
                write.write_all(greeting.as_bytes()).await.unwrap();
                let mut lines = BufReader::new(read).split(b'\r');
                let expected = password.map(|p| protocol::prefix("498e4a67", p)).unwrap_or_default();
                while let Ok(Some(raw)) = lines.next_segment().await {
                    let line = String::from_utf8_lossy(&raw).to_string();
                    let Some(body) = line.strip_prefix(&expected).filter(|b| b.starts_with("%1")) else {
                        write.write_all(b"PJLINK ERRA\r").await.unwrap();
                        return;
                    };
                    seen.lock().unwrap().push(body.to_string());
                    let (name, argument) = body[2..].split_once(' ').unwrap();
                    let answer = match (name, argument) {
                        ("POWR", "?") => format!("%1POWR={}\r", power.lock().unwrap()),
                        ("POWR", value) => {
                            *power.lock().unwrap() = value.to_string();
                            "%1POWR=OK\r".to_string()
                        }
                        ("AVMT", "?") => "%1AVMT=30\r".to_string(),
                        ("AVMT", _) => "%1AVMT=OK\r".to_string(),
                        ("LAMP", _) => "%1LAMP=1500 1\r".to_string(),
                        ("ERST", _) => "%1ERST=000000\r".to_string(),
                        ("NAME", _) => "%1NAME=Hall\r".to_string(),
                        (other, _) => format!("%1{other}=ERR1\r"),
                    };
                    write.write_all(answer.as_bytes()).await.unwrap();
                }
            });
        }
    });
    (port, log)
}

async fn until(link: &ProjectorLink, done: impl Fn(&ProjectorStatus) -> bool) -> ProjectorStatus {
    for _ in 0..200 {
        let status = link.status();
        if done(&status) {
            return status;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("never reached the expected state: {:?}", link.status());
}

fn target(port: u16, password: &str) -> Target {
    Target { host: "127.0.0.1".into(), port, password: password.into() }
}

#[tokio::test]
async fn reads_status_and_switches_on() {
    let (port, log) = projector(None).await;
    let link = ProjectorLink::spawn(target(port, ""));
    let status = until(&link, |s| s.health.state == LinkState::Connected).await;
    assert_eq!((status.power, status.name.as_str(), status.lamp_hours, status.blanked), (Power::Standby, "Hall", Some(1500), Some(false)));

    link.send(ProjectorCommand::Power(true));
    until(&link, |s| s.power == Power::On).await;
    assert!(log.lock().unwrap().iter().any(|line| line == "%1POWR 1"));
}

#[tokio::test]
async fn authenticates_with_the_documented_digest() {
    let (port, _log) = projector(Some("secret")).await;
    let good = ProjectorLink::spawn(target(port, "secret"));
    until(&good, |s| s.health.state == LinkState::Connected).await;
    let missing = ProjectorLink::spawn(target(port, ""));
    let status = until(&missing, |s| s.health.state == LinkState::Failed).await;
    assert!(status.health.message.contains("password"));
    let wrong = ProjectorLink::spawn(target(port, "nope"));
    until(&wrong, |s| s.health.state == LinkState::Failed).await;
}

#[tokio::test]
async fn an_unreachable_projector_fails_politely() {
    let port = {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        listener.local_addr().unwrap().port()
    };
    let link = ProjectorLink::spawn(target(port, ""));
    let status = until(&link, |s| s.health.state == LinkState::Failed).await;
    assert!(status.health.message.starts_with("Cannot reach the projector"));
    link.send(ProjectorCommand::Blank(true));
}
