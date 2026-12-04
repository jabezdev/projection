use std::borrow::Cow;

const SLOT: u64 = 256;
const SLOTS: u64 = 2048;
const PARAM_BYTES: u64 = 128;

pub struct Shared {
    pub device: wgpu::Device,
    queue: wgpu::Queue,
    layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    sampler: wgpu::Sampler,
    dummy: wgpu::TextureView,
    ring: wgpu::Buffer,
    cursor: u64,
    pub format: wgpu::TextureFormat,
}

impl Shared {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let mut entries = vec![wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: wgpu::BufferSize::new(PARAM_BYTES) },
            count: None,
        }];
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 1,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        });
        for binding in 2..6 {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
                count: None,
            });
        }
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("Compositor"), entries: &entries });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("Compositor"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Compositor sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let dummy = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("Compositor dummy"),
                size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let ring = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Compositor params"),
            size: SLOT * SLOTS,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self { device: device.clone(), queue: queue.clone(), layout, pipeline_layout, sampler, dummy, ring, cursor: 0, format }
    }

    pub fn reset(&mut self) {
        self.cursor = 0;
    }

    pub fn push(&mut self, rows: &[[f32; 4]]) -> u32 {
        let mut data = [[0f32; 4]; 8];
        for (slot, row) in data.iter_mut().zip(rows) {
            *slot = *row;
        }
        let offset = (self.cursor % SLOTS) * SLOT;
        self.cursor += 1;
        self.queue.write_buffer(&self.ring, offset, bytemuck::bytes_of(&data));
        offset as u32
    }

    pub fn module(&self, parts: &[&str]) -> wgpu::ShaderModule {
        self.device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("Compositor"), source: wgpu::ShaderSource::Wgsl(Cow::Owned(parts.concat())) })
    }

    pub fn pipeline(&self, module: &wgpu::ShaderModule, vs: &str, fs: &str, blend: Option<wgpu::BlendState>) -> wgpu::RenderPipeline {
        self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(fs),
            layout: Some(&self.pipeline_layout),
            vertex: wgpu::VertexState { module, entry_point: Some(vs), buffers: &[], compilation_options: Default::default() },
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some(fs),
                targets: &[Some(wgpu::ColorTargetState { format: self.format, blend, write_mask: wgpu::ColorWrites::ALL })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        })
    }

    pub fn clear(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        drop(Self::begin(encoder, view, true));
    }

    pub fn run(&self, encoder: &mut wgpu::CommandEncoder, pipeline: &wgpu::RenderPipeline, dst: &wgpu::TextureView, clear: bool, offset: u32, tex: [Option<&wgpu::TextureView>; 4], vertices: u32) {
        self.run_in(encoder, pipeline, dst, None, clear, offset, tex, vertices);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn run_in(&self, encoder: &mut wgpu::CommandEncoder, pipeline: &wgpu::RenderPipeline, dst: &wgpu::TextureView, area: Option<[u32; 4]>, clear: bool, offset: u32, tex: [Option<&wgpu::TextureView>; 4], vertices: u32) {
        let view = |i: usize| tex[i].unwrap_or(&self.dummy);
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Compositor"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &self.ring, offset: 0, size: wgpu::BufferSize::new(PARAM_BYTES) }) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(view(0)) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(view(1)) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(view(2)) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(view(3)) },
            ],
        });
        let mut pass = Self::begin(encoder, dst, clear);
        if let Some([x, y, w, h]) = area {
            pass.set_viewport(x as f32, y as f32, w as f32, h as f32, 0.0, 1.0);
            pass.set_scissor_rect(x, y, w, h);
        }
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[offset]);
        pass.draw(0..vertices, 0..1);
    }

    fn begin<'e>(encoder: &'e mut wgpu::CommandEncoder, view: &wgpu::TextureView, clear: bool) -> wgpu::RenderPass<'e> {
        let load = if clear { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) } else { wgpu::LoadOp::Load };
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Compositor"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        })
    }
}
