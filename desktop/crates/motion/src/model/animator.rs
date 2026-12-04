use serde::{Deserialize, Serialize};

use super::{Color, Prop, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum RangeBasis {
    #[default]
    Chars,
    CharsNoSpaces,
    Words,
    Lines,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum SelectorShape {
    #[default]
    Square,
    RampUp,
    RampDown,
    Triangle,
    Round,
    Smooth,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RangeSelector {
    pub basis: RangeBasis,
    pub start: Prop<f32>,
    pub end: Prop<f32>,
    pub offset: Prop<f32>,
    pub shape: SelectorShape,
    pub ease_high: f32,
    pub ease_low: f32,
    pub amount: Prop<f32>,
    pub randomize: bool,
    pub seed: u32,
}

impl Default for RangeSelector {
    fn default() -> Self {
        Self {
            basis: RangeBasis::Chars,
            start: Prop::Static(0.0),
            end: Prop::Static(100.0),
            offset: Prop::Static(0.0),
            shape: SelectorShape::Square,
            ease_high: 0.0,
            ease_low: 0.0,
            amount: Prop::Static(100.0),
            randomize: false,
            seed: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AnimatorProps {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<Prop<Vec2>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<Prop<Vec2>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<Prop<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<Prop<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<Prop<Color>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<Prop<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking: Option<Prop<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blur: Option<Prop<f32>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TextAnimator {
    pub name: String,
    pub selector: RangeSelector,
    pub props: AnimatorProps,
}
