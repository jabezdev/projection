use serde::{Deserialize, Serialize};

use super::Layer;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Region {
    #[default]
    In,
    Hold,
    Out,
    Update,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldDef {
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub default: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fixed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MotionTemplate {
    pub id: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub duration_in: f32,
    pub duration_out: f32,
    #[serde(default)]
    pub duration_update: f32,
    #[serde(default)]
    pub fields: Vec<FieldDef>,
    #[serde(default)]
    pub layers: Vec<Layer>,
}

impl Default for MotionTemplate {
    fn default() -> Self {
        Self { id: String::new(), name: String::new(), width: 1920, height: 1080, fps: 60.0, duration_in: 0.0, duration_out: 0.0, duration_update: 0.0, fields: Vec::new(), layers: Vec::new() }
    }
}
