use std::collections::{HashMap, HashSet};

use core_engine::{EngineCommand, EngineEvent};
use protocol::model::Theme;
use tokio::sync::broadcast::error::RecvError;

use super::Channels;
use crate::Db;

pub(super) fn load(db: &Db, channels: &Channels) -> anyhow::Result<()> {
    let themes = db.lock()?.list_themes()?;
    for theme in themes {
        channels.engine.command(EngineCommand::SaveTheme { theme }).map_err(anyhow::Error::msg)?;
    }
    Ok(())
}

pub(super) fn persist(db: Db, channels: &Channels) {
    let mut events = channels.events.subscribe();
    let stored: HashMap<String, Theme> = db.lock().and_then(|d| d.list_themes()).unwrap_or_default().into_iter().map(|t| (t.id.clone(), t)).collect();
    std::thread::spawn(move || {
        let mut stored = stored;
        let mut seen: HashSet<String> = HashSet::new();
        loop {
            let themes = match events.blocking_recv() {
                Ok(EngineEvent::ThemesChanged { themes, .. }) => themes,
                Ok(_) | Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => break,
            };
            apply(&db, &themes, &mut stored, &mut seen);
        }
    });
}

fn apply(db: &Db, themes: &[Theme], stored: &mut HashMap<String, Theme>, seen: &mut HashSet<String>) {
    let Ok(repo) = db.lock() else { return };
    for theme in themes {
        seen.insert(theme.id.clone());
        if stored.get(&theme.id) == Some(theme) {
            continue;
        }
        match repo.save_theme(theme, crate::now_ms()) {
            Ok(()) => {
                stored.insert(theme.id.clone(), theme.clone());
            }
            Err(e) => log::warn!("Saving theme {}: {e:#}", theme.id),
        }
    }
    let gone: Vec<String> = seen.iter().filter(|id| !themes.iter().any(|t| &t.id == *id)).cloned().collect();
    for id in gone {
        seen.remove(&id);
        stored.remove(&id);
        if let Err(e) = repo.delete_theme(&id) {
            log::warn!("Deleting theme {id}: {e:#}");
        }
    }
}

