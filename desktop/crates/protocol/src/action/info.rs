use serde::Serialize;
use serde_json::{json, Map, Value};

use super::{Access, Action};

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActionGroup {
    Go,
    Screen,
    Media,
    Stage,
    Graphics,
    Macros,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct Param {
    pub name: &'static str,
    pub number: bool,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct ActionInfo {
    pub id: &'static str,
    pub label: &'static str,
    pub group: ActionGroup,
    pub access: Access,
    pub stateful: bool,
    pub params: &'static [Param],
}

const fn text(name: &'static str) -> Param {
    Param { name, number: false }
}

const fn number(name: &'static str) -> Param {
    Param { name, number: true }
}

const ITEM: &[Param] = &[text("item_id")];
const INDEX: &[Param] = &[number("index")];
const ITEM_INDEX: &[Param] = &[text("item_id"), number("index")];
const TEXT: &[Param] = &[text("text")];
const SECONDS: &[Param] = &[number("seconds")];
const ITEM_CUE: &[Param] = &[text("item_id"), text("cue_id")];
const MACRO: &[Param] = &[text("macro_id")];

const fn press(id: &'static str, label: &'static str, group: ActionGroup, access: Access) -> ActionInfo {
    ActionInfo { id, label, group, access, stateful: false, params: &[] }
}

const fn state(id: &'static str, label: &'static str, group: ActionGroup, access: Access) -> ActionInfo {
    ActionInfo { id, label, group, access, stateful: true, params: &[] }
}

const fn with(id: &'static str, label: &'static str, group: ActionGroup, access: Access, params: &'static [Param]) -> ActionInfo {
    ActionInfo { id, label, group, access, stateful: false, params }
}

impl Action {
    pub fn info(&self) -> ActionInfo {
        use ActionGroup::*;
        use Access::*;
        match self {
            Action::Next => press("next", "Next slide", Go, Navigate),
            Action::Previous => press("previous", "Previous slide", Go, Navigate),
            Action::NextItem => press("next_item", "Next item", Go, Navigate),
            Action::PreviousItem => press("previous_item", "Previous item", Go, Navigate),
            Action::GoToItem { .. } => with("go_to_item", "Go to item", Go, Navigate, ITEM),
            Action::GoToStep { .. } => with("go_to_step", "Go to slide number", Go, Navigate, INDEX),
            Action::Cue { .. } => with("cue", "Show a slide of an item", Go, Navigate, ITEM_INDEX),
            Action::Live => press("live", "Back to live", Screen, Operate),
            Action::Black { .. } => state("black", "Black", Screen, Operate),
            Action::Logo { .. } => state("logo", "Logo", Screen, Operate),
            Action::Freeze { .. } => state("freeze", "Freeze outputs", Screen, Operate),
            Action::ClearAll { .. } => state("clear_all", "Clear text and graphics", Screen, Operate),
            Action::ClearSlide { .. } => state("clear_slide", "Clear text", Screen, Operate),
            Action::ClearBackground { .. } => state("clear_background", "Clear background", Screen, Operate),
            Action::ClearAudio { .. } => state("clear_audio", "Clear audio", Screen, Operate),
            Action::ClearMessages { .. } => state("clear_messages", "Clear messages", Screen, Operate),
            Action::ClearGraphics { .. } => state("clear_graphics", "Clear graphics", Screen, Operate),
            Action::ClearLowerThird { .. } => state("clear_lower_third", "Clear lower third", Screen, Operate),
            Action::ClearOverlays { .. } => state("clear_overlays", "Clear overlays", Screen, Operate),
            Action::RestoreClears => press("restore_clears", "Restore last clear", Screen, Operate),
            Action::Play => press("play", "Play media", Media, Navigate),
            Action::Pause => press("pause", "Pause media", Media, Navigate),
            Action::PlayPause => press("play_pause", "Play or pause media", Media, Navigate),
            Action::Stop => press("stop", "Stop media", Media, Navigate),
            Action::StopMusic => press("stop_music", "Stop the music", Media, Operate),
            Action::StageMessage { .. } => with("stage_message", "Show a stage message", Stage, Operate, TEXT),
            Action::ClearStageMessage => press("clear_stage_message", "Clear the stage message", Stage, Operate),
            Action::TimerStart { .. } => with("timer_start", "Start the stage timer", Stage, Operate, SECONDS),
            Action::TimerPause => press("timer_pause", "Pause the stage timer", Stage, Operate),
            Action::TimerResume => press("timer_resume", "Resume the stage timer", Stage, Operate),
            Action::TimerAdjust { .. } => with("timer_adjust", "Adjust the stage timer", Stage, Operate, SECONDS),
            Action::TimerClear => press("timer_clear", "Clear the stage timer", Stage, Operate),
            Action::ShowEmphasis { .. } => with("show_emphasis", "Show a graphic", Graphics, Operate, ITEM_CUE),
            Action::HideEmphasis => press("hide_emphasis", "Hide the graphic", Graphics, Operate),
            Action::RunMacro { .. } => with("run_macro", "Run a macro", Macros, Operate, MACRO),
            Action::StopMacros => press("stop_macros", "Stop running macros", Macros, Operate),
        }
    }

    fn samples() -> Vec<Action> {
        let on = || None;
        vec![
            Action::Next,
            Action::Previous,
            Action::NextItem,
            Action::PreviousItem,
            Action::GoToItem { item_id: String::new() },
            Action::GoToStep { index: 0 },
            Action::Cue { item_id: String::new(), index: 0 },
            Action::Live,
            Action::Black { on: on() },
            Action::Logo { on: on() },
            Action::Freeze { on: on() },
            Action::ClearAll { on: on() },
            Action::ClearSlide { on: on() },
            Action::ClearBackground { on: on() },
            Action::ClearAudio { on: on() },
            Action::ClearMessages { on: on() },
            Action::ClearGraphics { on: on() },
            Action::ClearLowerThird { on: on() },
            Action::ClearOverlays { on: on() },
            Action::RestoreClears,
            Action::Play,
            Action::Pause,
            Action::PlayPause,
            Action::Stop,
            Action::StopMusic,
            Action::StageMessage { text: String::new() },
            Action::ClearStageMessage,
            Action::TimerStart { seconds: 0 },
            Action::TimerPause,
            Action::TimerResume,
            Action::TimerAdjust { seconds: 0 },
            Action::TimerClear,
            Action::ShowEmphasis { item_id: String::new(), cue_id: String::new() },
            Action::HideEmphasis,
            Action::RunMacro { macro_id: String::new() },
            Action::StopMacros,
        ]
    }

    pub fn from_parts(name: &str, args: &[Value]) -> Result<Action, String> {
        let (base, suffix) = match name.trim_matches('/').rsplit_once('/') {
            Some((base, tail @ ("on" | "off"))) => (base, Some(tail == "on")),
            _ => (name.trim_matches('/'), None),
        };
        let id = canonical(base);
        let info = catalog().into_iter().find(|info| info.id == id).ok_or_else(|| format!("{base} is not an action. See the list of actions."))?;
        let mut fields = Map::new();
        fields.insert("action".into(), json!(info.id));
        match suffix {
            Some(on) if info.stateful => {
                fields.insert("on".into(), json!(on));
            }
            Some(_) => return Err(format!("{} has no on or off; it just runs", info.id)),
            None => {}
        }
        if args.len() > info.params.len() && !(info.params.is_empty()) {
            return Err(format!("{} takes {} value{}", info.id, info.params.len(), if info.params.len() == 1 { "" } else { "s" }));
        }
        for (index, param) in info.params.iter().enumerate() {
            let value = args.get(index).ok_or_else(|| format!("{} needs {}", info.id, param.name.replace('_', " ")))?;
            fields.insert(param.name.into(), coerce(value, param.number, param.name)?);
        }
        serde_json::from_value(Value::Object(fields)).map_err(|e| e.to_string())
    }
}

fn coerce(value: &Value, number: bool, name: &str) -> Result<Value, String> {
    if !number {
        return Ok(match value {
            Value::String(_) => value.clone(),
            other => Value::String(other.to_string().trim_matches('"').to_string()),
        });
    }
    let parsed = match value {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    };
    parsed.filter(|n| n.is_finite() && n.fract() == 0.0).map(|n| json!(n as i64)).ok_or_else(|| format!("{} must be a whole number", name.replace('_', " ")))
}

fn canonical(name: &str) -> &str {
    match name {
        "prev" => "previous",
        "clear" => "clear_slide",
        "prev_item" => "previous_item",
        other => other,
    }
}

pub fn catalog() -> Vec<ActionInfo> {
    Action::samples().iter().map(Action::info).collect()
}
