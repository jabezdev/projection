use serde::{Deserialize, Serialize};

pub const INPUT_BINDINGS_VERSION: u32 = 3;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum InputAction {
    Next,
    Previous,
    NextItem,
    PreviousItem,
    Live,
    Black,
    Clear,
    Logo,
    PlayPause,
    Stop,
    ClearAll,
    ClearSlide,
    ClearBackground,
    ClearAudio,
    ClearMessages,
    ClearGraphics,
    RestoreClears,
    Freeze,
    ObsStartStream,
    ObsStopStream,
    ObsStartRecording,
    ObsStopRecording,
    ProjectorsOn,
    ProjectorsOff,
    ProjectorsBlank,
    ProjectorsUnblank,
    AtemCut,
    AtemAuto,
    LightsOff,
}

impl InputAction {
    pub const ALL: [InputAction; 29] = [
        InputAction::Next,
        InputAction::Previous,
        InputAction::NextItem,
        InputAction::PreviousItem,
        InputAction::Live,
        InputAction::Black,
        InputAction::Clear,
        InputAction::Logo,
        InputAction::PlayPause,
        InputAction::Stop,
        InputAction::ClearAll,
        InputAction::ClearSlide,
        InputAction::ClearBackground,
        InputAction::ClearAudio,
        InputAction::ClearMessages,
        InputAction::ClearGraphics,
        InputAction::RestoreClears,
        InputAction::Freeze,
        InputAction::ObsStartStream,
        InputAction::ObsStopStream,
        InputAction::ObsStartRecording,
        InputAction::ObsStopRecording,
        InputAction::ProjectorsOn,
        InputAction::ProjectorsOff,
        InputAction::ProjectorsBlank,
        InputAction::ProjectorsUnblank,
        InputAction::AtemCut,
        InputAction::AtemAuto,
        InputAction::LightsOff,
    ];
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MidiMessage {
    Note,
    Control,
    Program,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(tag = "device", rename_all = "snake_case")]
pub enum InputTrigger {
    Key {
        key: String,
        #[serde(default)]
        ctrl: bool,
        #[serde(default)]
        alt: bool,
        #[serde(default)]
        shift: bool,
    },
    Midi { message: MidiMessage, channel: u8, number: u8 },
    StreamDeck { button: u8 },
}

impl InputTrigger {
    pub fn key(key: &str) -> Self {
        InputTrigger::Key { key: key.into(), ctrl: false, alt: false, shift: false }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InputBinding {
    pub trigger: InputTrigger,
    pub action: InputAction,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct InputBindings {
    pub version: u32,
    pub bindings: Vec<InputBinding>,
}

impl Default for InputBindings {
    fn default() -> Self {
        let keys = [
            ("ArrowRight", InputAction::Next),
            ("Space", InputAction::Next),
            ("PageDown", InputAction::Next),
            ("ArrowLeft", InputAction::Previous),
            ("PageUp", InputAction::Previous),
            ("ArrowDown", InputAction::NextItem),
            ("ArrowUp", InputAction::PreviousItem),
            ("Escape", InputAction::Live),
            ("b", InputAction::Black),
            (".", InputAction::Black),
            ("c", InputAction::Clear),
            ("l", InputAction::Logo),
            ("p", InputAction::PlayPause),
        ];
        let bindings = keys.into_iter().map(|(key, action)| InputBinding { trigger: InputTrigger::key(key), action }).chain(layer_bindings()).collect();
        Self { version: INPUT_BINDINGS_VERSION, bindings }
    }
}

fn layer_bindings() -> Vec<InputBinding> {
    let keys = [
        ("F1", false, InputAction::ClearAll),
        ("F1", true, InputAction::RestoreClears),
        ("F2", false, InputAction::ClearSlide),
        ("F3", false, InputAction::ClearBackground),
        ("F4", false, InputAction::ClearAudio),
        ("F5", false, InputAction::ClearMessages),
        ("F6", false, InputAction::ClearGraphics),
        ("F8", false, InputAction::Freeze),
    ];
    keys.into_iter()
        .map(|(key, shift, action)| InputBinding { trigger: InputTrigger::Key { key: key.into(), ctrl: false, alt: false, shift }, action })
        .collect()
}

impl InputBindings {
    pub fn upgrade(&mut self) -> bool {
        if self.version >= INPUT_BINDINGS_VERSION {
            return false;
        }
        for binding in layer_bindings() {
            let taken = self.bindings.iter().any(|b| b.trigger == binding.trigger || b.action == binding.action);
            if !taken {
                self.bindings.push(binding);
            }
        }
        self.version = INPUT_BINDINGS_VERSION;
        true
    }

    pub fn action_for(&self, trigger: &InputTrigger) -> Option<InputAction> {
        self.bindings.iter().find(|b| &b.trigger == trigger).map(|b| b.action)
    }

    pub fn validate(&self) -> Result<(), String> {
        for (index, binding) in self.bindings.iter().enumerate() {
            if self.bindings[..index].iter().any(|b| b.trigger == binding.trigger) {
                return Err("The same key or button is bound twice".into());
            }
            if let InputTrigger::Midi { channel, number, .. } = binding.trigger {
                if !(1..=16).contains(&channel) || number > 127 {
                    return Err("MIDI channels are 1–16 and numbers 0–127".into());
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_map_covers_the_roadmap_keys() {
        let map = InputBindings::default();
        map.validate().unwrap();
        assert_eq!(map.action_for(&InputTrigger::key("ArrowRight")), Some(InputAction::Next));
        assert_eq!(map.action_for(&InputTrigger::key("Space")), Some(InputAction::Next));
        assert_eq!(map.action_for(&InputTrigger::key("ArrowLeft")), Some(InputAction::Previous));
        assert_eq!(map.action_for(&InputTrigger::key("PageDown")), Some(InputAction::Next), "presenter clickers");
        assert_eq!(map.action_for(&InputTrigger::key("b")), Some(InputAction::Black));
        let ctrl_b = InputTrigger::Key { key: "b".into(), ctrl: true, alt: false, shift: false };
        assert_eq!(map.action_for(&ctrl_b), None, "modifiers must match");
    }

    #[test]
    fn older_maps_gain_the_layer_keys_without_losing_their_own() {
        let mut map = InputBindings { version: 1, bindings: vec![InputBinding { trigger: InputTrigger::key("F2"), action: InputAction::Black }] };
        assert!(map.upgrade());
        map.validate().unwrap();
        assert_eq!(map.action_for(&InputTrigger::key("F2")), Some(InputAction::Black));
        assert_eq!(map.action_for(&InputTrigger::key("F1")), Some(InputAction::ClearAll));
        assert!(!map.bindings.iter().any(|b| b.action == InputAction::ClearSlide));
        assert!(!map.upgrade());
    }

    #[test]
    fn triggers_have_a_stable_wire_format() {
        let midi = InputTrigger::Midi { message: MidiMessage::Note, channel: 1, number: 60 };
        assert_eq!(serde_json::to_value(&midi).unwrap(), serde_json::json!({"device": "midi", "message": "note", "channel": 1, "number": 60}));
        let key: InputTrigger = serde_json::from_str(r#"{"device":"key","key":"b"}"#).unwrap();
        assert_eq!(key, InputTrigger::key("b"));
    }

    #[test]
    fn duplicate_triggers_are_rejected() {
        let mut map = InputBindings::default();
        map.bindings.push(InputBinding { trigger: InputTrigger::key("b"), action: InputAction::Logo });
        assert!(map.validate().is_err());
    }
}
