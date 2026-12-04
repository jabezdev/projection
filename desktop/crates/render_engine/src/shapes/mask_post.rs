use wgpu::util::DeviceExt;

use super::mask::MaskMode;

pub const MASK_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

pub struct MaskPost {
    layout: wgpu::BindGroupLayout,
    blur: wgpu::RenderPipeline,
    add: wgpu::RenderPipeline,
    subtract: wgpu::RenderPipeline,
    intersect: wgpu::RenderPipeline,
}

fn blend(src: wgpu::BlendFactor, dst: wgpu::BlendFactor) -> wgpu::BlendState {
    let component = wgpu::BlendComponent { src_factor: src, dst_factor: dst, operation: wgpu::BlendOperation::Add };
    wgpu::BlendState { color: component, alpha: component }
}

impl MaskPost {
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("mask.wgsl"));
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Mask post"),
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
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("Mask post"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let make = |entry: &str, blend: Option<wgpu::BlendState>| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Mask post"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs_main"), buffers: &[], compilation_options: Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(entry),
                    targets: &[Some(wgpu::ColorTargetState { format: MASK_FORMAT, blend, write_mask: wgpu::ColorWrites::ALL })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        use wgpu::BlendFactor::{One, OneMinusSrcAlpha, Src, Zero};
        Self {
            blur: make("fs_blur", None),
            add: make("fs_composite", Some(blend(One, OneMinusSrcAlpha))),
            subtract: make("fs_composite", Some(blend(Zero, OneMinusSrcAlpha))),
            intersect: make("fs_composite", Some(blend(Zero, Src))),
            layout,
        }
    }

    fn group(&self, device: &wgpu::Device, params: [f32; 4], source: &wgpu::TextureView) -> wgpu::BindGroup {
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Mask params"),
            contents: bytemuck::cast_slice(&params),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Mask post"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(source) },
            ],
        })
    }

    fn run(&self, encoder: &mut wgpu::CommandEncoder, pipeline: &wgpu::RenderPipeline, group: &wgpu::BindGroup, target: &wgpu::TextureView) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Mask post"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    }

    pub fn blur(&self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, source: &wgpu::TextureView, target: &wgpu::TextureView, horizontal: bool, sigma: f32) {
        let radius = (sigma * 3.0).ceil().clamp(1.0, 48.0);
        let dir = if horizontal { [1.0, 0.0] } else { [0.0, 1.0] };
        let group = self.group(device, [dir[0], dir[1], sigma, radius], source);
        self.run(encoder, &self.blur, &group, target);
    }

    pub fn composite(&self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, source: &wgpu::TextureView, target: &wgpu::TextureView, mode: MaskMode, inverted: bool, opacity: f32) {
        let (pipeline, intersect) = match mode {
            MaskMode::Add => (&self.add, 0.0),
            MaskMode::Subtract => (&self.subtract, 0.0),
            MaskMode::Intersect => (&self.intersect, 1.0),
        };
        let group = self.group(device, [if inverted { 1.0 } else { 0.0 }, opacity.clamp(0.0, 1.0), intersect, 0.0], source);
        self.run(encoder, pipeline, &group, target);
    }
}
