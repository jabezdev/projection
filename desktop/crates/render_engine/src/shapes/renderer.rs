use super::buffers::{Placement, Ring, Vertex};
use super::path::ShapeGeom;
use super::tessellate::{tolerance_for, Tessellator};

const OUTWARD_SIDE: f32 = -1.0;

struct Transform {
    m: [f32; 6],
    scale: f32,
    viewport: (f32, f32),
}

impl Transform {
    fn new(m: [f32; 6], viewport: (u32, u32)) -> Self {
        let det = (m[0] * m[3] - m[1] * m[2]).abs();
        Self { m, scale: det.sqrt().max(1e-6), viewport: (viewport.0 as f32, viewport.1 as f32) }
    }

    fn point(&self, p: [f32; 2]) -> [f32; 2] {
        [self.m[0] * p[0] + self.m[2] * p[1] + self.m[4], self.m[1] * p[0] + self.m[3] * p[1] + self.m[5]]
    }

    fn vector(&self, v: [f32; 2]) -> [f32; 2] {
        [self.m[0] * v[0] + self.m[2] * v[1], self.m[1] * v[0] + self.m[3] * v[1]]
    }

    fn ndc(&self, p: [f32; 2]) -> [f32; 2] {
        [p[0] / self.viewport.0 * 2.0 - 1.0, 1.0 - p[1] / self.viewport.1 * 2.0]
    }

    fn offset(&self, p: [f32; 2], normal: [f32; 2], px: f32) -> [f32; 2] {
        let base = self.point(p);
        let v = self.vector(normal);
        let k = px / self.scale;
        self.ndc([base[0] + v[0] * k, base[1] + v[1] * k])
    }
}

fn premultiplied(color: [f32; 4]) -> [f32; 4] {
    [color[0] * color[3], color[1] * color[3], color[2] * color[3], color[3]]
}

pub struct ShapeRenderer {
    pipeline: wgpu::RenderPipeline,
    ring: Ring,
    tessellator: Tessellator,
}

impl ShapeRenderer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("shape.wgsl"));
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("Shapes"), bind_group_layouts: &[], immediate_size: 0 });
        let attributes = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32, 2 => Float32, 3 => Float32x4];
        let blend = wgpu::BlendState {
            color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add },
            alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add },
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Shapes"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<Vertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &attributes })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState { format, blend: Some(blend), write_mask: wgpu::ColorWrites::ALL })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Self { pipeline, ring: Ring::new(device, queue), tessellator: Tessellator::default() }
    }

    pub fn begin_frame(&mut self) {
        self.ring.reset();
    }

    pub fn draw_fill(&mut self, pass: &mut wgpu::RenderPass<'_>, geom: &ShapeGeom, transform: [f32; 6], color: [f32; 4], viewport: (u32, u32)) {
        let t = Transform::new(transform, viewport);
        let tolerance = tolerance_for(t.scale);
        let color = premultiplied(color);
        let body = self.tessellator.fill(geom, tolerance);
        let mut vertices: Vec<Vertex> = body
            .vertices
            .iter()
            .map(|v| Vertex { position: t.offset(v.pos, [0.0, 0.0], 0.0), dist: 0.0, half_width: 1.0, color })
            .collect();
        let mut indices = body.indices.clone();
        if geom.is_closed() {
            let fringe = self.tessellator.outline(geom, tolerance);
            let base = vertices.len() as u32;
            for v in &fringe.vertices {
                let outward = v.side == OUTWARD_SIDE;
                let (push, dist) = if outward { (1.0, 1.0) } else { (0.0, 0.0) };
                vertices.push(Vertex { position: t.offset(v.pos, v.normal, push), dist, half_width: 0.5, color });
            }
            indices.extend(fringe.indices.iter().map(|i| i + base));
        }
        self.submit(pass, &vertices, &indices);
    }

    pub fn draw_stroke(&mut self, pass: &mut wgpu::RenderPass<'_>, geom: &ShapeGeom, transform: [f32; 6], width: f32, color: [f32; 4], viewport: (u32, u32)) {
        let t = Transform::new(transform, viewport);
        let tolerance = tolerance_for(t.scale);
        let color = premultiplied(color);
        let half_width = (width * t.scale / 2.0).max(0.0);
        let reach = half_width + 0.5;
        let mesh = self.tessellator.outline(geom, tolerance);
        let vertices: Vec<Vertex> = mesh
            .vertices
            .iter()
            .map(|v| Vertex { position: t.offset(v.pos, v.normal, reach), dist: v.side * reach, half_width, color })
            .collect();
        self.submit(pass, &vertices, &mesh.indices);
    }

    fn submit(&mut self, pass: &mut wgpu::RenderPass<'_>, vertices: &[Vertex], indices: &[u32]) {
        if indices.is_empty() {
            return;
        }
        let Placement { base_vertex, first_index, index_count } = self.ring.push(vertices, indices);
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.ring.vertices.slice(..));
        pass.set_index_buffer(self.ring.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(first_index..first_index + index_count, base_vertex, 0..1);
    }
}
