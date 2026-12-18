use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;
use crate::link::LinkState;

async fn server(status_line: &'static str) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = seen.clone();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let log = log.clone();
            tokio::spawn(async move {
                let mut bytes = vec![0u8; 2048];
                let read = stream.read(&mut bytes).await.unwrap_or(0);
                let text = String::from_utf8_lossy(&bytes[..read]).to_string();
                log.lock().unwrap().push(text.lines().next().unwrap_or_default().to_string());
                let _ = stream.write_all(format!("HTTP/1.1 {status_line}\r\nContent-Length: 0\r\n\r\n").as_bytes()).await;
            });
        }
    });
    (port, seen)
}

async fn until(link: &PresenterLink, done: impl Fn(&PresenterStatus) -> bool) -> PresenterStatus {
    for _ in 0..200 {
        let status = link.status();
        if done(&status) {
            return status;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("never reached the expected state: {:?}", link.status());
}

fn target(kind: Kind, port: u16) -> Target {
    Target { name: "Hall".into(), enabled: true, kind, host: "127.0.0.1".into(), port, ..Target::default() }
}

#[tokio::test]
async fn a_propresenter_target_is_probed_then_stepped() {
    let (port, seen) = server("200 OK").await;
    let link = PresenterLink::spawn(target(Kind::ProPresenter, port));
    until(&link, |s| s.health.state == LinkState::Connected).await;
    link.send(PresenterCommand::Next);
    link.send(PresenterCommand::Previous);
    link.send(PresenterCommand::Clear);
    for _ in 0..100 {
        if seen.lock().unwrap().len() >= 4 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let lines = seen.lock().unwrap().clone();
    assert_eq!(lines, ["GET /version HTTP/1.1", "GET /v1/trigger/next HTTP/1.1", "GET /v1/trigger/previous HTTP/1.1", "GET /v1/clear/layer/slide HTTP/1.1"]);
}

#[tokio::test]
async fn a_custom_target_sends_what_was_typed_and_an_error_status_is_reported() {
    let (port, seen) = server("404 Not Found").await;
    let mut custom = target(Kind::Custom, port);
    custom.next = Request { method: "GET".into(), path: "/slide/next".into(), body: String::new() };
    let link = PresenterLink::spawn(custom);
    link.send(PresenterCommand::Next);
    link.send(PresenterCommand::Previous);
    let status = until(&link, |s| s.health.state == LinkState::Failed).await;
    assert!(status.health.message.contains("404"));
    assert_eq!(seen.lock().unwrap().as_slice(), ["GET /slide/next HTTP/1.1"], "an empty request is skipped");
}

#[tokio::test]
async fn a_presenter_that_is_not_running_fails_politely_and_never_blocks() {
    let port = {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        listener.local_addr().unwrap().port()
    };
    let link = PresenterLink::spawn(target(Kind::OpenLp, port));
    let status = until(&link, |s| s.health.state == LinkState::Failed).await;
    assert!(status.health.message.starts_with("Cannot reach"));
    for _ in 0..100 {
        link.send(PresenterCommand::Next);
    }
}
