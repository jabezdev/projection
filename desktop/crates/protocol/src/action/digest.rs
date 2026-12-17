use serde::{Deserialize, Serialize};

use crate::{Cleared, DisplayMode, EngineSnapshot};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StateDigest {
    pub service: Option<String>,
    pub item_id: Option<String>,
    pub item: Option<String>,
    pub next_item: Option<String>,
    pub text: String,
    pub black: bool,
    pub logo: bool,
    pub frozen: bool,
    pub cleared: Cleared,
    pub media: Option<MediaDigest>,
    pub music: bool,
    pub stage_message: String,
    pub timer_ms: Option<i64>,
    pub version: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaDigest {
    pub paused: bool,
    pub position_ms: u64,
    pub duration_ms: Option<u64>,
}

pub fn is_black(display: DisplayMode, cleared: Cleared) -> bool {
    display == DisplayMode::Black || (cleared.background && cleared.slide && cleared.graphics)
}

impl StateDigest {
    pub fn of(snapshot: &EngineSnapshot, now_ms: i64) -> Self {
        let program = &snapshot.program_state;
        let title = |id: &Option<String>| {
            let service = snapshot.service.as_ref()?;
            let item = service.item(id.as_deref()?)?;
            Some(item.title.clone().or_else(|| item.song.as_ref().map(|s| s.title.clone())).unwrap_or_default())
        };
        Self {
            service: snapshot.service.as_ref().map(|s| s.service.title.clone()),
            item_id: program.active_item_id.clone(),
            item: title(&program.active_item_id),
            next_item: title(&program.next_item_id),
            text: program.active_text.clone(),
            black: is_black(program.display, program.cleared),
            logo: program.display == DisplayMode::Logo,
            frozen: program.frozen,
            cleared: program.cleared,
            media: snapshot.playback.as_ref().map(|p| MediaDigest { paused: p.paused, position_ms: p.position_ms, duration_ms: p.duration_ms }),
            music: snapshot.music.as_ref().is_some_and(|m| !m.paused),
            stage_message: program.stage.message.clone(),
            timer_ms: program.stage.timer.map(|t| t.remaining_at(now_ms)),
            version: snapshot.version,
        }
    }
}
