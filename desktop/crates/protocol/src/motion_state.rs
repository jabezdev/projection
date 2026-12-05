use std::collections::BTreeMap;

use motion::Region;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct MotionState {
    #[serde(default)]
    pub theme_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cue_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    #[serde(default)]
    pub region: Region,
    #[serde(default)]
    pub region_started_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out_at_ms: Option<i64>,
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effects: Option<crate::model::CueEffects>,
}

impl MotionState {
    pub fn local_time(&self, now_ms: i64) -> f32 {
        (now_ms - self.region_started_ms).max(0) as f32 / 1000.0
    }

    pub fn effective(&self, now_ms: i64) -> (Region, i64) {
        match self.out_at_ms {
            Some(at) if self.region != Region::Out && now_ms >= at => (Region::Out, at),
            _ => (self.region, self.region_started_ms),
        }
    }

    pub fn on_air(&self, now_ms: i64, duration_out_ms: i64) -> bool {
        if self.theme_id.is_none() {
            return false;
        }
        let (region, started) = self.effective(now_ms);
        region != Region::Out || now_ms < started + duration_out_ms
    }

    pub fn showing(&self, now_ms: i64) -> bool {
        self.theme_id.is_some() && self.effective(now_ms).0 != Region::Out
    }
}
