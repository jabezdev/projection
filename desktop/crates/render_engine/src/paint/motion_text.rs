use crate::text::{AtlasFull, Fonts, TextLayout};

use super::*;

#[derive(Clone)]
pub struct MotionText {
    pub layout: TextLayout,
    pub glyphs: Vec<motion::GlyphState>,
    pub transform: motion::Affine2,
    pub opacity: f32,
    pub color: Rgba,
    pub stroke: Option<(f32, Rgba)>,
}

impl DrawList {
    pub fn push_motion_text(&mut self, layout: &TextLayout, glyphs: &[motion::GlyphState], transform: motion::Affine2, opacity: f32, color: Rgba, stroke: Option<(f32, Rgba)>) {
        push_motion_text(self, layout, glyphs, transform, opacity, color, stroke);
    }
}

pub fn push_motion_text(list: &mut DrawList, layout: &TextLayout, glyphs: &[motion::GlyphState], transform: motion::Affine2, opacity: f32, color: Rgba, stroke: Option<(f32, Rgba)>) {
    if opacity <= 0.0 || layout.glyphs.is_empty() {
        return;
    }
    list.push(Item::Motion(Box::new(MotionText { layout: layout.clone(), glyphs: glyphs.to_vec(), transform, opacity, color, stroke })));
}

impl Painter {
    pub(super) fn motion_instances(&mut self, queue: &wgpu::Queue, fonts: &Fonts, item: &MotionText, instances: &mut Vec<Instance>) -> Result<(), AtlasFull> {
        let t = item.transform;
        let layer_rotation = t.b.atan2(t.a);
        let layer_sx = t.a.hypot(t.b);
        let layer_sy = if layer_sx > 1e-6 { (t.a * t.d - t.b * t.c) / layer_sx } else { 0.0 };
        let mut states = vec![None; item.layout.glyphs.len()];
        for state in &item.glyphs {
            if let Some(slot) = states.get_mut(state.index) {
                *slot = Some(*state);
            }
        }
        let spread = item
            .glyphs
            .iter()
            .map(|g| g.blur.max(0.0) + g.stroke_width.max(0.0))
            .fold(0.0f32, f32::max)
            .max(item.stroke.map_or(0.0, |(w, _)| w));
        let spread = ((spread + 2.0).ceil() as u32).next_multiple_of(2).clamp(2, crate::text::MAX_SPREAD);
        let atlas_size = self.sdf.size();
        let mut cumulative = 0.0f32;
        let mut line = item.layout.glyphs[0].line;
        let mut fills = Vec::new();
        let mut strokes = Vec::new();
        for (i, placed) in item.layout.glyphs.iter().enumerate() {
            if placed.line != line {
                line = placed.line;
                cumulative = 0.0;
            }
            let state = states[i].unwrap_or_else(|| motion::GlyphState::identity(i));
            let advance = cumulative;
            cumulative += state.tracking_extra;
            let alpha = item.opacity * state.opacity;
            let Some(g) = self.sdf.glyph(fonts, queue, placed.key, spread)? else { continue };
            if alpha <= 0.0 {
                continue;
            }
            let (w, h) = (g.width as f32, g.height as f32);
            let center = [(placed.x + g.left) as f32 + w / 2.0 + state.offset[0] + advance, (placed.y - g.top) as f32 + h / 2.0 + state.offset[1]];
            let world = t.apply(center);
            let (sin, cos) = (layer_rotation + state.rotation).sin_cos();
            let scale = [state.scale[0] * layer_sx, state.scale[1] * layer_sy];
            let mean = ((scale[0].abs() + scale[1].abs()) / 2.0).max(0.05);
            let uv = [g.x as f32 / atlas_size, g.y as f32 / atlas_size, (g.x + g.width) as f32 / atlas_size, (g.y + g.height) as f32 / atlas_size];
            let fill = state.fill.unwrap_or(item.color);
            let blur = state.blur.max(0.0) / mean;
            let base = Instance { rect: [-w / 2.0, -h / 2.0, w, h], uv, color: fill, transform: [world[0], world[1], cos, sin], scale, kind: [SDF, spread as f32, 0.0, 0.0] };
            let width = state.stroke_width.max(0.0) + item.stroke.map_or(0.0, |(w, _)| w);
            if width > 0.0 {
                let color = item.stroke.map_or(fill, |(_, c)| c);
                let w = width / mean;
                strokes.push(Instance { color: fade(color, alpha), kind: [SDF, spread as f32, w - 0.6 - blur, w + 0.6 + blur], ..base });
            }
            fills.push(Instance { color: fade(fill, alpha), kind: [SDF, spread as f32, -0.5 - blur, 0.5 + blur], ..base });
        }
        instances.extend(strokes);
        instances.extend(fills);
        Ok(())
    }
}

fn fade(mut color: Rgba, alpha: f32) -> Rgba {
    color[3] *= alpha;
    color
}
