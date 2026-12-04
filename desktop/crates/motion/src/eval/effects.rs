use super::sample::sample;
use crate::frame::{EffectFrame, MaskFrame};
use crate::model::{Effect, Mask};

pub fn effect(effect: &Effect, t: f32) -> EffectFrame {
    match effect {
        Effect::Glow { radius, intensity, color } => EffectFrame::Glow { radius: sample(radius, t), intensity: sample(intensity, t), color: sample(color, t) },
        Effect::Blur { radius } => EffectFrame::Blur { radius: sample(radius, t) },
        Effect::DropShadow { offset, radius, color, opacity } => EffectFrame::DropShadow { offset: sample(offset, t), radius: sample(radius, t), color: sample(color, t), opacity: sample(opacity, t) },
        Effect::Stroke { width, color } => EffectFrame::Stroke { width: sample(width, t), color: sample(color, t) },
        Effect::GradientFill { from, to, angle } => EffectFrame::GradientFill { from: sample(from, t), to: sample(to, t), angle: sample(angle, t) },
        Effect::Tint { color, amount } => EffectFrame::Tint { color: sample(color, t), amount: sample(amount, t) },
    }
}

pub fn mask(mask: &Mask, t: f32) -> MaskFrame {
    MaskFrame { path: mask.path.clone(), feather: sample(&mask.feather, t), inverted: mask.inverted, opacity: sample(&mask.opacity, t) }
}
