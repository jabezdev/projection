use serde::{Deserialize, Serialize};

use super::Vec2;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ShapePath {
    Rect { w: f32, h: f32, #[serde(default)] radius: f32 },
    Ellipse { w: f32, h: f32 },
    Path { points: Vec<PathPoint>, #[serde(default)] closed: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PathPoint {
    pub pos: Vec2,
    #[serde(default)]
    pub in_tangent: Vec2,
    #[serde(default)]
    pub out_tangent: Vec2,
}
