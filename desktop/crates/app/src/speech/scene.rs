use protocol::{EngineSnapshot, SessionItemKind};
use speech::hearing::Scene;
use tauri::Manager;

use crate::AppState;

pub fn verse_of(caption: &str) -> Option<u16> {
    let plain = caption.split(" (").next().unwrap_or(caption);
    let tail = plain.rsplit([':', ' ']).next()?;
    let digits: String = tail.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

pub fn of(snapshot: &EngineSnapshot) -> Scene {
    let program = &snapshot.program_state;
    let Some(item) = program.active_item_id.as_deref().and_then(|id| snapshot.service.as_ref()?.item(id)) else { return Scene::default() };
    let SessionItemKind::Text { steps, captions, .. } = &item.kind else { return Scene::default() };
    Scene {
        key: item.id.clone(),
        steps: if item.song.is_some() { steps.clone() } else { Vec::new() },
        verses: captions.iter().map(|c| verse_of(c)).collect(),
        step: program.active_step_index.unwrap_or(0) as usize,
    }
}

pub fn current(app: &tauri::AppHandle) -> Scene {
    app.state::<AppState>().snapshot.read().map(|s| of(&s)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verse_numbers_come_from_scripture_captions() {
        assert_eq!(verse_of("John 3:16 (KJV)"), Some(16));
        assert_eq!(verse_of("John 3:16 (KJV, ADB1905)"), Some(16));
        assert_eq!(verse_of("Jude 5 (KJV)"), Some(5));
        assert_eq!(verse_of("Psalms 23:1–2 (KJV)"), Some(1));
        assert_eq!(verse_of(""), None);
    }
}
