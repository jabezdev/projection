use serde::{Deserialize, Serialize};

use super::{Color, Prop, ShapePath, Vec2};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Effect {
    Glow { radius: Prop<f32>, intensity: Prop<f32>, color: Prop<Color> },
    Blur { radius: Prop<f32> },
    DropShadow { offset: Prop<Vec2>, radius: Prop<f32>, color: Prop<Color>, opacity: Prop<f32> },
    Stroke { width: Prop<f32>, color: Prop<Color> },
    GradientFill { from: Prop<Color>, to: Prop<Color>, angle: Prop<f32> },
    Tint { color: Prop<Color>, amount: Prop<f32> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mask {
    pub path: ShapePath,
    #[serde(default)]
    pub feather: Prop<f32>,
    #[serde(default)]
    pub inverted: bool,
    #[serde(default = "full")]
    pub opacity: Prop<f32>,
}

fn full() -> Prop<f32> {
    Prop::Static(1.0)
}
