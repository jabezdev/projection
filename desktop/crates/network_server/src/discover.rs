use std::net::IpAddr;
use std::time::{Duration, Instant};

use mdns_sd::{ServiceDaemon, ServiceEvent};
use serde::Serialize;

use crate::mdns::{lan_addresses, FEED_SERVICE_TYPE};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Found {
    pub name: String,
    pub address: String,
}

pub fn others(own_port: u16, wait: Duration) -> Vec<Found> {
    let Ok(daemon) = ServiceDaemon::new() else { return Vec::new() };
    let Ok(events) = daemon.browse(FEED_SERVICE_TYPE) else {
        let _ = daemon.shutdown();
        return Vec::new();
    };
    let mine: Vec<IpAddr> = lan_addresses();
    let until = Instant::now() + wait;
    let mut found: Vec<Found> = Vec::new();
    while let Some(left) = until.checked_duration_since(Instant::now()) {
        let Ok(ServiceEvent::ServiceResolved(info)) = events.recv_timeout(left) else { continue };
        let Some(ip) = info.get_addresses_v4().into_iter().next().map(|ip| IpAddr::V4(*ip)) else { continue };
        if info.get_port() == own_port && mine.contains(&ip) {
            continue;
        }
        let name = info.get_property_val_str("name").unwrap_or("PALTO").to_string();
        let address = format!("{ip}:{}", info.get_port());
        if !found.iter().any(|f| f.address == address) {
            found.push(Found { name, address });
        }
    }
    let _ = daemon.shutdown();
    found
}
