mod access;
mod digest;
mod info;
mod resolve;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

pub use access::{access_of_command, Access, Origin, Role};
pub use digest::StateDigest;
pub use info::{catalog, ActionGroup, ActionInfo};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    Next,
    Previous,
    NextItem,
    PreviousItem,
    GoToItem { item_id: String },
    GoToStep { index: u32 },
    Cue { item_id: String, index: u32 },
    Live,
    Black { #[serde(default, skip_serializing_if = "Option::is_none")] on: Option<bool> },
    Logo { #[serde(default, skip_serializing_if = "Option::is_none")] on: Option<bool> },
    Freeze { #[serde(default, skip_serializing_if = "Option::is_none")] on: Option<bool> },
    ClearAll { #[serde(default, skip_serializing_if = "Option::is_none")] on: Option<bool> },
    #[serde(alias = "clear")]
    ClearSlide { #[serde(default, skip_serializing_if = "Option::is_none")] on: Option<bool> },
    ClearBackground { #[serde(default, skip_serializing_if = "Option::is_none")] on: Option<bool> },
    ClearAudio { #[serde(default, skip_serializing_if = "Option::is_none")] on: Option<bool> },
    ClearMessages { #[serde(default, skip_serializing_if = "Option::is_none")] on: Option<bool> },
    ClearGraphics { #[serde(default, skip_serializing_if = "Option::is_none")] on: Option<bool> },
    ClearLowerThird { #[serde(default, skip_serializing_if = "Option::is_none")] on: Option<bool> },
    ClearOverlays { #[serde(default, skip_serializing_if = "Option::is_none")] on: Option<bool> },
    RestoreClears,
    Play,
    Pause,
    PlayPause,
    Stop,
    StopMusic,
    StageMessage { text: String },
    ClearStageMessage,
    TimerStart { seconds: u32 },
    TimerPause,
    TimerResume,
    TimerAdjust { seconds: i32 },
    TimerClear,
    ShowEmphasis { item_id: String, cue_id: String },
    HideEmphasis,
    RunMacro { macro_id: String },
    StopMacros,
}

impl Action {
    pub fn is_macro(&self) -> bool {
        matches!(self, Action::RunMacro { .. } | Action::StopMacros)
    }

    pub fn id(&self) -> &'static str {
        self.info().id
    }

    pub fn describe(&self) -> String {
        let serde_json::Value::Object(fields) = serde_json::to_value(self).unwrap_or_default() else { return self.id().into() };
        let rest: Vec<String> = fields
            .iter()
            .filter(|(name, _)| name.as_str() != "action")
            .map(|(_, value)| match value {
                serde_json::Value::String(text) => text.clone(),
                serde_json::Value::Bool(on) => if *on { "on" } else { "off" }.into(),
                other => other.to_string(),
            })
            .collect();
        if rest.is_empty() { self.id().into() } else { format!("{} {}", self.id(), rest.join(" ")) }
    }
}
