#[path = "selector.rs"]
pub(crate) mod selector;
#[path = "selector_shape.rs"]
mod selector_shape;

use super::sample::sample;
use crate::frame::{GlyphState, GlyphUnits};
use crate::model::TextAnimator;
use selector::{coverage, order_for, unit_map, Resolved};

fn mix(a: f32, b: f32, c: f32) -> f32 {
    a + (b - a) * c
}

fn apply(state: &mut GlyphState, animator: &TextAnimator, c: f32, t: f32) {
    let p = &animator.props;
    if let Some(v) = &p.position {
        let v = sample(v, t);
        state.offset[0] += v[0] * c;
        state.offset[1] += v[1] * c;
    }
    if let Some(v) = &p.scale {
        let v = sample(v, t);
        state.scale[0] *= mix(1.0, v[0], c);
        state.scale[1] *= mix(1.0, v[1], c);
    }
    if let Some(v) = &p.rotation {
        state.rotation += sample(v, t) * c;
    }
    if let Some(v) = &p.opacity {
        state.opacity *= mix(1.0, sample(v, t), c);
    }
    if let Some(v) = &p.fill {
        let target = sample(v, t);
        let base = state.fill.unwrap_or(target);
        let mut out = base;
        for i in 0..4 {
            out[i] = mix(base[i], target[i], c);
        }
        state.fill = Some(out);
    }
    if let Some(v) = &p.stroke_width {
        state.stroke_width += sample(v, t) * c;
    }
    if let Some(v) = &p.tracking {
        state.tracking_extra += sample(v, t) * c;
    }
    if let Some(v) = &p.blur {
        state.blur += sample(v, t) * c;
    }
}

pub fn glyph_states(animators: &[TextAnimator], t: f32, units: &GlyphUnits) -> Vec<GlyphState> {
    let mut states: Vec<GlyphState> = (0..units.glyph_count).map(GlyphState::identity).collect();
    for animator in animators {
        let sel = &animator.selector;
        let (map, count) = unit_map(sel.basis, units);
        let order = order_for(sel, count);
        let r = Resolved { start: sample(&sel.start, t), end: sample(&sel.end, t), offset: sample(&sel.offset, t), amount: sample(&sel.amount, t) };
        for (g, state) in states.iter_mut().enumerate() {
            let Some(unit) = map[g] else { continue };
            let c = coverage(sel, &r, unit, count, &order);
            if c != 0.0 {
                apply(state, animator, c, t);
            }
        }
    }
    states
}
