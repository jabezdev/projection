use super::mask_post::{MaskPost, MASK_FORMAT};
use super::path::ShapeGeom;
use super::renderer::ShapeRenderer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaskMode {
    Add,
    Subtract,
    Intersect,
}

#[derive(Debug, Clone)]
pub struct MaskSpec {
    pub geom: ShapeGeom,
    pub transform: [f32; 6],
    pub feather: f32,
    pub inverted: bool,
    pub opacity: f32,
    pub mode: MaskMode,
}

struct Targets {
    size: (u32, u32),
    accumulated: wgpu::TextureView,
    scratch_a: wgpu::TextureView,
    scratch_b: wgpu::TextureView,
}

fn target(device: &wgpu::Device, label: &str, size: (u32, u32)) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: size.0.max(1), height: size.1.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: MASK_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

fn clear(encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView, value: f64) {
    let _ = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("Mask clear"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: value, g: value, b: value, a: value }), store: wgpu::StoreOp::Store },
        })],
        depth_stencil_attachment: None,
        occlusion_query_set: None,
        timestamp_writes: None,
        multiview_mask: None,
    });
}

pub struct MaskRenderer {
    device: wgpu::Device,
    shapes: ShapeRenderer,
    post: MaskPost,
    targets: Option<Targets>,
}

impl MaskRenderer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self { device: device.clone(), shapes: ShapeRenderer::new(device, queue, MASK_FORMAT), post: MaskPost::new(device), targets: None }
    }

    fn ensure(&mut self, size: (u32, u32)) {
        if self.targets.as_ref().is_some_and(|t| t.size == size) {
            return;
        }
        self.targets = Some(Targets {
            size,
            accumulated: target(&self.device, "Mask coverage", size),
            scratch_a: target(&self.device, "Mask scratch A", size),
            scratch_b: target(&self.device, "Mask scratch B", size),
        });
    }

    pub fn render(&mut self, encoder: &mut wgpu::CommandEncoder, masks: &[MaskSpec], size: (u32, u32)) -> &wgpu::TextureView {
        self.ensure(size);
        self.shapes.begin_frame();
        let targets = self.targets.as_ref().expect("mask targets");
        let start = match masks.first().map(|m| m.mode) {
            Some(MaskMode::Subtract) | Some(MaskMode::Intersect) | None => 1.0,
            Some(MaskMode::Add) => 0.0,
        };
        clear(encoder, &targets.accumulated, start);
        for mask in masks {
            clear(encoder, &targets.scratch_a, 0.0);
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Mask shape"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &targets.scratch_a,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                    })],
                    depth_stencil_attachment: None,
                    occlusion_query_set: None,
                    timestamp_writes: None,
                    multiview_mask: None,
                });
                self.shapes.draw_fill(&mut pass, &mask.geom, mask.transform, [1.0; 4], size);
            }
            if mask.feather > 0.25 {
                let sigma = mask.feather / 2.0;
                self.post.blur(&self.device, encoder, &targets.scratch_a, &targets.scratch_b, true, sigma);
                self.post.blur(&self.device, encoder, &targets.scratch_b, &targets.scratch_a, false, sigma);
            }
            self.post.composite(&self.device, encoder, &targets.scratch_a, &targets.accumulated, mask.mode, mask.inverted, mask.opacity);
        }
        &targets.accumulated
    }
}
