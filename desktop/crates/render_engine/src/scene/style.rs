use crate::paint::Rgba;
use crate::text::TextAlign;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Vertical {
    Top,
    Center,
    #[default]
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CaptionPosition {
    #[default]
    Bottom,
    Top,
    Hidden,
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
    pub shadow: Option<Shadow>,
    pub outline: Option<Stroke>,
    pub glow: Option<Stroke>,
    pub superscript_verse_numbers: bool,
    pub verse_number_color: Option<Rgba>,
    pub red_letter_color: Rgba,
    pub caption_position: CaptionPosition,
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
            shadow: None,
            outline: None,
            glow: None,
            superscript_verse_numbers: false,
            verse_number_color: None,
            red_letter_color: [0.878, 0.322, 0.322, 1.0],
            caption_position: CaptionPosition::Bottom,
        }
    }
}
