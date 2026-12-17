use std::path::Path;
use std::sync::Arc;
use std::thread;

use core_engine::EngineEvent;
use tauri::Manager;
use tokio::sync::broadcast::error::RecvError;

use super::{Channels, NoticeAction, StartupNotice};
use crate::system::recovery::{restore_commands, Previous, Recovery};
use crate::Db;

pub(super) fn restore_last_service(app: &tauri::App, dir: &Path, db: &Db, channels: &Channels, consent: &str) -> std::io::Result<Vec<StartupNotice>> {
    let (recovery, previous) = Recovery::start(dir);
    let unclean = !matches!(previous, Previous::Clean);
    if unclean {
        match crate::system::backup::snapshot_after_crash(&*db.lock().map_err(std::io::Error::other)?, dir) {
            Ok(path) => log::info!("Kept a copy of the library after the crash at {}", path.display()),
            Err(e) => log::warn!("Copying the library after the crash: {e:#}"),
        }
    }
    let warning = match previous {
        Previous::Clean => None,
        Previous::Restore(state) => match state.service_id.as_deref().map(|id| load_live(db, id)) {
            Some(Ok(service)) => {
                log::warn!("Previous run ended unexpectedly; reopening {} at its last cue", service.service.title);
                for command in restore_commands(&state, &service) {
                    let _ = channels.engine.command(command);
                }
                Some(StartupNotice::new(
                    "PALTO closed unexpectedly",
                    format!("\u{201c}{}\u{201d} was reopened at the cue that was on air. Media is paused and the screens stay hidden until you show them.", service.service.title),
                    "Check the cue in the lyrics column, then show the screens and resume media when you are ready.",
                ))
            }
            _ => Some(StartupNotice::new(
                "PALTO closed unexpectedly",
                "The service that was on air could not be reopened, so no service is loaded.",
                "Open the service from the service list at the top of the left column, then cue where you left off.",
            )),
        },
        Previous::RepeatedCrash => {
            log::warn!("Previous run crashed right after a recovery; not restoring again");
            Some(StartupNotice::new(
                "PALTO closed unexpectedly twice in a row",
                "The last service was not reopened automatically, in case something in it caused the crash.",
                "Open the service from the service list at the top of the left column. If it happens again, send the log folder to whoever supports PALTO.",
            ).with(NoticeAction::Logs))
        }
        Previous::Crashed => Some(StartupNotice::new(
            "PALTO closed unexpectedly last time",
            "No service was on air, so there was nothing to restore.",
            "Nothing needs fixing. If this keeps happening, send the log folder to whoever supports PALTO.",
        ).with(NoticeAction::Logs)),
    };

    let recovery = Arc::new(recovery);
    app.manage(recovery.clone());
    record_on_air_state(recovery, channels)?;
    let report = crate::system::crash::startup(&crate::system::logging::logs_dir(), unclean, consent, crate::now_ms());
    Ok(warning.into_iter().chain(report).collect())
}

fn record_on_air_state(recovery: Arc<Recovery>, channels: &Channels) -> std::io::Result<()> {
    let mut events = channels.events.subscribe();
    let snapshot = channels.snapshot.clone();
    thread::Builder::new().name("recovery".into()).spawn(move || loop {
        match events.blocking_recv() {
            Ok(EngineEvent::ServiceChanged { .. } | EngineEvent::ProgramChanged { .. }) | Err(RecvError::Lagged(_)) => {
                let current = snapshot.read().expect("snapshot lock poisoned").clone();
                recovery.observe(&current);
            }
            Ok(_) => {}
            Err(RecvError::Closed) => break,
        }
    })?;
    Ok(())
}

fn load_live(db: &Db, id: &str) -> anyhow::Result<protocol::LiveService> {
    let db = db.lock()?;
    let service = db.service(id)?.ok_or_else(|| anyhow::anyhow!("service {id} not found"))?;
    db.resolve_service(&service)
}
