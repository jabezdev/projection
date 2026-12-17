use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::Message;

use super::*;

#[test]
fn only_the_right_key_is_let_in_and_senders_replace_each_other() {
    let hub = Hub::new();
    assert!(hub.allows(hub.key()) && !hub.allows("guess") && !hub.allows(""));
    assert_eq!(hub.senders().len(), SLOTS);
    let first = hub.join(2, "Pastor".into(), false).unwrap();
    let second = hub.join(2, "Guest laptop".into(), true).unwrap();
    assert!(!hub.current(2, first) && hub.current(2, second));
    hub.leave(2, first);
    assert_eq!(hub.senders()[1], Sender { slot: 2, name: Some("Guest laptop".into()), screen: true }, "the old connection leaving does not remove the new one");
    hub.leave(2, second);
    assert_eq!(hub.senders()[1].name, None);
    assert!(hub.join(0, "x".into(), false).is_none() && hub.join(9, "x".into(), false).is_none());
}

#[test]
fn frames_go_only_to_the_attached_sink_and_the_phone_is_told_when_to_send() {
    let hub = Hub::new();
    let (wanted, sink) = hub.watch(1).unwrap();
    assert!(!*wanted.borrow() && sink.is_none());
    let seen = Arc::new(AtomicUsize::new(0));
    let count = seen.clone();
    hub.deliver(1, &[1, 2, 3]);
    assert_eq!(seen.load(Ordering::SeqCst), 0, "nothing is listening yet");
    hub.attach(1, Arc::new(move |bytes| {
        count.fetch_add(bytes.len(), Ordering::SeqCst);
    }));
    assert!(*wanted.borrow());
    hub.deliver(1, &[1, 2, 3]);
    hub.deliver(2, &[9; 50]);
    assert_eq!(seen.load(Ordering::SeqCst), 3);
    hub.detach(1);
    assert!(!*wanted.borrow());
    hub.deliver(1, &[1, 2, 3]);
    assert_eq!(seen.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn a_phone_connects_over_https_and_its_frames_reach_the_sink() {
    let hub = Hub::new();
    hub.set_enabled(true);
    let identity = Certificate::temporary(vec!["localhost".into()]).unwrap();
    let (port_tx, port_rx) = watch::channel(Some(0u16));
    let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = probe.local_addr().unwrap().port();
    drop(probe);
    port_tx.send_replace(Some(port));
    let (_stop, stop_rx) = watch::channel(false);
    let status = Arc::new(Mutex::new(Status::default()));
    tokio::spawn(run(hub.clone(), port_rx, identity, status.clone(), stop_rx));
    for _ in 0..50 {
        if status.lock().unwrap().listening.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let received = Arc::new(Mutex::new(Vec::<usize>::new()));
    let log = received.clone();
    hub.attach(3, Arc::new(move |bytes| log.lock().unwrap().push(bytes.len())));

    let connector = trusting_connector();
    let tcp = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let tls = connector.connect(rustls::pki_types::ServerName::try_from("localhost").unwrap(), tcp).await.unwrap();
    let url = format!("wss://localhost:{port}/ws?slot=3&key={}", hub.key());
    let (mut socket, _) = tokio_tungstenite::client_async(url, tls).await.unwrap();
    let first = socket.next().await.unwrap().unwrap();
    assert_eq!(first.to_text().unwrap(), r#"{"send":true}"#);
    socket.send(Message::Binary(vec![1; 10].into())).await.unwrap();
    socket.send(Message::Text(r#"{"hello":{"name":"Pastor","screen":false}}"#.to_string().into())).await.unwrap();
    for _ in 0..50 {
        if hub.senders()[2].name.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(hub.senders()[2].name.as_deref(), Some("Pastor"));
    socket.send(Message::Binary(vec![2; 20].into())).await.unwrap();
    for _ in 0..50 {
        if !received.lock().unwrap().is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(received.lock().unwrap().as_slice(), [20], "frames before hello are ignored");
    socket.close(None).await.ok();
    for _ in 0..50 {
        if hub.senders()[2].name.is_none() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(hub.senders()[2].name, None);
}

fn trusting_connector() -> tokio_rustls::TlsConnector {
    use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
    use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
    use rustls::{DigitallySignedStruct, SignatureScheme};

    #[derive(Debug)]
    struct Anything;
    impl ServerCertVerifier for Anything {
        fn verify_server_cert(&self, _: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: &ServerName<'_>, _: &[u8], _: UnixTime) -> Result<ServerCertVerified, rustls::Error> {
            Ok(ServerCertVerified::assertion())
        }
        fn verify_tls12_signature(&self, _: &[u8], _: &CertificateDer<'_>, _: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
            Ok(HandshakeSignatureValid::assertion())
        }
        fn verify_tls13_signature(&self, _: &[u8], _: &CertificateDer<'_>, _: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
            Ok(HandshakeSignatureValid::assertion())
        }
        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            rustls::crypto::ring::default_provider().signature_verification_algorithms.supported_schemes()
        }
    }
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Anything))
        .with_no_client_auth();
    tokio_rustls::TlsConnector::from(Arc::new(config))
}

async fn start(hub: &Arc<Hub>) -> (u16, watch::Sender<Option<u16>>, watch::Sender<bool>) {
    let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = probe.local_addr().unwrap().port();
    drop(probe);
    let (port_tx, port_rx) = watch::channel(Some(port));
    let (stop, stop_rx) = watch::channel(false);
    let status = Arc::new(Mutex::new(Status::default()));
    tokio::spawn(run(hub.clone(), port_rx, Certificate::temporary(vec!["localhost".into()]).unwrap(), status.clone(), stop_rx));
    for _ in 0..50 {
        if status.lock().unwrap().listening.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    (port, port_tx, stop)
}

async fn get(port: u16, target: &str) -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let tcp = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let mut tls = trusting_connector().connect(rustls::pki_types::ServerName::try_from("localhost").unwrap(), tcp).await.unwrap();
    tls.write_all(format!("GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes()).await.unwrap();
    let mut body = Vec::new();
    let _ = tls.read_to_end(&mut body).await;
    String::from_utf8_lossy(&body).into_owned()
}

#[tokio::test]
async fn the_sender_page_needs_the_key_and_the_switch_to_be_on() {
    let hub = Hub::new();
    hub.set_enabled(true);
    let (port, _port, _stop) = start(&hub).await;
    let page = get(port, &format!("/send?slot=2&key={}", hub.key())).await;
    assert!(page.starts_with("HTTP/1.1 200") && page.contains("Send video to PALTO"));
    assert!(get(port, "/send?slot=2&key=wrong").await.starts_with("HTTP/1.1 403"));
    assert!(get(port, &format!("/send?slot=9&key={}", hub.key())).await.starts_with("HTTP/1.1 403"), "there are four slots");
    assert!(get(port, &format!("/other?slot=1&key={}", hub.key())).await.starts_with("HTTP/1.1 404"));
    hub.set_enabled(false);
    assert!(get(port, &format!("/send?slot=2&key={}", hub.key())).await.starts_with("HTTP/1.1 403"));
}
