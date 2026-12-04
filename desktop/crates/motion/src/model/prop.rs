use serde::{Deserialize, Serialize};

pub type Vec2 = [f32; 2];
pub type Color = [f32; 4];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Prop<T> {
    Static(T),
    Animated(Vec<Keyframe<T>>),
}

impl<T: Default> Default for Prop<T> {
    fn default() -> Self {
        Prop::Static(T::default())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Keyframe<T> {
    pub t: f32,
    pub value: T,
    #[serde(default)]
    pub ease: Ease,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Ease {
    #[default]
    Linear,
    Hold,
    #[serde(rename_all = "camelCase")]
    Bezier { out_x: f32, out_y: f32, in_x: f32, in_y: f32 },
}
