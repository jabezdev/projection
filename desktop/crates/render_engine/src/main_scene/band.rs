use std::sync::Arc;

use crate::paint::{DrawList, Rect};
use crate::text::{layout, Fonts, TextAlign, TextLayout, TextStyle};

use super::MainRenderer;

const SIZE: f32 = 3.2;
const SIDE: f32 = 6.0;
const BOTTOM: f32 = 2.0;
const PAD_X: f32 = 1.6;
const PAD_Y: f32 = 0.7;
const BOX: [f32; 4] = [0.0, 0.0, 0.0, 0.72];
const INK: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

pub(super) struct BandLayout {
    text: String,
    width: u32,
    laid: Arc<TextLayout>,
}

impl MainRenderer {
    pub(super) fn draw_band(&mut self, fonts: &Arc<Fonts>, list: &mut DrawList, size: (u32, u32)) {
        if self.scene.band.trim().is_empty() || !matches!(self.scene.display, crate::scene::Display::Live) {
            self.band = None;
            return;
        }
        let cq = size.0 as f32 / 100.0;
        let laid = match &self.band {
            Some(b) if b.text == self.scene.band && b.width == size.0 => b.laid.clone(),
            _ => {
                let style = TextStyle { weight: 700, line_height: SIZE * 1.25 * cq, align: TextAlign::Center, ..TextStyle::new("Geist", SIZE * cq) };
                let laid = Arc::new(layout(fonts, &self.scene.band, &style, Some((100.0 - 2.0 * SIDE - 2.0 * PAD_X) * cq)));
                self.band = Some(BandLayout { text: self.scene.band.clone(), width: size.0, laid: laid.clone() });
                laid
            }
        };
        let (pad_x, pad_y) = (PAD_X * cq, PAD_Y * cq);
        let (w, h) = (laid.width + 2.0 * pad_x, laid.height + 2.0 * pad_y);
        let rect = Rect::new((size.0 as f32 - w) / 2.0, size.1 as f32 - BOTTOM * cq - h, w, h);
        list.fill(rect, BOX);
        list.text(&laid, rect.x + pad_x, rect.y + pad_y, INK);
    }
}
