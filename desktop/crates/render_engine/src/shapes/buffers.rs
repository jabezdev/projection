use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 2],
    pub dist: f32,
    pub half_width: f32,
    pub color: [f32; 4],
}

pub struct Placement {
    pub base_vertex: i32,
    pub first_index: u32,
    pub index_count: u32,
}

pub struct Ring {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pub vertices: wgpu::Buffer,
    pub indices: wgpu::Buffer,
    vertex_cap: u64,
    index_cap: u64,
    vertex_used: u64,
    index_used: u64,
}

fn make(device: &wgpu::Device, label: &str, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: size * 4, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
}

impl Ring {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let (vertex_cap, index_cap) = (16 * 1024, 64 * 1024);
        Self {
            device: device.clone(),
            queue: queue.clone(),
            vertices: make(device, "Shape vertices", vertex_cap * 8, wgpu::BufferUsages::VERTEX),
            indices: make(device, "Shape indices", index_cap, wgpu::BufferUsages::INDEX),
            vertex_cap,
            index_cap,
            vertex_used: 0,
            index_used: 0,
        }
    }

    pub fn reset(&mut self) {
        self.vertex_used = 0;
        self.index_used = 0;
    }

    pub fn push(&mut self, vertices: &[Vertex], indices: &[u32]) -> Placement {
        let (nv, ni) = (vertices.len() as u64, indices.len() as u64);
        if self.vertex_used + nv > self.vertex_cap {
            self.vertex_cap = (self.vertex_cap * 2).max(nv);
            self.vertices = make(&self.device, "Shape vertices", self.vertex_cap * 8, wgpu::BufferUsages::VERTEX);
            self.vertex_used = 0;
        }
        if self.index_used + ni > self.index_cap {
            self.index_cap = (self.index_cap * 2).max(ni);
            self.indices = make(&self.device, "Shape indices", self.index_cap, wgpu::BufferUsages::INDEX);
            self.index_used = 0;
        }
        let placement = Placement { base_vertex: self.vertex_used as i32, first_index: self.index_used as u32, index_count: ni as u32 };
        self.queue.write_buffer(&self.vertices, self.vertex_used * 32, bytemuck::cast_slice(vertices));
        self.queue.write_buffer(&self.indices, self.index_used * 4, bytemuck::cast_slice(indices));
        self.vertex_used += nv;
        self.index_used += ni;
        placement
    }
}
