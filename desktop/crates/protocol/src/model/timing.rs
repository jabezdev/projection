use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ItemTiming {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned_s: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_minutes: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advance_s: Option<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repeat: bool,
}

impl ItemTiming {
    pub fn is_empty(&self) -> bool {
        *self == ItemTiming::default()
    }
}
