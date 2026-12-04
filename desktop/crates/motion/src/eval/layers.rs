use std::collections::HashMap;

use super::effects;
use super::kind::frame_kind;
use super::sample::sample;
use super::transform::world;
use crate::frame::{Affine2, GlyphUnits, LayerFrame};
use crate::model::{Layer, MotionTemplate};

fn motion_blur_prev(layer: &Layer, by_id: &HashMap<&str, &Layer>, fps: f32, t: f32) -> Option<Affine2> {
    if !layer.motion_blur || fps <= 0.0 {
        return None;
    }
    Some(world(layer, by_id, (t - 1.0 / fps).max(0.0)))
}

pub fn frames(
    template: &MotionTemplate,
    t: f32,
    fields: &HashMap<String, String>,
    units: &dyn Fn(&str) -> Option<GlyphUnits>,
) -> Vec<LayerFrame> {
    let by_id: HashMap<&str, &Layer> = template.layers.iter().map(|l| (l.id.as_str(), l)).collect();
    let mut out: Vec<LayerFrame> = Vec::new();
    let mut matte_ids: Vec<Option<(String, crate::model::MatteMode)>> = Vec::new();
    for layer in template.layers.iter().filter(|l| !l.hidden && t >= l.in_point && t < l.out_point) {
        out.push(LayerFrame {
            id: layer.id.clone(),
            kind: frame_kind(template, layer, t, fields, units),
            transform: world(layer, &by_id, t),
            opacity: sample(&layer.transform.opacity, t).clamp(0.0, 1.0),
            effects: layer.effects.iter().map(|e| effects::effect(e, t)).collect(),
            masks: layer.masks.iter().map(|m| effects::mask(m, t)).collect(),
            matte: None,
            blend: layer.blend,
            motion_blur_prev: motion_blur_prev(layer, &by_id, template.fps, t),
        });
        matte_ids.push(layer.matte.as_ref().map(|m| (m.layer.clone(), m.mode)));
    }
    for (i, link) in matte_ids.into_iter().enumerate() {
        if let Some((id, mode)) = link {
            out[i].matte = out.iter().position(|f| f.id == id).map(|j| (j, mode));
        }
    }
    out
}
