use motion::{Affine2, MotionFrame, Region};

use crate::scene::{PhaseEffect, PhaseEffects};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Envelope {
    pub opacity: f32,
    pub scale: f32,
    pub dx: f32,
    pub dy: f32,
}

const STILL: Envelope = Envelope { opacity: 1.0, scale: 1.0, dx: 0.0, dy: 0.0 };

pub fn chosen(effects: &PhaseEffects, region: Region) -> Option<&PhaseEffect> {
    match region {
        Region::In => effects.enter.as_ref(),
        Region::Hold => effects.hold.as_ref(),
        Region::Out => effects.out.as_ref(),
        Region::Update => None,
    }
}

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn envelope(effect: &PhaseEffect, region: Region, local: f32) -> Envelope {
    let t = if effect.secs <= 0.0 { 1.0 } else { (local / effect.secs).clamp(0.0, 1.0) };
    let e = ease(t);
    let wave = |period: f32| (local * std::f32::consts::TAU / period).sin();
    match (region, effect.kind.as_str()) {
        (Region::In, "fade") => Envelope { opacity: e, ..STILL },
        (Region::In, "rise") => Envelope { opacity: e, dy: (1.0 - e) * 0.08, ..STILL },
        (Region::In, "sweep") => Envelope { opacity: e, dx: (1.0 - e) * 0.15, ..STILL },
        (Region::In, "scale") => Envelope { opacity: e, scale: 0.6 + 0.4 * e, ..STILL },
        (Region::In, "pop") => Envelope { opacity: e.min(1.0), scale: 1.0 + 0.18 * (std::f32::consts::PI * t).sin() * (1.0 - t) - 0.3 * (1.0 - e), ..STILL },
        (Region::Hold, "pulse") => Envelope { scale: 1.0 + 0.035 * wave(1.2), ..STILL },
        (Region::Hold, "float") => Envelope { dy: 0.012 * wave(3.0), ..STILL },
        (Region::Hold, "breathe") => Envelope { opacity: 0.85 + 0.15 * wave(2.4), ..STILL },
        (Region::Out, "fade") => Envelope { opacity: 1.0 - e, ..STILL },
        (Region::Out, "drop") => Envelope { opacity: 1.0 - e, dy: e * 0.1, ..STILL },
        (Region::Out, "sweep") => Envelope { opacity: 1.0 - e, dx: -e * 0.15, ..STILL },
        (Region::Out, "shrink") => Envelope { opacity: 1.0 - e, scale: 1.0 - 0.4 * e, ..STILL },
        (Region::Out, _) => Envelope { opacity: if t >= 1.0 { 0.0 } else { 1.0 }, ..STILL },
        _ => STILL,
    }
}

pub fn moves(effect: &PhaseEffect, region: Region) -> bool {
    region != Region::Hold || matches!(effect.kind.as_str(), "pulse" | "float" | "breathe")
}

fn compose(m: &Affine2, l: &Affine2) -> Affine2 {
    Affine2 {
        a: m.a * l.a + m.c * l.b,
        b: m.b * l.a + m.d * l.b,
        c: m.a * l.c + m.c * l.d,
        d: m.b * l.c + m.d * l.d,
        tx: m.a * l.tx + m.c * l.ty + m.tx,
        ty: m.b * l.tx + m.d * l.ty + m.ty,
    }
}

pub fn apply(frame: &mut MotionFrame, env: &Envelope) {
    if *env == STILL {
        return;
    }
    let (w, h) = (frame.width as f32, frame.height as f32);
    let (cx, cy) = (w * 0.5, h * 0.5);
    let m = Affine2 { a: env.scale, b: 0.0, c: 0.0, d: env.scale, tx: cx - env.scale * cx + env.dx * w, ty: cy - env.scale * cy + env.dy * h };
    for layer in &mut frame.layers {
        layer.transform = compose(&m, &layer.transform);
        layer.motion_blur_prev = layer.motion_blur_prev.map(|p| compose(&m, &p));
        layer.opacity *= env.opacity.clamp(0.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn effect(kind: &str, secs: f32) -> PhaseEffect {
        PhaseEffect { kind: kind.into(), secs }
    }

    #[test]
    fn an_in_effect_starts_hidden_and_ends_at_rest() {
        let fade = effect("rise", 0.5);
        let start = envelope(&fade, Region::In, 0.0);
        let end = envelope(&fade, Region::In, 0.5);
        assert_eq!((start.opacity, end), (0.0, STILL));
        assert!(start.dy > 0.0);
    }

    #[test]
    fn an_out_effect_ends_invisible() {
        assert_eq!(envelope(&effect("drop", 0.4), Region::Out, 1.0).opacity, 0.0);
        assert_eq!(envelope(&effect("cut", 0.0), Region::Out, 0.0).opacity, 0.0);
    }

    #[test]
    fn the_envelope_scales_around_the_frame_centre() {
        let mut frame = MotionFrame { width: 100, height: 100, layers: Vec::new() };
        frame.layers.push(motion::LayerFrame { id: "a".into(), kind: motion::LayerFrameKind::Solid { color: [1.0; 4], w: 10.0, h: 10.0 }, transform: Affine2::IDENTITY, opacity: 1.0, effects: vec![], masks: vec![], matte: None, blend: motion::BlendMode::Normal, motion_blur_prev: None });
        apply(&mut frame, &Envelope { opacity: 0.5, scale: 2.0, dx: 0.0, dy: 0.0 });
        assert_eq!(frame.layers[0].transform.apply([50.0, 50.0]), [50.0, 50.0]);
        assert_eq!(frame.layers[0].opacity, 0.5);
    }
}
