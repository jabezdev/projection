use super::shared::Shared;
use super::targets::{Target, TargetPool};

const MAX_LEVELS: u32 = 6;

pub fn plan(radius: f32) -> (u32, f32) {
    let radius = radius.max(0.5);
    let levels = (radius.log2().ceil() as u32).clamp(1, MAX_LEVELS);
    let offset = (radius / (1u32 << levels) as f32 * 2.0).clamp(0.5, 4.0);
    (levels, offset)
}

pub struct Blur {
    down: wgpu::RenderPipeline,
    up: wgpu::RenderPipeline,
}

impl Blur {
    pub fn new(shared: &Shared) -> Self {
        let module = shared.module(&[include_str!("common.wgsl"), include_str!("blur.wgsl")]);
        Self { down: shared.pipeline(&module, "vs_full", "fs_down", None), up: shared.pipeline(&module, "vs_full", "fs_up", None) }
    }

    pub fn run(&self, shared: &mut Shared, pool: &mut TargetPool, encoder: &mut wgpu::CommandEncoder, src: &Target, radius: f32) -> Target {
        let (levels, offset) = plan(radius);
        let mut chain: Vec<Target> = Vec::new();
        for _ in 0..levels {
            let from = chain.last().unwrap_or(src);
            let size = ((from.size.0 / 2).max(1), (from.size.1 / 2).max(1));
            let to = pool.acquire(size);
            let at = shared.push(&[[1.0 / from.size.0 as f32, 1.0 / from.size.1 as f32, offset, 0.0]]);
            shared.run(encoder, &self.down, &to.view, true, at, [Some(&from.view), None, None, None], 3);
            chain.push(to);
        }
        let mut out = None;
        for i in (0..chain.len()).rev() {
            let to = if i == 0 { pool.acquire(src.size) } else { chain[i - 1].clone() };
            let from = &chain[i];
            let at = shared.push(&[[1.0 / from.size.0 as f32, 1.0 / from.size.1 as f32, offset, 0.0]]);
            shared.run(encoder, &self.up, &to.view, true, at, [Some(&from.view), None, None, None], 3);
            if i == 0 {
                out = Some(to);
            }
        }
        for t in &chain {
            pool.release(t);
        }
        out.expect("blur has at least one level")
    }
}
