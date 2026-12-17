use std::collections::BTreeMap;

use crate::{LiveService, ProgramState, SessionItemKind};

pub type Vars = BTreeMap<String, String>;

fn authors(names: &[crate::model::Author]) -> String {
    names.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", ")
}

fn put(vars: &mut Vars, key: &str, value: impl Into<String>) {
    vars.insert(key.into(), value.into());
}

fn step_text(item: &crate::SessionItem, step: usize) -> Option<String> {
    match &item.kind {
        SessionItemKind::Text { steps, .. } => steps.get(step).cloned(),
        _ => None,
    }
}

pub fn program_vars(program: &ProgramState, service: Option<&LiveService>) -> Vars {
    let mut vars = Vars::new();
    put(&mut vars, "slide", program.active_text.as_str());
    put(&mut vars, "message", program.stage.message.as_str());
    let Some(live) = service else { return vars };
    put(&mut vars, "service.title", live.service.title.as_str());
    put(&mut vars, "service.leader", live.service.leader.clone().unwrap_or_default());
    let cueable: Vec<_> = live.items.iter().filter(|i| !matches!(i.kind, SessionItemKind::Section {})).collect();
    put(&mut vars, "item.count", cueable.len().to_string());
    let Some(item) = program.active_item_id.as_deref().and_then(|id| live.item(id)) else { return vars };
    put(&mut vars, "item.title", item.title.clone().unwrap_or_default());
    if let Some(n) = cueable.iter().position(|i| i.id == item.id) {
        put(&mut vars, "item.number", (n + 1).to_string());
    }
    if let Some(next) = program.next_item_id.as_deref().and_then(|id| live.item(id)) {
        put(&mut vars, "next.item", next.title.clone().unwrap_or_default());
    }
    if let Some(song) = &item.song {
        put(&mut vars, "song.title", song.title.as_str());
        put(&mut vars, "song.authors", authors(&song.credits.authors));
        put(&mut vars, "song.copyright", song.credits.copyright.clone().unwrap_or_default());
        put(&mut vars, "song.ccli", song.credits.ccli.clone().unwrap_or_default());
    }
    let step = program.active_step_index.map(|s| s as usize);
    if let SessionItemKind::Text { steps, .. } = &item.kind {
        put(&mut vars, "slide.count", steps.len().to_string());
        if let Some(step) = step {
            put(&mut vars, "slide.number", (step + 1).to_string());
            put(&mut vars, "next.slide", step_text(item, step + 1).unwrap_or_default());
        }
    }
    vars
}
