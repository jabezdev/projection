mod fetch;
mod plan;
mod rss;
mod weather;

use std::collections::HashMap;
use std::time::Duration;

use protocol::model::{ItemContent, Widget, WidgetCache};
use protocol::EngineCommand;
use tauri::Manager;

use crate::{now_ms, AppState, Db};

const POLL: Duration = Duration::from_secs(20);
const FIRST: Duration = Duration::from_secs(3);

pub fn start(app: &tauri::AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let Ok(http) = fetch::client() else { return };
        tokio::time::sleep(FIRST).await;
        let mut tried: HashMap<String, i64> = HashMap::new();
        let mut waiting_refresh = false;
        loop {
            let state = app.state::<AppState>();
            let (widgets, active) = loaded(&state);
            let now = now_ms();
            let due = match state.db.lock() {
                Ok(db) => plan::due(&widgets, |key| db.widget_cache(key), &tried, now).into_iter().map(|(key, widget)| (key, widget.clone())).collect::<Vec<_>>(),
                Err(_) => Vec::new(),
            };
            for (key, widget) in due {
                tried.insert(key.clone(), now);
                match fetch::steps(&http, &state.db, &widget).await {
                    Ok(steps) if !steps.is_empty() => waiting_refresh |= store(&state.db, &key, steps, now),
                    Ok(_) => log::warn!("{} gave nothing to show; keeping the last good value", widget.label()),
                    Err(e) => log::warn!("{} update failed, keeping the last good value: {e:#}", widget.label()),
                }
            }
            if waiting_refresh && !on_air(&state, &active) {
                waiting_refresh = false;
                let _ = state.send(EngineCommand::RefreshService);
            }
            tokio::time::sleep(POLL).await;
        }
    });
}

fn loaded(state: &AppState) -> (Vec<Widget>, Vec<String>) {
    let snapshot = state.snapshot.read().expect("snapshot lock poisoned");
    let Some(live) = snapshot.service.as_ref() else { return (Vec::new(), Vec::new()) };
    let items = live.service.items.iter().filter_map(|item| match &item.content {
        ItemContent::Widget { widget } if widget.is_online() => Some((widget.clone(), item.id.clone())),
        _ => None,
    });
    items.unzip()
}

fn on_air(state: &AppState, widget_items: &[String]) -> bool {
    let snapshot = state.snapshot.read().expect("snapshot lock poisoned");
    snapshot.program_state.active_item_id.as_ref().is_some_and(|id| widget_items.contains(id))
}

fn store(db: &Db, key: &str, steps: Vec<String>, now: i64) -> bool {
    let Ok(db) = db.lock() else { return false };
    let changed = db.widget_cache(key).is_none_or(|old| old.steps != steps);
    if let Err(e) = db.set_widget_cache(key, &WidgetCache { at_ms: now, steps }) {
        log::warn!("Could not save the update: {e:#}");
        return false;
    }
    changed
}
