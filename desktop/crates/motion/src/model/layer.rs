use serde::{Deserialize, Serialize};

use super::{Color, Effect, Mask, Prop, ShapePath, TextAnimator, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum TextAlign {
    Left,
    #[default]
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum TextVertical {
    Top,
    #[default]
    Middle,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum ImageFit {
    #[default]
    Contain,
    Cover,
    Stretch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum BlendMode {
    #[default]
    Normal,
    Add,
    Screen,
    Multiply,
    Overlay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum MatteMode {
    #[default]
    Alpha,
    AlphaInverted,
    Luma,
    LumaInverted,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Matte {
    pub layer: String,
    pub mode: MatteMode,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transform {
    pub anchor: Prop<Vec2>,
    pub position: Prop<Vec2>,
    pub scale: Prop<Vec2>,
    pub rotation: Prop<f32>,
    pub opacity: Prop<f32>,
    pub skew: Prop<f32>,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            anchor: Prop::Static([0.0, 0.0]),
            position: Prop::Static([0.0, 0.0]),
            scale: Prop::Static([1.0, 1.0]),
            rotation: Prop::Static(0.0),
            opacity: Prop::Static(1.0),
            skew: Prop::Static(0.0),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum LayerKind {
    #[serde(rename_all = "camelCase")]
    Text {
        field: String,
        font: String,
        size: f32,
        weight: u16,
        #[serde(default)]
        italic: bool,
        color: Prop<Color>,
        #[serde(default)]
        align: TextAlign,
        #[serde(default)]
        vertical: TextVertical,
        #[serde(default = "line_height")]
        line_height: f32,
        #[serde(default)]
        tracking: Prop<f32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        box_width: Option<f32>,
    },
    Shape { path: ShapePath, fill: Prop<Color> },
    Solid { color: Prop<Color>, w: f32, h: f32 },
    Image {
        src: String,
        #[serde(default)]
        w: f32,
        #[serde(default)]
        h: f32,
        #[serde(default)]
        fit: ImageFit,
    },
}

fn line_height() -> f32 {
    1.2
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Layer {
    pub id: String,
    pub name: String,
    pub kind: LayerKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    pub in_point: f32,
    pub out_point: f32,
    #[serde(default)]
    pub transform: Transform,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub animators: Vec<TextAnimator>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<Effect>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub masks: Vec<Mask>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matte: Option<Matte>,
    #[serde(default)]
    pub blend: BlendMode,
    #[serde(default)]
    pub motion_blur: bool,
    #[serde(default)]
    pub hidden: bool,
}

impl Layer {
    pub fn new(id: &str, name: &str, kind: LayerKind) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
            parent: None,
            in_point: 0.0,
            out_point: f32::MAX,
            transform: Transform::default(),
            animators: Vec::new(),
            effects: Vec::new(),
            masks: Vec::new(),
            matte: None,
            blend: BlendMode::Normal,
            motion_blur: false,
            hidden: false,
        }
    }
}
