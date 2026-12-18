use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::OutputConfig;

pub type LookChanges = BTreeMap<String, String>;

pub const LOOK_KEYS: [&str; 41] = [
    "font", "size", "weight", "italic", "caps", "color", "align", "vertical", "marginX", "marginY", "lineHeight", "letterSpacing",
    "border", "borderColor", "boxColor", "boxOpacity", "bandMode", "bandColor", "bandOpacity", "bandPadding", "textGradient", "gradientColor", "textIn", "textInMs", "transition", "transitionKind", "transitionEasing", "transitionDirection",
    "textShadow", "shadowSize", "shadowOffsetX", "shadowOffsetY", "shadowColor", "shadowOpacity", "textOutline", "outlineWidth",
    "outlineColor", "textGlow", "glowSize", "glowColor", "glowOpacity",
];

pub const STANDARD_LOOK: &str = "standard";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub changes: LookChanges,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct SongLook {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub changes: LookChanges,
}

fn look(id: &str, name: &str, changes: &[(&str, &str)]) -> Look {
    Look { id: id.into(), name: name.into(), changes: changes.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }
}

pub fn preset_looks() -> Vec<Look> {
    vec![
        look(STANDARD_LOOK, "Standard", &[]),
        look("bold-caps", "Bold caps", &[("weight", "900"), ("caps", "true"), ("size", "6.5"), ("letterSpacing", "1")]),
        look("lower-third", "Lower third", &[("vertical", "bottom"), ("align", "left"), ("size", "4.2"), ("marginY", "6"), ("boxOpacity", "70"), ("boxColor", "#000000")]),
        look("soft-shadow", "Soft shadow", &[("weight", "600"), ("textShadow", "true"), ("shadowSize", "18"), ("shadowOpacity", "90")]),
        look("hymn", "Hymn", &[("font", "Georgia"), ("weight", "400"), ("lineHeight", "1.35"), ("vertical", "center")]),
        look("outlined", "Outlined", &[("textOutline", "true"), ("outlineWidth", "4"), ("caps", "true")]),
    ]
}

fn decode(old: &Value, raw: &str) -> Option<Value> {
    match old {
        Value::Bool(_) => Some(Value::Bool(raw == "true")),
        Value::Number(_) => raw.trim().parse::<f64>().ok().filter(|n| n.is_finite()).and_then(serde_json::Number::from_f64).map(Value::Number),
        Value::String(_) => Some(Value::String(raw.to_string())),
        _ => None,
    }
}

impl OutputConfig {
    pub fn with_changes(&self, changes: &LookChanges) -> OutputConfig {
        if changes.is_empty() {
            return self.clone();
        }
        let Ok(Value::Object(mut map)) = serde_json::to_value(self) else { return self.clone() };
        for (key, raw) in changes.iter().filter(|(k, _)| LOOK_KEYS.contains(&k.as_str())) {
            if let Some(value) = map.get(key).and_then(|old| decode(old, raw)) {
                map.insert(key.clone(), value);
            }
        }
        serde_json::from_value(Value::Object(map)).unwrap_or_else(|_| self.clone())
    }

    pub fn look(&self, id: &str) -> Option<&Look> {
        self.looks.iter().find(|l| l.id == id)
    }

    pub fn for_song(&self, song: Option<&SongLook>) -> OutputConfig {
        let chosen = song.and_then(|s| s.id.as_deref()).and_then(|id| self.look(id)).or_else(|| self.look(&self.default_look));
        let base = chosen.map(|l| self.with_changes(&l.changes)).unwrap_or_else(|| self.clone());
        match song {
            Some(s) => base.with_changes(&s.changes),
            None => base,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changes(pairs: &[(&str, &str)]) -> LookChanges {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn a_song_uses_its_look_then_its_own_changes() {
        let config = OutputConfig::default();
        let song = SongLook { id: Some("bold-caps".into()), changes: changes(&[("size", "8"), ("vertical", "top")]) };
        let looked = config.for_song(Some(&song));
        assert_eq!((looked.weight, looked.caps, looked.size, looked.vertical), (900.0, true, 8.0, crate::VerticalAlign::Top));
    }

    #[test]
    fn without_a_look_the_default_look_applies() {
        let config = OutputConfig { default_look: "outlined".into(), ..OutputConfig::default() };
        assert!(config.for_song(None).text_outline);
        assert!(config.for_song(Some(&SongLook { id: Some("missing".into()), changes: LookChanges::new() })).text_outline);
    }

    #[test]
    fn a_look_can_switch_text_bands_on() {
        let looked = OutputConfig::default().with_changes(&changes(&[("bandMode", "widest"), ("bandOpacity", "40")]));
        assert_eq!((looked.band_mode, looked.band_opacity), (crate::BandMode::Widest, 40.0));
        let ignored = OutputConfig::default().with_changes(&changes(&[("bandMode", "sideways")]));
        assert_eq!(ignored.band_mode, crate::BandMode::Off);
    }

    #[test]
    fn only_text_keys_and_sensible_values_change() {
        let config = OutputConfig::default();
        let looked = config.with_changes(&changes(&[("logoPath", "x.png"), ("size", "big"), ("caps", "true")]));
        assert_eq!((looked.logo_path.as_str(), looked.size, looked.caps), ("", 6.0, true));
    }
}
