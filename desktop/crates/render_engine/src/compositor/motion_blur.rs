use super::shared::Shared;
use super::targets::{Target, TargetPool};

pub const MIN_SAMPLES: u32 = 2;
pub const MAX_SAMPLES: u32 = 8;

pub struct MotionBlur {
    accumulate: wgpu::RenderPipeline,
}

impl MotionBlur {
    pub fn new(shared: &Shared) -> Self {
        use wgpu::BlendFactor as F;
        let module = shared.module(&[include_str!("common.wgsl"), include_str!("motion_blur.wgsl")]);
        let add = wgpu::BlendComponent { src_factor: F::One, dst_factor: F::One, operation: wgpu::BlendOperation::Add };
        let blend = wgpu::BlendState { color: add, alpha: add };
        Self { accumulate: shared.pipeline(&module, "vs_full", "fs_accum", Some(blend)) }
    }

    pub fn run<F>(&self, shared: &mut Shared, pool: &mut TargetPool, encoder: &mut wgpu::CommandEncoder, size: (u32, u32), samples: u32, mut render: F) -> Target
    where
        F: FnMut(&mut wgpu::CommandEncoder, &Target, f32),
    {
        let samples = samples.clamp(MIN_SAMPLES, MAX_SAMPLES);
        let weight = 1.0 / samples as f32;
        let accum = pool.acquire(size);
        shared.clear(encoder, &accum.view);
        for i in 0..samples {
            let sub = pool.acquire(size);
            shared.clear(encoder, &sub.view);
            render(encoder, &sub, (i as f32 + 0.5) * weight);
            let at = shared.push(&[[weight, 0.0, 0.0, 0.0]]);
            shared.run(encoder, &self.accumulate, &accum.view, false, at, [Some(&sub.view), None, None, None], 3);
            pool.release(&sub);
        }
        accum
    }
}
