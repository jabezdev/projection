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
}

impl EmphasisCue {
    pub fn label(&self) -> String {
        self.fields.values().find(|v| !v.trim().is_empty()).map(|v| v.lines().next().unwrap_or("").trim().to_string()).unwrap_or_else(|| "Graphic".into())
    }
}
