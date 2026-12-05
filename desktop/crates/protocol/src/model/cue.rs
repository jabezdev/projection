use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EmphasisCue {
    pub id: String,
    pub theme_id: String,
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_out_ms: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section_id: Option<String>,
    #[serde(default)]
    pub slide: u32,
    #[serde(flatten)]
    pub timing: CueTiming,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum CueUnit {
    Line,
    #[default]
    Slide,
    Section,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CueEffect {
    pub kind: String,
    #[serde(default)]
    pub ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct CueEffects {
    #[serde(rename = "in", default, skip_serializing_if = "Option::is_none")]
    pub enter: Option<CueEffect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<CueEffect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out: Option<CueEffect>,
}

impl CueEffects {
    pub fn is_empty(&self) -> bool {
        self.enter.is_none() && self.hold.is_none() && self.out.is_none()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct CueTiming {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<CueUnit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occurrence: Option<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auto: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effects: Option<CueEffects>,
}

impl EmphasisCue {
    pub fn label(&self) -> String {
        self.fields.values().find(|v| !v.trim().is_empty()).map(|v| v.lines().next().unwrap_or("").trim().to_string()).unwrap_or_else(|| "Graphic".into())
    }
}
