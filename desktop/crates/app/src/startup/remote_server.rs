use std::path::Path;
use std::sync::{Arc, RwLock};

use network_server::osc::OscSink;
use network_server::pairing::{self, Pairing};
use network_server::{mdns, RemoteServer};
use tauri::Manager;
use tokio::sync::watch;

use super::Channels;
use crate::settings::AppConfig;
use crate::actions::Dispatcher;
use crate::remote;
use protocol::{Origin, Role};

pub(super) fn start(app: &tauri::App, channels: &Channels, config: &RwLock<AppConfig>, dir: &Path, actions: Dispatcher) {
    let saved = config.read().expect("config lock poisoned").clone();
    let pairing = Arc::new(Pairing::load(dir.join(pairing::FILENAME)));
    let (listen, listen_rx) = watch::channel(remote::listen(&saved));
    let (osc, osc_rx) = watch::channel(remote::osc_listen(&saved));

    let identity = remote::identity();
    let hub = Arc::new(feeds::FeedHub::new());
    let room = Arc::new(room::Room::load(dir));
    let server = RemoteServer::new(listen_rx, Arc::new(actions.clone()), channels.events.clone(), pairing.clone(), identity.clone(), channels.shutdown_rx.clone()).with_pages(hub.pages()).with_room(room.clone());
    crate::room::start(app, room, pairing.clone(), actions.clone(), channels.shutdown_rx.clone());
    app.manage(crate::output::feeds::Feeds(hub));

    let state = remote::RemoteState {
        pairing,
        listen,
        server: server.status(),
        osc,
        osc_status: Arc::default(),
        advertiser: mdns::Advertiser::new(identity),
    };
    let osc_status = state.osc_status.clone();
    state.apply(&saved);
    app.manage(state);

    tauri::async_runtime::spawn(async move {
        if let Err(e) = server.run().await {
            log::error!("Network server failed: {}", e);
        }
    });

    let osc_sink: OscSink = Arc::new(move |from, address, args| match remote::osc_action(address, args) {
        Ok(Some(action)) => {
            let _ = actions.act(action, &Origin::device(format!("OSC {from}"), Role::Operator));
        }
        Ok(None) => {}
        Err(e) => log::debug!("OSC {address}: {e}"),
    });
    tauri::async_runtime::spawn(network_server::osc::run(osc_rx, osc_sink, osc_status, channels.shutdown_rx.clone()));
}
