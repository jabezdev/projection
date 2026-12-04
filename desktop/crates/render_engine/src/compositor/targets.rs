const EVICT_AFTER: u32 = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    Full,
    Half,
    Quarter,
}

impl Scale {
    pub fn apply(self, size: (u32, u32)) -> (u32, u32) {
        let div = match self {
            Scale::Full => 1,
            Scale::Half => 2,
            Scale::Quarter => 4,
        };
        ((size.0 / div).max(1), (size.1 / div).max(1))
    }
}

#[derive(Clone)]
pub struct Target {
    pub id: usize,
    pub size: (u32, u32),
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
}

struct Slot {
    target: Target,
    free: bool,
    idle: u32,
}

pub struct TargetPool {
    device: wgpu::Device,
    format: wgpu::TextureFormat,
    slots: Vec<Slot>,
    next_id: usize,
}

impl TargetPool {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        Self { device: device.clone(), format, slots: Vec::new(), next_id: 0 }
    }

    pub fn acquire(&mut self, size: (u32, u32)) -> Target {
        let size = (size.0.max(1), size.1.max(1));
        if let Some(slot) = self.slots.iter_mut().find(|s| s.free && s.target.size == size) {
            slot.free = false;
            slot.idle = 0;
            return slot.target.clone();
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Compositor target"),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let target = Target { id: self.next_id, size, texture, view };
        self.next_id += 1;
        self.slots.push(Slot { target: target.clone(), free: false, idle: 0 });
        target
    }

    pub fn acquire_scaled(&mut self, size: (u32, u32), scale: Scale) -> Target {
        self.acquire(scale.apply(size))
    }

    pub fn release(&mut self, target: &Target) {
        if let Some(slot) = self.slots.iter_mut().find(|s| s.target.id == target.id) {
            slot.free = true;
        }
    }

    pub fn end_frame(&mut self) {
        for slot in &mut self.slots {
            slot.idle = if slot.free { slot.idle + 1 } else { 0 };
            slot.free = true;
        }
        self.slots.retain(|s| s.idle < EVICT_AFTER);
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }
}
