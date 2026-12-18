use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use futures_util::StreamExt;
use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::address::{Address, DEFAULT_PORT};

const SERVICE: &str = "_palto._tcp.local.";
const BROWSE: Duration = Duration::from_millis(1500);
const CONNECT: Duration = Duration::from_millis(400);
const MANUAL_CONNECT: Duration = Duration::from_secs(3);
const READ: Duration = Duration::from_secs(1);
const PROBES_AT_ONCE: usize = 48;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Found {
    pub name: String,
    pub address: String,
    pub url: String,
}

pub async fn check(address: &Address) -> Option<Found> {
    let target = format!("{}:{}", address.host, address.port);
    let mut stream = tokio::time::timeout(MANUAL_CONNECT, TcpStream::connect(&target)).await.ok()?.ok()?;
    probe(&mut stream, address).await
}

async fn probe_ip(ip: Ipv4Addr, port: u16) -> Option<Found> {
    let mut stream = tokio::time::timeout(CONNECT, TcpStream::connect((ip, port))).await.ok()?.ok()?;
    probe(&mut stream, &Address { host: ip.to_string(), port }).await
}

async fn probe(stream: &mut TcpStream, address: &Address) -> Option<Found> {
    let request = format!("GET /api/check HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n");
    let mut response = Vec::new();
    tokio::time::timeout(READ, async {
        stream.write_all(request.as_bytes()).await?;
        stream.read_to_end(&mut response).await
    })
    .await
    .ok()?
    .ok()?;
    parse_check(&String::from_utf8_lossy(&response), address)
}

pub fn parse_check(response: &str, address: &Address) -> Option<Found> {
    let body = response.split_once("\r\n\r\n")?.1;
    let json: serde_json::Value = serde_json::from_str(body).ok()?;
    if json["app"] != "palto" {
        return None;
    }
    let name = json["name"].as_str().filter(|name| !name.is_empty()).map_or_else(|| address.host.clone(), String::from);
    Some(Found { name, address: address.to_string(), url: address.url() })
}

async fn browse() -> Vec<Address> {
    let Ok(daemon) = mdns_sd::ServiceDaemon::new() else { return Vec::new() };
    let Ok(receiver) = daemon.browse(SERVICE) else {
        let _ = daemon.shutdown();
        return Vec::new();
    };
    let mut found = Vec::new();
    let deadline = tokio::time::Instant::now() + BROWSE;
    while let Ok(Ok(event)) = tokio::time::timeout_at(deadline, receiver.recv_async()).await {
        if let mdns_sd::ServiceEvent::ServiceResolved(info) = event {
            if let Some(ip) = info.get_addresses_v4().into_iter().next() {
                found.push(Address { host: ip.to_string(), port: info.get_port() });
            }
        }
    }
    let _ = daemon.stop_browse(SERVICE);
    let _ = daemon.shutdown();
    found
}

pub fn neighbours(own: &[Ipv4Addr]) -> Vec<Ipv4Addr> {
    let mut networks = HashSet::new();
    own.iter()
        .filter(|ip| networks.insert([ip.octets()[0], ip.octets()[1], ip.octets()[2]]))
        .flat_map(|ip| {
            let [a, b, c, _] = ip.octets();
            (1..=254u8).map(move |d| Ipv4Addr::new(a, b, c, d))
        })
        .filter(|ip| !own.contains(ip))
        .collect()
}

fn own_addresses() -> Vec<Ipv4Addr> {
    if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|interface| !interface.is_loopback())
        .filter_map(|interface| match interface.ip() {
            IpAddr::V4(ip) if ip.is_private() => Some(ip),
            _ => None,
        })
        .collect()
}

pub async fn scan() -> Vec<Found> {
    let mut found = Vec::new();
    for address in browse().await {
        found.extend(check(&address).await);
    }
    if found.is_empty() {
        let candidates = neighbours(&own_addresses());
        found = futures_util::stream::iter(candidates).map(|ip| probe_ip(ip, DEFAULT_PORT)).buffer_unordered(PROBES_AT_ONCE).filter_map(|found| async { found }).collect().await;
    }
    found.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.address.cmp(&b.address)));
    found.dedup_by(|a, b| a.address == b.address);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here() -> Address {
        Address { host: "192.168.1.20".into(), port: 8080 }
    }

    #[test]
    fn palto_answers_are_recognised() {
        let response = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"app\":\"palto\",\"name\":\"Church PC\",\"paired\":false}";
        let found = parse_check(response, &here()).unwrap();
        assert_eq!((found.name.as_str(), found.url.as_str()), ("Church PC", "http://192.168.1.20:8080/"));
    }

    #[test]
    fn other_web_servers_are_not_palto() {
        assert!(parse_check("HTTP/1.1 200 OK\r\n\r\n<html></html>", &here()).is_none());
        assert!(parse_check("HTTP/1.1 200 OK\r\n\r\n{\"app\":\"router\"}", &here()).is_none());
        assert!(parse_check("HTTP/1.1 403 Forbidden\r\n\r\nTurn on network access in PALTO", &here()).is_none());
    }

    #[test]
    fn every_other_address_on_the_phones_network_is_tried_once() {
        let own = [Ipv4Addr::new(192, 168, 1, 7), Ipv4Addr::new(192, 168, 1, 9), Ipv4Addr::new(10, 0, 0, 3)];
        let tried = neighbours(&own);
        assert_eq!(tried.len(), 252 + 253);
        assert!(!tried.contains(&own[0]) && !tried.contains(&own[2]));
        assert!(tried.contains(&Ipv4Addr::new(192, 168, 1, 20)) && tried.contains(&Ipv4Addr::new(10, 0, 0, 20)));
    }
}
