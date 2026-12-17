use crate::Gpu;

use super::*;

pub(crate) struct Scaler {
    pub(super) source_format: wgpu::TextureFormat,
    pub(super) pipeline: wgpu::RenderPipeline,
    pub(super) layout: wgpu::BindGroupLayout,
    pub(super) params: wgpu::Buffer,
    pub(super) sampler: wgpu::Sampler,
    pub(super) source: Option<(wgpu::Texture, wgpu::TextureView, wgpu::BindGroup)>,
}

impl Scaler {
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat, source_format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Monitor scale"),
            source: wgpu::ShaderSource::Wgsl(include_str!("monitor.wgsl").into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Monitor scale"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Monitor scale"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Monitor scale"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_main"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Monitor scale params"),
            size: 80,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Monitor scale"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Self { source_format, pipeline, layout, params, sampler, source: None }
    }

    pub(crate) fn source(&mut self, device: &wgpu::Device, (width, height): (u32, u32)) -> wgpu::TextureView {
        let current = self.source.as_ref().is_some_and(|(texture, ..)| (texture.width(), texture.height()) == (width, height));
        if !current {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Monitor frame"),
                size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.source_format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Monitor scale"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: self.params.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                ],
            });
            self.source = Some((texture, view, group));
        }
        self.source.as_ref().expect("monitor source").1.clone()
    }

    #[cfg(test)]
    pub(crate) fn draw(&self, gpu: &Gpu, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView, area: [u32; 4]) {
        self.draw_transformed(gpu, encoder, target, area, crate::scene::OutputTransform::default());
    }

    pub(crate) fn draw_transformed(
        &self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        area: [u32; 4],
        transform: crate::scene::OutputTransform,
    ) {
        let Some((texture, _, group)) = &self.source else { return };
        let (w, h) = (area[2].max(1) as f32, area[3].max(1) as f32);
        let scale = (texture.width() as f32 / w).max(texture.height() as f32 / h);
        let inset = (transform.inset / 100.0).clamp(0.0, 0.3);
        let (uv_rect, blend_edges, gamma) = transform.wall_uv_and_blend();
        let mask_shape = match transform.mask.shape {
            crate::scene::PostMaskShape::None => 0.0,
            crate::scene::PostMaskShape::Rounded => 1.0,
            crate::scene::PostMaskShape::Ellipse => 2.0,
            crate::scene::PostMaskShape::Arch => 3.0,
        };
        let uniform: [f32; 20] = [
            1.0 / w,
            1.0 / h,
            taps(scale) as f32,
            inset,
            uv_rect[0],
            uv_rect[1],
            uv_rect[2],
            uv_rect[3],
            blend_edges[0],
            blend_edges[1],
            blend_edges[2],
            blend_edges[3],
            gamma,
            mask_shape,
            transform.mask.feather.clamp(0.0, 0.5),
            0.0,
            transform.mask.top.clamp(0.0, 0.45),
            transform.mask.right.clamp(0.0, 0.45),
            transform.mask.bottom.clamp(0.0, 0.45),
            transform.mask.left.clamp(0.0, 0.45),
        ];
        gpu.queue.write_buffer(&self.params, 0, bytemuck::cast_slice(&uniform));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Monitor scale"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });
        if area[2] == 0 || area[3] == 0 {
            return;
        }
        pass.set_viewport(area[0] as f32, area[1] as f32, w, h, 0.0, 1.0);
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    }
}
