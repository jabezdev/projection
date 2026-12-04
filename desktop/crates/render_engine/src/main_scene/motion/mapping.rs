use motion::{Affine2, BlendMode, EffectFrame, MaskFrame, MatteMode, ShapePath};

use crate::compositor::{CompositeBlend, CompositorEffect, MatteMode as GpuMatte};
use crate::shapes::{MaskMode, MaskSpec, PathPoint, ShapeGeom};

#[derive(Clone, Copy)]
pub struct Scale {
    pub x: f32,
    pub y: f32,
}

impl Scale {
    pub fn mean(&self) -> f32 {
        (self.x + self.y) / 2.0
    }

    pub fn apply(&self, t: &Affine2) -> Affine2 {
        Affine2 { a: self.x * t.a, b: self.y * t.b, c: self.x * t.c, d: self.y * t.d, tx: self.x * t.tx, ty: self.y * t.ty }
    }
}

pub fn matrix(t: &Affine2) -> [f32; 6] {
    [t.a, t.b, t.c, t.d, t.tx, t.ty]
}

pub fn lerp(a: &Affine2, b: &Affine2, k: f32) -> Affine2 {
    let m = |x: f32, y: f32| x + (y - x) * k;
    Affine2 { a: m(a.a, b.a), b: m(a.b, b.b), c: m(a.c, b.c), d: m(a.d, b.d), tx: m(a.tx, b.tx), ty: m(a.ty, b.ty) }
}

pub fn blend(mode: BlendMode) -> CompositeBlend {
    match mode {
        BlendMode::Normal => CompositeBlend::Normal,
        BlendMode::Add => CompositeBlend::Add,
        BlendMode::Screen => CompositeBlend::Screen,
        BlendMode::Multiply => CompositeBlend::Multiply,
        BlendMode::Overlay => CompositeBlend::Overlay,
    }
}

pub fn matte(mode: MatteMode) -> GpuMatte {
    match mode {
        MatteMode::Alpha => GpuMatte::Alpha,
        MatteMode::AlphaInverted => GpuMatte::AlphaInverted,
        MatteMode::Luma => GpuMatte::Luma,
        MatteMode::LumaInverted => GpuMatte::LumaInverted,
    }
}

pub fn geom(path: &ShapePath) -> ShapeGeom {
    match path {
        ShapePath::Rect { w, h, radius } => ShapeGeom::Rect { w: *w, h: *h, radius: *radius },
        ShapePath::Ellipse { w, h } => ShapeGeom::Ellipse { w: *w, h: *h },
        ShapePath::Path { points, closed } => ShapeGeom::Path {
            points: points.iter().map(|p| PathPoint { pos: p.pos, in_tangent: p.in_tangent, out_tangent: p.out_tangent }).collect(),
            closed: *closed,
        },
    }
}

pub fn effects(frames: &[EffectFrame], scale: Scale) -> Vec<CompositorEffect> {
    let k = scale.mean();
    frames
        .iter()
        .filter_map(|effect| match effect {
            EffectFrame::Glow { radius, intensity, color } => Some(CompositorEffect::Glow { radius: radius * k, intensity: *intensity, color: *color }),
            EffectFrame::Blur { radius } => Some(CompositorEffect::Blur { radius: radius * k }),
            EffectFrame::DropShadow { offset, radius, color, opacity } => {
                Some(CompositorEffect::DropShadow { offset: [offset[0] * scale.x, offset[1] * scale.y], radius: radius * k, color: *color, opacity: *opacity })
            }
            EffectFrame::GradientFill { from, to, angle } => Some(CompositorEffect::GradientFill { from: *from, to: *to, angle: *angle }),
            EffectFrame::Tint { color, amount } => Some(CompositorEffect::Tint { color: *color, amount: *amount }),
            EffectFrame::Stroke { .. } => None,
        })
        .collect()
}

pub fn stroke(frames: &[EffectFrame]) -> Option<(f32, [f32; 4])> {
    frames.iter().find_map(|effect| match effect {
        EffectFrame::Stroke { width, color } => Some((*width, *color)),
        _ => None,
    })
}

pub fn masks(frames: &[MaskFrame], transform: &Affine2, scale: Scale) -> Vec<MaskSpec> {
    frames
        .iter()
        .map(|mask| MaskSpec { geom: geom(&mask.path), transform: matrix(transform), feather: mask.feather * scale.mean(), inverted: mask.inverted, opacity: mask.opacity, mode: MaskMode::Add })
        .collect()
}
