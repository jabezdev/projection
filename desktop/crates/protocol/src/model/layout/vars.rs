use std::collections::BTreeMap;

use crate::{LiveService, ProgramState, SessionItemKind};

pub type Vars = BTreeMap<String, String>;

fn authors(names: &[crate::model::Author]) -> String {
    names.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", ")
}

pub fn vars_put(vars: &mut Vars, key: &str, value: impl Into<String>) {
    vars.insert(key.into(), value.into());
}

fn step_text(item: &crate::SessionItem, step: usize) -> Option<String> {
    match &item.kind {
        SessionItemKind::Text { steps, .. } => steps.get(step).cloned(),
        _ => None,
    }
}

fn notes_for(live: &LiveService, item_id: &str, step: Option<usize>) -> String {
    let Some(item) = live.service.items.iter().find(|i| i.id == item_id) else { return String::new() };
    let slide_note = match (&item.content, step) {
        (crate::model::ItemContent::Presentation { notes, .. }, Some(step)) => notes.get(step).map(|n| n.trim()).filter(|n| !n.is_empty()),
        _ => None,
    };
    slide_note.or(item.notes.as_deref().map(str::trim).filter(|n| !n.is_empty())).unwrap_or_default().to_string()
}

pub fn program_vars(program: &ProgramState, service: Option<&LiveService>) -> Vars {
    let mut vars = Vars::new();
    vars_put(&mut vars, "slide", program.active_text.as_str());
    vars_put(&mut vars, "message", program.stage.message.as_str());
    for key in ["notes", "slide.image", "next.image"] {
        vars_put(&mut vars, key, "");
    }
    let Some(live) = service else { return vars };
    vars_put(&mut vars, "service.title", live.service.title.as_str());
    vars_put(&mut vars, "service.leader", live.service.leader.clone().unwrap_or_default());
    let cueable: Vec<_> = live.items.iter().filter(|i| !matches!(i.kind, SessionItemKind::Section {})).collect();
    vars_put(&mut vars, "item.count", cueable.len().to_string());
    let Some(item) = program.active_item_id.as_deref().and_then(|id| live.item(id)) else { return vars };
    vars_put(&mut vars, "item.title", item.title.clone().unwrap_or_default());
    if let Some(n) = cueable.iter().position(|i| i.id == item.id) {
        vars_put(&mut vars, "item.number", (n + 1).to_string());
    }
    if let Some(next) = program.next_item_id.as_deref().and_then(|id| live.item(id)) {
        vars_put(&mut vars, "next.item", next.title.clone().unwrap_or_default());
    }
    if let Some(song) = &item.song {
        vars_put(&mut vars, "song.title", song.title.as_str());
        vars_put(&mut vars, "song.authors", authors(&song.credits.authors));
        vars_put(&mut vars, "song.copyright", song.credits.copyright.clone().unwrap_or_default());
        vars_put(&mut vars, "song.ccli", song.credits.ccli.clone().unwrap_or_default());
    }
    let step = program.active_step_index.map(|s| s as usize);
    vars_put(&mut vars, "notes", notes_for(live, &item.id, step));
    if let SessionItemKind::Presentation { path, slides, .. } = &item.kind {
        let at = |n: usize| slides.get(n).cloned();
        vars_put(&mut vars, "slide.image", at(step.unwrap_or(0)).unwrap_or_else(|| path.clone()));
        vars_put(&mut vars, "next.image", at(step.unwrap_or(0) + 1).unwrap_or_default());
        vars_put(&mut vars, "slide.number", (step.unwrap_or(0) + 1).to_string());
        vars_put(&mut vars, "slide.count", slides.len().max(1).to_string());
    }
    if let SessionItemKind::Text { steps, .. } = &item.kind {
        vars_put(&mut vars, "slide.count", steps.len().to_string());
        if let Some(step) = step {
            vars_put(&mut vars, "slide.number", (step + 1).to_string());
            vars_put(&mut vars, "next.slide", step_text(item, step + 1).unwrap_or_default());
        }
    }
    vars
}
