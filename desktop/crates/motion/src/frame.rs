use serde::{Deserialize, Serialize};

use crate::model::{BlendMode, Color, ImageFit, MatteMode, ShapePath, TextAlign, TextVertical, Vec2};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MotionFrame {
    pub width: u32,
    pub height: u32,
    pub layers: Vec<LayerFrame>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Affine2 {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub tx: f32,
    pub ty: f32,
}

impl Affine2 {
    pub const IDENTITY: Affine2 = Affine2 { a: 1.0, b: 0.0, c: 0.0, d: 1.0, tx: 0.0, ty: 0.0 };

    pub fn apply(&self, point: Vec2) -> Vec2 {
        [self.a * point[0] + self.c * point[1] + self.tx, self.b * point[0] + self.d * point[1] + self.ty]
    }
}

impl Default for Affine2 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayerFrame {
    pub id: String,
    pub kind: LayerFrameKind,
    pub transform: Affine2,
    pub opacity: f32,
    pub effects: Vec<EffectFrame>,
    pub masks: Vec<MaskFrame>,
    pub matte: Option<(usize, MatteMode)>,
    pub blend: BlendMode,
    pub motion_blur_prev: Option<Affine2>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum LayerFrameKind {
    Text { text: String, style: TextStyle, glyphs: Vec<GlyphState> },
    Shape { path: ShapePath, fill: Color },
    Solid { color: Color, w: f32, h: f32 },
    Image { src: String, w: f32, h: f32, fit: ImageFit },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextStyle {
    pub font: String,
    pub size: f32,
    pub weight: u16,
    pub italic: bool,
    pub color: Color,
    pub align: TextAlign,
    #[serde(default)]
    pub vertical: TextVertical,
    pub line_height: f32,
    pub tracking: f32,
    pub box_width: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlyphState {
    pub index: usize,
    pub offset: Vec2,
    pub scale: Vec2,
    pub rotation: f32,
    pub opacity: f32,
    pub fill: Option<Color>,
    pub stroke_width: f32,
    pub tracking_extra: f32,
    pub blur: f32,
}

impl GlyphState {
    pub fn identity(index: usize) -> Self {
        Self { index, offset: [0.0, 0.0], scale: [1.0, 1.0], rotation: 0.0, opacity: 1.0, fill: None, stroke_width: 0.0, tracking_extra: 0.0, blur: 0.0 }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum EffectFrame {
    Glow { radius: f32, intensity: f32, color: Color },
    Blur { radius: f32 },
    DropShadow { offset: Vec2, radius: f32, color: Color, opacity: f32 },
    Stroke { width: f32, color: Color },
    GradientFill { from: Color, to: Color, angle: f32 },
    Tint { color: Color, amount: f32 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaskFrame {
    pub path: ShapePath,
    pub feather: f32,
    pub inverted: bool,
    pub opacity: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GlyphUnits {
    pub glyph_count: usize,
    pub char_of_glyph: Vec<usize>,
    pub word_of_glyph: Vec<usize>,
    pub line_of_glyph: Vec<usize>,
    pub is_space: Vec<bool>,
}
