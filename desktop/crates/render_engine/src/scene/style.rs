use crate::paint::{RevealKind, Rgba};
use crate::text::TextAlign;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Vertical {
    Top,
    Center,
    #[default]
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub color: Rgba,
    pub x: f32,
    pub y: f32,
    pub blur: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke {
    pub color: Rgba,
    pub size: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BandMode {
    #[default]
    Line,
    Widest,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub mode: BandMode,
    pub color: Rgba,
    pub padding: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextIn {
    pub kind: RevealKind,
    pub ms: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LyricStyle {
    pub font: String,
    pub size: f32,
    pub weight: u16,
    pub italic: bool,
    pub caps: bool,
    pub color: Rgba,
    pub align: TextAlign,
    pub vertical: Vertical,
    pub margin_x: f32,
    pub margin_y: f32,
    pub line_height: f32,
    pub letter_spacing: f32,
    pub border: f32,
    pub border_color: Rgba,
    pub box_color: Rgba,
    pub band: Option<Band>,
    pub text_in: Option<TextIn>,
    pub gradient: Option<Rgba>,
    pub shadow: Option<Shadow>,
    pub outline: Option<Stroke>,
    pub glow: Option<Stroke>,
}

impl Default for LyricStyle {
    fn default() -> Self {
        Self {
            font: "Geist".into(),
            size: 6.0,
            weight: 800,
            italic: false,
            caps: false,
            color: [1.0, 1.0, 1.0, 1.0],
            align: TextAlign::Center,
            vertical: Vertical::Bottom,
            margin_x: 5.0,
            margin_y: 10.0,
            line_height: 1.2,
            letter_spacing: 0.0,
            border: 0.0,
            border_color: [1.0, 1.0, 1.0, 1.0],
            box_color: [0.0, 0.0, 0.0, 0.0],
            band: None,
            text_in: None,
            gradient: None,
            shadow: None,
            outline: None,
            glow: None,
        }
    }
}
