use std::collections::BTreeMap;

use motion::Region;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct MotionState {
    #[serde(default)]
    pub theme_id: Option<String>,
    #[serde(default)]
    pub region: Region,
    #[serde(default)]
    pub region_started_ms: i64,
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
}

impl MotionState {
    pub fn local_time(&self, now_ms: i64) -> f32 {
        (now_ms - self.region_started_ms).max(0) as f32 / 1000.0
    }
}
