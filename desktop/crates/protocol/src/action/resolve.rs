use super::digest::is_black;
use super::Action;
use crate::{DisplayMode, EngineCommand, EngineSnapshot, Layer, MediaAction, TimerAction};

fn flip(wanted: Option<bool>, now: bool, command: EngineCommand) -> Vec<EngineCommand> {
    match wanted {
        Some(on) if on == now => Vec::new(),
        _ => vec![command],
    }
}

fn layer(wanted: Option<bool>, snapshot: &EngineSnapshot, layer: Layer) -> Vec<EngineCommand> {
    flip(wanted, snapshot.program_state.cleared.get(layer), EngineCommand::ClearLayer { layer })
}

impl Action {
    pub fn commands(&self, snapshot: &EngineSnapshot) -> Result<Vec<EngineCommand>, String> {
        let program = &snapshot.program_state;
        let transport = |action: MediaAction, applies: fn(bool) -> bool| match &snapshot.playback {
            Some(playback) if applies(playback.paused) => vec![EngineCommand::Media { session_id: None, action }],
            _ => Vec::new(),
        };
        Ok(match self {
            Action::Next => vec![EngineCommand::Next],
            Action::Previous => vec![EngineCommand::Prev],
            Action::NextItem => vec![EngineCommand::NextItem],
            Action::PreviousItem => vec![EngineCommand::PrevItem],
            Action::GoToItem { item_id } => vec![EngineCommand::GoToItem { item_id: item_id.clone() }],
            Action::GoToStep { index } => vec![EngineCommand::GoToStep { index: *index }],
            Action::Cue { item_id, index } => vec![EngineCommand::Cue { item_id: item_id.clone(), index: *index }],
            Action::Live => vec![EngineCommand::SetDisplay { display: DisplayMode::Live }],
            Action::Black { on } => flip(*on, is_black(program.display, program.cleared), EngineCommand::ToggleBlack),
            Action::Logo { on } => {
                let showing = program.display == DisplayMode::Logo;
                match (on.unwrap_or(!showing), showing) {
                    (true, false) => vec![EngineCommand::SetDisplay { display: DisplayMode::Logo }],
                    (false, true) => vec![EngineCommand::SetDisplay { display: DisplayMode::Live }],
                    _ => Vec::new(),
                }
            }
            Action::Freeze { on } => {
                let frozen = on.unwrap_or(!program.frozen);
                if frozen == program.frozen { Vec::new() } else { vec![EngineCommand::SetFrozen { frozen }] }
            }
            Action::ClearAll { on } => {
                let cleared = program.cleared;
                flip(*on, cleared.slide && cleared.graphics && !cleared.background, EngineCommand::ClearAll)
            }
            Action::ClearSlide { on } => layer(*on, snapshot, Layer::Slide),
            Action::ClearBackground { on } => layer(*on, snapshot, Layer::Background),
            Action::ClearAudio { on } => layer(*on, snapshot, Layer::Audio),
            Action::ClearMessages { on } => layer(*on, snapshot, Layer::Messages),
            Action::ClearGraphics { on } => layer(*on, snapshot, Layer::Graphics),
            Action::ClearLowerThird { on } => layer(*on, snapshot, Layer::LowerThird),
            Action::ClearOverlays { on } => layer(*on, snapshot, Layer::Overlays),
            Action::RestoreClears => vec![EngineCommand::RestoreClears],
            Action::Play => transport(MediaAction::Play, |paused| paused),
            Action::Pause => transport(MediaAction::Pause, |paused| !paused),
            Action::PlayPause => match &snapshot.playback {
                Some(playback) => vec![EngineCommand::Media { session_id: None, action: if playback.paused { MediaAction::Play } else { MediaAction::Pause } }],
                None => Vec::new(),
            },
            Action::Stop => transport(MediaAction::Stop, |_| true),
            Action::StopMusic => vec![EngineCommand::CloseMusic],
            Action::StageMessage { text } => vec![EngineCommand::SetStageMessage { text: text.clone() }],
            Action::ClearStageMessage => vec![EngineCommand::SetStageMessage { text: String::new() }],
            Action::TimerStart { seconds } => vec![EngineCommand::StageTimer { action: TimerAction::Start { duration_ms: u64::from(*seconds) * 1000 } }],
            Action::TimerPause => vec![EngineCommand::StageTimer { action: TimerAction::Pause }],
            Action::TimerResume => vec![EngineCommand::StageTimer { action: TimerAction::Resume }],
            Action::TimerAdjust { seconds } => vec![EngineCommand::StageTimer { action: TimerAction::Adjust { delta_ms: i64::from(*seconds) * 1000 } }],
            Action::TimerClear => vec![EngineCommand::StageTimer { action: TimerAction::Clear }],
            Action::ShowEmphasis { item_id, cue_id } => vec![EngineCommand::ShowEmphasis { item_id: item_id.clone(), cue_id: cue_id.clone() }],
            Action::HideEmphasis => vec![EngineCommand::HideEmphasis],
            Action::RunMacro { .. } | Action::StopMacros => return Err("Macros are run by PALTO itself".into()),
        })
    }
}
