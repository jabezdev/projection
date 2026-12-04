mod blend;
mod blur;
mod effects;
mod motion_blur;
mod shared;
mod targets;

pub use blend::{CompositeBlend, CompositeParams, MatteMode};
pub use effects::CompositorEffect;
pub use targets::{Scale, Target};

use blend::Blend;
use blur::Blur;
use effects::Effects;
use motion_blur::MotionBlur;
use shared::Shared;
use targets::TargetPool;

pub struct Compositor {
    shared: Shared,
    pool: TargetPool,
    blur: Blur,
    effects: Effects,
    blend: Blend,
    motion_blur: MotionBlur,
    frame_size: (u32, u32),
}

impl Compositor {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let shared = Shared::new(device, queue, format);
        Self {
            pool: TargetPool::new(device, format),
            blur: Blur::new(&shared),
            effects: Effects::new(&shared),
            blend: Blend::new(&shared),
            motion_blur: MotionBlur::new(&shared),
            shared,
            frame_size: (1, 1),
        }
    }

    pub fn begin_frame(&mut self, size: (u32, u32)) {
        self.frame_size = (size.0.max(1), size.1.max(1));
        self.shared.reset();
    }

    pub fn end_frame(&mut self) {
        self.pool.end_frame();
    }

    pub fn layer_target(&mut self, encoder: &mut wgpu::CommandEncoder) -> Target {
        self.scaled_target(encoder, Scale::Full)
    }

    pub fn scaled_target(&mut self, encoder: &mut wgpu::CommandEncoder, scale: Scale) -> Target {
        let target = self.pool.acquire_scaled(self.frame_size, scale);
        self.shared.clear(encoder, &target.view);
        target
    }

    pub fn release(&mut self, target: &Target) {
        self.pool.release(target);
    }

    pub fn apply_effects(&mut self, encoder: &mut wgpu::CommandEncoder, target: &mut Target, effects: &[CompositorEffect]) {
        self.effects.apply(&mut self.shared, &mut self.pool, &self.blur, encoder, target, effects);
    }

    pub fn blur(&mut self, encoder: &mut wgpu::CommandEncoder, src: &Target, radius: f32) -> Target {
        self.blur.run(&mut self.shared, &mut self.pool, encoder, src, radius)
    }

    pub fn composite(&mut self, encoder: &mut wgpu::CommandEncoder, src: &Target, dst_view: &wgpu::TextureView, params: &CompositeParams) {
        self.composite_in(encoder, src, dst_view, None, params);
    }

    pub fn composite_in(&mut self, encoder: &mut wgpu::CommandEncoder, src: &Target, dst_view: &wgpu::TextureView, area: Option<[u32; 4]>, params: &CompositeParams) {
        let mut params = CompositeParams { transform: params.transform, opacity: params.opacity, blend: params.blend, matte: params.matte, mask: params.mask };
        if params.blend == CompositeBlend::Overlay {
            params.blend = CompositeBlend::Normal;
        }
        self.blend.draw(&mut self.shared, encoder, src, dst_view, self.frame_size, area, None, &params);
    }

    pub fn composite_to(&mut self, encoder: &mut wgpu::CommandEncoder, src: &Target, dst: &Target, params: &CompositeParams) {
        if params.blend != CompositeBlend::Overlay {
            self.blend.draw(&mut self.shared, encoder, src, &dst.view, dst.size, None, None, params);
            return;
        }
        let copy = self.pool.acquire(dst.size);
        encoder.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo { texture: &dst.texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyTextureInfo { texture: &copy.texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::Extent3d { width: dst.size.0, height: dst.size.1, depth_or_array_layers: 1 },
        );
        self.blend.draw(&mut self.shared, encoder, src, &dst.view, dst.size, None, Some(&copy.view), params);
        self.pool.release(&copy);
    }

    pub fn motion_blur<F>(&mut self, encoder: &mut wgpu::CommandEncoder, samples: u32, render: F) -> Target
    where
        F: FnMut(&mut wgpu::CommandEncoder, &Target, f32),
    {
        self.motion_blur.run(&mut self.shared, &mut self.pool, encoder, self.frame_size, samples, render)
    }
}
