use crate::paint::{DrawList, Rect, Rgba};
use crate::scene::{Band, BandMode, LayerLook};
use crate::text::TextLayout;

pub(super) fn rects(laid: &TextLayout, band: &Band, pad: f32, origin: (f32, f32), span: (f32, f32)) -> Vec<Rect> {
    let (ox, oy) = origin;
    let lines = &laid.line_boxes;
    let left = lines.iter().map(|b| b.x).fold(f32::MAX, f32::min);
    let right = lines.iter().map(|b| b.x + b.w).fold(f32::MIN, f32::max);
    lines
        .iter()
        .map(|b| match band.mode {
            BandMode::Line => Rect::new(ox + b.x - pad, oy + b.y, b.w + 2.0 * pad, b.h),
            BandMode::Widest => Rect::new(ox + left - pad, oy + b.y, right - left + 2.0 * pad, b.h),
            BandMode::Full => Rect::new(span.0, oy + b.y, span.1, b.h),
        })
        .collect()
}

pub(super) fn draw(list: &mut DrawList, laid: &TextLayout, band: &Band, pad: f32, origin: (f32, f32), span: (f32, f32), look: &LayerLook) {
    let color: Rgba = [band.color[0], band.color[1], band.color[2], band.color[3] * look.opacity];
    for rect in rects(laid, band, pad, origin, span) {
        list.fill(look.map_rect(rect), color);
    }
}
