use super::blur::Blur;
use super::shared::Shared;
use super::targets::{Target, TargetPool};

#[derive(Clone, Debug, PartialEq)]
pub enum CompositorEffect {
    Glow { radius: f32, intensity: f32, color: [f32; 4] },
    Blur { radius: f32 },
    DropShadow { offset: [f32; 2], radius: f32, color: [f32; 4], opacity: f32 },
    Tint { color: [f32; 4], amount: f32 },
    GradientFill { from: [f32; 4], to: [f32; 4], angle: f32 },
}

pub struct Effects {
    shadow_extract: wgpu::RenderPipeline,
    shadow_comp: wgpu::RenderPipeline,
    glow_comp: wgpu::RenderPipeline,
    tint: wgpu::RenderPipeline,
    gradient: wgpu::RenderPipeline,
}

impl Effects {
    pub fn new(shared: &Shared) -> Self {
        let module = shared.module(&[include_str!("common.wgsl"), include_str!("effects.wgsl")]);
        let make = |fs: &str| shared.pipeline(&module, "vs_full", fs, None);
        Self {
            shadow_extract: make("fs_shadow_extract"),
            shadow_comp: make("fs_shadow_comp"),
            glow_comp: make("fs_glow_comp"),
            tint: make("fs_tint"),
            gradient: make("fs_gradient"),
        }
    }

    pub fn apply(&self, shared: &mut Shared, pool: &mut TargetPool, blur: &Blur, encoder: &mut wgpu::CommandEncoder, target: &mut Target, effects: &[CompositorEffect]) {
        for effect in effects {
            let next = match effect {
                CompositorEffect::Blur { radius } => {
                    if *radius <= 0.0 {
                        continue;
                    }
                    blur.run(shared, pool, encoder, target, *radius)
                }
                CompositorEffect::Glow { radius, intensity, color } => {
                    let blurred = blur.run(shared, pool, encoder, target, *radius);
                    let out = self.pass(shared, pool, encoder, &self.glow_comp, target, Some(&blurred), &[*color, [*intensity, 0.0, 0.0, 0.0]]);
                    pool.release(&blurred);
                    out
                }
                CompositorEffect::DropShadow { offset, radius, color, opacity } => {
                    let silhouette = self.pass(shared, pool, encoder, &self.shadow_extract, target, None, &[*color, [*opacity, 0.0, 0.0, 0.0]]);
                    let soft = if *radius > 0.0 { blur.run(shared, pool, encoder, &silhouette, *radius) } else { silhouette.clone() };
                    if soft.id != silhouette.id {
                        pool.release(&silhouette);
                    }
                    let shift = [offset[0] / target.size.0 as f32, offset[1] / target.size.1 as f32, 0.0, 0.0];
                    let out = self.pass(shared, pool, encoder, &self.shadow_comp, target, Some(&soft), &[shift]);
                    pool.release(&soft);
                    out
                }
                CompositorEffect::Tint { color, amount } => self.pass(shared, pool, encoder, &self.tint, target, None, &[*color, [*amount, 0.0, 0.0, 0.0]]),
                CompositorEffect::GradientFill { from, to, angle } => self.pass(shared, pool, encoder, &self.gradient, target, None, &[*from, *to, [angle.to_radians(), 0.0, 0.0, 0.0]]),
            };
            pool.release(target);
            *target = next;
        }
    }

    fn pass(&self, shared: &mut Shared, pool: &mut TargetPool, encoder: &mut wgpu::CommandEncoder, pipeline: &wgpu::RenderPipeline, src: &Target, extra: Option<&Target>, params: &[[f32; 4]]) -> Target {
        let out = pool.acquire(src.size);
        let at = shared.push(params);
        shared.run(encoder, pipeline, &out.view, true, at, [Some(&src.view), extra.map(|t| &t.view), None, None], 3);
        out
    }
}
