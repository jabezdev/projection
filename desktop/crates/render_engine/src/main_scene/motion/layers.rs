use motion::{LayerFrame, MotionFrame};

use crate::compositor::{CompositeParams, Compositor, Target};
use crate::paint::DrawList;
use crate::shapes::MaskRenderer;

use super::draw::{flush, Draw};
use super::mapping;

pub fn is_simple(layer: &LayerFrame) -> bool {
    layer.effects.iter().all(|e| matches!(e, motion::EffectFrame::Stroke { .. }))
        && layer.masks.is_empty()
        && layer.matte.is_none()
        && layer.blend == motion::BlendMode::Normal
        && layer.motion_blur_prev.is_none()
}

pub fn hidden_mattes(frame: &MotionFrame) -> Vec<bool> {
    let mut hidden = vec![false; frame.layers.len()];
    for layer in &frame.layers {
        if let Some((index, _)) = layer.matte {
            if let Some(slot) = hidden.get_mut(index) {
                *slot = true;
            }
        }
    }
    hidden
}

fn surface(draw: &mut Draw, comp: &mut Compositor, encoder: &mut wgpu::CommandEncoder, layer: &LayerFrame) -> Target {
    let xf = draw.scale.apply(&layer.transform);
    let mut target = match &layer.motion_blur_prev {
        Some(prev) => {
            let prev = draw.scale.apply(prev);
            comp.motion_blur(encoder, 6, |enc, sub, k| {
                let mut pending = DrawList::new();
                draw.content(enc, sub, &mut pending, layer, &mapping::lerp(&prev, &xf, k), 1.0);
                draw.paint(enc, sub, &mut pending);
            })
        }
        None => {
            let target = comp.layer_target(encoder);
            let mut pending = DrawList::new();
            draw.content(encoder, &target, &mut pending, layer, &xf, 1.0);
            draw.paint(encoder, &target, &mut pending);
            target
        }
    };
    let effects = mapping::effects(&layer.effects, draw.scale);
    if !effects.is_empty() {
        comp.apply_effects(encoder, &mut target, &effects);
    }
    target
}

pub fn complex(draw: &mut Draw, comp: &mut Compositor, masks: &mut MaskRenderer, encoder: &mut wgpu::CommandEncoder, stage: &Target, frame: &MotionFrame, layer: &LayerFrame) {
    let target = surface(draw, comp, encoder, layer);
    let matte = layer.matte.and_then(|(index, mode)| frame.layers.get(index).map(|m| (surface(draw, comp, encoder, m), mapping::matte(mode))));
    let specs = mapping::masks(&layer.masks, &draw.scale.apply(&layer.transform), draw.scale);
    let mask_view = if specs.is_empty() {
        None
    } else {
        flush(draw.gpu, encoder);
        Some(masks.render(encoder, &specs, stage.size))
    };
    let params = CompositeParams {
        transform: CompositeParams::IDENTITY,
        opacity: layer.opacity,
        blend: mapping::blend(layer.blend),
        matte: matte.as_ref().map(|(t, mode)| (&t.view, *mode)),
        mask: mask_view,
    };
    comp.composite_to(encoder, &target, stage, &params);
    comp.release(&target);
    if let Some((t, _)) = &matte {
        comp.release(t);
    }
}
