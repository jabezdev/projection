use serde::{Deserialize, Serialize};

use crate::Action;

pub const INPUT_BINDINGS_VERSION: u32 = 5;

const RESERVED: [(&str, bool); 4] = [("k", true), ("b", true), ("Tab", false), ("F12", false)];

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
    Hid { name: String, report: String },
}

impl InputTrigger {
    pub fn key(key: &str) -> Self {
        InputTrigger::Key { key: key.into(), ctrl: false, alt: false, shift: false }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InputBinding {
    pub trigger: InputTrigger,
    #[serde(flatten)]
    pub action: Action,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct InputBindings {
    pub version: u32,
    pub bindings: Vec<InputBinding>,
}

impl Default for InputBindings {
    fn default() -> Self {
        let keys = [
            ("ArrowRight", Action::Next),
            ("Space", Action::Next),
            ("PageDown", Action::Next),
            ("ArrowLeft", Action::Previous),
            ("PageUp", Action::Previous),
            ("ArrowDown", Action::NextItem),
            ("ArrowUp", Action::PreviousItem),
            ("Escape", Action::Live),
            ("b", Action::Black { on: None }),
            (".", Action::Black { on: None }),
            ("c", Action::ClearSlide { on: None }),
            ("l", Action::Logo { on: None }),
            ("p", Action::PlayPause),
        ];
        let bindings = keys.into_iter().map(|(key, action)| InputBinding { trigger: InputTrigger::key(key), action }).chain(layer_bindings()).collect();
        Self { version: INPUT_BINDINGS_VERSION, bindings }
    }
}

fn layer_bindings() -> Vec<InputBinding> {
    let keys = [
        ("F1", false, Action::ClearAll { on: None }),
        ("F1", true, Action::RestoreClears),
        ("F2", false, Action::ClearSlide { on: None }),
        ("F3", false, Action::ClearBackground { on: None }),
        ("F4", false, Action::ClearAudio { on: None }),
        ("F5", false, Action::ClearMessages { on: None }),
        ("F6", false, Action::ClearGraphics { on: None }),
        ("F7", false, Action::ClearLowerThird { on: None }),
        ("F8", false, Action::Freeze { on: None }),
        ("F9", false, Action::ClearOverlays { on: None }),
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
        let everything = self.version < 3;
        for binding in layer_bindings() {
            let added_later = matches!(binding.action, Action::ClearLowerThird { .. } | Action::ClearOverlays { .. });
            let taken = self.bindings.iter().any(|b| b.trigger == binding.trigger || b.action.id() == binding.action.id());
            if (everything || added_later) && !taken {
                self.bindings.push(binding);
            }
        }
        self.version = INPUT_BINDINGS_VERSION;
        true
    }

    pub fn action_for(&self, trigger: &InputTrigger) -> Option<&Action> {
        self.bindings.iter().find(|b| &b.trigger == trigger).map(|b| &b.action)
    }

    pub fn validate(&self) -> Result<(), String> {
        for (index, binding) in self.bindings.iter().enumerate() {
            if self.bindings[..index].iter().any(|b| b.trigger == binding.trigger) {
                return Err("The same key or button is bound twice".into());
            }
            match &binding.trigger {
                InputTrigger::Midi { channel, number, .. } if !(1..=16).contains(channel) || *number > 127 => {
                    return Err("MIDI channels are 1–16 and numbers 0–127".into());
                }
                InputTrigger::Key { key, ctrl, alt: false, shift: false } if RESERVED.iter().any(|(reserved, needs_ctrl)| reserved == key && needs_ctrl == ctrl) => {
                    return Err(format!("{} is used by PALTO itself. Choose another key.", if *ctrl { format!("Ctrl+{}", key.to_uppercase()) } else { key.clone() }));
                }
                InputTrigger::Hid { name, report } if name.is_empty() || report.is_empty() => return Err("A device button needs its device name and report".into()),
                _ => {}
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
        assert_eq!(map.action_for(&InputTrigger::key("ArrowRight")), Some(&Action::Next));
        assert_eq!(map.action_for(&InputTrigger::key("Space")), Some(&Action::Next));
        assert_eq!(map.action_for(&InputTrigger::key("ArrowLeft")), Some(&Action::Previous));
        assert_eq!(map.action_for(&InputTrigger::key("PageDown")), Some(&Action::Next), "presenter clickers");
        assert_eq!(map.action_for(&InputTrigger::key("b")), Some(&Action::Black { on: None }));
        let ctrl_b = InputTrigger::Key { key: "b".into(), ctrl: true, alt: false, shift: false };
        assert_eq!(map.action_for(&ctrl_b), None, "modifiers must match");
    }

    #[test]
    fn older_maps_gain_the_layer_keys_without_losing_their_own() {
        let mut map = InputBindings { version: 1, bindings: vec![InputBinding { trigger: InputTrigger::key("F2"), action: Action::Black { on: None } }] };
        assert!(map.upgrade());
        map.validate().unwrap();
        assert_eq!(map.action_for(&InputTrigger::key("F2")), Some(&Action::Black { on: None }));
        assert_eq!(map.action_for(&InputTrigger::key("F1")), Some(&Action::ClearAll { on: None }));
        assert!(!map.bindings.iter().any(|b| b.action.id() == "clear_slide"));
        assert!(!map.upgrade());
    }

    #[test]
    fn a_saved_version_three_file_still_loads() {
        let saved = r#"{"version":3,"bindings":[{"trigger":{"device":"key","key":"c"},"action":"clear"},{"trigger":{"device":"midi","message":"note","channel":1,"number":60},"action":"play_pause"}]}"#;
        let mut map: InputBindings = serde_json::from_str(saved).unwrap();
        assert!(map.upgrade());
        assert_eq!(map.action_for(&InputTrigger::key("c")), Some(&Action::ClearSlide { on: None }));
        assert!(serde_json::to_string(&map).unwrap().contains(r#""action":"clear_slide""#));
    }

    #[test]
    fn triggers_have_a_stable_wire_format() {
        let midi = InputTrigger::Midi { message: MidiMessage::Note, channel: 1, number: 60 };
        assert_eq!(serde_json::to_value(&midi).unwrap(), serde_json::json!({"device": "midi", "message": "note", "channel": 1, "number": 60}));
        let key: InputTrigger = serde_json::from_str(r#"{"device":"key","key":"b"}"#).unwrap();
        assert_eq!(key, InputTrigger::key("b"));
        let binding = InputBinding { trigger: InputTrigger::key("b"), action: Action::Black { on: Some(true) } };
        assert_eq!(serde_json::to_value(&binding).unwrap(), serde_json::json!({"trigger": {"device": "key", "key": "b", "ctrl": false, "alt": false, "shift": false}, "action": "black", "on": true}));
    }

    #[test]
    fn duplicate_triggers_and_reserved_keys_are_rejected() {
        let mut map = InputBindings::default();
        map.bindings.push(InputBinding { trigger: InputTrigger::key("b"), action: Action::Logo { on: None } });
        assert!(map.validate().is_err());
        let ctrl_k = InputTrigger::Key { key: "k".into(), ctrl: true, alt: false, shift: false };
        let reserved = InputBindings { version: INPUT_BINDINGS_VERSION, bindings: vec![InputBinding { trigger: ctrl_k, action: Action::Next }] };
        assert!(reserved.validate().unwrap_err().contains("PALTO itself"));
    }
}
