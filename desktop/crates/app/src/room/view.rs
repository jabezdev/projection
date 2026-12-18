use std::sync::Arc;

use network_server::mdns;
use room::audience::AudienceView;
use room::chat::Message;
use room::inbox::Upload;
use room::{Room, Summary};
use serde::Serialize;

use crate::settings::ConfigStore;

#[derive(Serialize)]
pub struct Phone {
    id: String,
    name: String,
}

#[derive(Serialize)]
pub struct RoomView {
    summary: Summary,
    chat: Vec<Message>,
    uploads: Vec<Upload>,
    audience: AudienceView,
    phones: Vec<Phone>,
}

pub fn view(room: &Room, pairing: &network_server::pairing::Pairing) -> RoomView {
    room.read(|s| RoomView {
        summary: Summary { unread: s.chat.unread(), uploads: s.inbox.count(), questions: s.audience.waiting(), last_message: s.chat.latest_unread().map(|m| (m.name.clone(), m.text.clone())) },
        chat: s.chat.all(),
        uploads: s.inbox.list(),
        audience: s.audience.for_operator(),
        phones: pairing.devices().into_iter().map(|d| Phone { id: d.id, name: d.name }).collect(),
    })
}

#[derive(Serialize)]
pub struct GuestView {
    id: String,
    label: String,
    url: Option<String>,
    qr_svg: Option<String>,
    expires_ms: i64,
    max_files: u32,
    used: u32,
}

#[derive(Serialize)]
pub struct FollowView {
    name: String,
    address: String,
    enabled: bool,
}

#[derive(Serialize)]
pub struct RoomSettings {
    lan_enabled: bool,
    congregation: bool,
    urls: Vec<String>,
    name_url: Option<String>,
    qr_svg: Option<String>,
    guests: Vec<GuestView>,
    following: Option<FollowView>,
    follow_state: room::follow::Status,
}

fn base_url(config: &ConfigStore) -> Option<(String, u16)> {
    let port = config.get().ws_port;
    mdns::lan_addresses().first().map(|ip| (format!("http://{ip}:{port}"), port))
}

pub fn settings(room: &Arc<Room>, config: &ConfigStore, follow: room::follow::Status) -> RoomSettings {
    let config_now = config.get();
    let base = base_url(config).map(|(base, _)| base);
    let (key, congregation, guests, following) = room.read(|s| (s.saved.key.clone(), s.saved.congregation, s.saved.guests.clone(), s.saved.following.clone()));
    let urls: Vec<String> = mdns::lan_addresses().into_iter().map(|ip| format!("http://{ip}:{}/room/{key}", config_now.ws_port)).collect();
    RoomSettings {
        lan_enabled: config_now.lan_enabled,
        congregation,
        qr_svg: urls.first().and_then(|url| network_server::qr_svg(url)),
        name_url: Some(format!("http://{}:{}/room/{key}", mdns::HOSTNAME, config_now.ws_port)),
        urls,
        guests: guests
            .into_iter()
            .map(|g| {
                let url = base.as_ref().map(|base| format!("{base}/guest/{}", g.token));
                GuestView { qr_svg: url.as_deref().and_then(network_server::qr_svg), url, id: g.id, label: g.label, expires_ms: g.expires_ms, max_files: g.max_files, used: g.used }
            })
            .collect(),
        following: following.map(|f| FollowView { name: f.name, address: f.address, enabled: f.enabled }),
        follow_state: follow,
    }
}
