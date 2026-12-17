use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::media::MediaTextures;
use crate::output::{OutputRole, Renderer, Resources};
use crate::paint::{DrawList, Painter};
use crate::scene::Scene;
use crate::text::Fonts;
use crate::Gpu;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct Capture {
    resources: Resources,
    renderer: Renderer,
    painter: Painter,
    format: wgpu::TextureFormat,
}

impl Capture {
    pub fn new(role: OutputRole) -> anyhow::Result<Self> {
        Self::with_format(role, FORMAT)
    }

    pub fn with_format(role: OutputRole, format: wgpu::TextureFormat) -> anyhow::Result<Self> {
        let gpu = Arc::new(Gpu::headless()?);
        let resources = Resources { gpu: gpu.clone(), fonts: Fonts::load(), media: MediaTextures::new(gpu.clone()), status: Arc::default() };
        let painter = Painter::new(&gpu.device, format);
        Ok(Self { resources, renderer: Renderer::for_role(role), painter, format })
    }

    pub fn gpu(&self) -> &Arc<Gpu> {
        &self.resources.gpu
    }

    pub fn media(&self) -> &Arc<MediaTextures> {
        &self.resources.media
    }

    pub fn fonts(&self) -> &Arc<Fonts> {
        &self.resources.fonts
    }

    pub fn set_scene(&mut self, scene: Scene, now: Instant) {
        self.renderer.set_scene(scene, &self.resources.media, now);
    }

    pub fn render_shaders(&self) {
        let mut shaders = crate::shader_bg::ShaderBackgrounds::new(&self.resources.gpu.device);
        for (key, frame) in self.resources.media.videos() {
            if let crate::VideoKey::Shader(spec) = key {
                shaders.tick(&self.resources.gpu, &spec, &frame, Instant::now());
            }
        }
    }

    pub fn busy(&self, now: Instant) -> bool {
        !self.renderer.activity(now).settled
    }

    pub fn settle(&mut self, size: (u32, u32), start: Instant, limit: Duration) -> (Vec<u8>, Instant) {
        let mut now = start;
        loop {
            self.render(size, now);
            if !self.busy(now) || now - start >= limit {
                return (self.render(size, now), now);
            }
            std::thread::sleep(Duration::from_millis(5));
            now += Duration::from_millis(50);
        }
    }

    pub fn render(&mut self, size: (u32, u32), now: Instant) -> Vec<u8> {
        self.render_in(size, [0, 0, size.0, size.1], now)
    }

    pub fn render_in(&mut self, size: (u32, u32), area: [u32; 4], now: Instant) -> Vec<u8> {
        let list = self.renderer.frame(&self.resources.fonts, (area[2], area[3]), now);
        let (gpu, fonts, renderer, format) = (&self.resources.gpu, &self.resources.fonts, &mut self.renderer, self.format);
        paint_area_to_rgba(gpu, &mut self.painter, fonts, &list, size, area, format, &mut |painter, encoder, view| {
            renderer.paint_motion(gpu, painter, fonts, encoder, view, format, area)
        })
    }

    pub fn render_transformed(&mut self, size: (u32, u32), transform: crate::scene::OutputTransform, pattern: &crate::scene::OverlayPattern, now: Instant) -> Vec<u8> {
        let mut list = if pattern.replaces_scene() {
            DrawList::new()
        } else {
            self.renderer.frame(&self.resources.fonts, size, now)
        };
        let mut overlay = DrawList::new();
        if *pattern != crate::scene::OverlayPattern::None {
            if pattern.replaces_scene() {
                crate::patterns::draw_pattern(&self.resources.fonts, &mut list, size, pattern);
            } else {
                crate::patterns::draw_pattern(&self.resources.fonts, &mut overlay, size, pattern);
            }
        }
        let gpu = &self.resources.gpu;
        let mut scaler = crate::monitor::Scaler::new(&gpu.device, self.format, self.format);
        let source = scaler.source(&gpu.device, size);
        let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Capture transformed"),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Capture transformed") });
        self.painter.paint(&gpu.device, &gpu.queue, &self.resources.fonts, &list, &source, size, &mut encoder);
        if !pattern.replaces_scene() {
            self.renderer.paint_motion(gpu, &mut self.painter, &self.resources.fonts, &mut encoder, &source, self.format, [0, 0, size.0, size.1]);
        }
        scaler.draw_transformed(gpu, &mut encoder, &view, [0, 0, size.0, size.1], transform);
        if !overlay.is_empty() {
            self.painter.clear = None;
            self.painter.paint_in(&gpu.device, &gpu.queue, &self.resources.fonts, &overlay, &view, [0, 0, size.0, size.1], &mut encoder);
            self.painter.clear = Some(wgpu::Color::BLACK);
        }
        gpu.queue.submit(Some(encoder.finish()));
        read_texture(gpu, &target, size)
    }
}

pub(crate) fn paint_to_rgba(
    gpu: &Gpu,
    painter: &mut Painter,
    fonts: &Fonts,
    list: &DrawList,
    size: (u32, u32),
    format: wgpu::TextureFormat,
    after: &mut dyn FnMut(&mut Painter, &mut wgpu::CommandEncoder, &wgpu::TextureView),
) -> Vec<u8> {
    paint_area_to_rgba(gpu, painter, fonts, list, size, [0, 0, size.0, size.1], format, after)
}

#[allow(clippy::too_many_arguments)]
fn paint_area_to_rgba(
    gpu: &Gpu,
    painter: &mut Painter,
    fonts: &Fonts,
    list: &DrawList,
    size: (u32, u32),
    area: [u32; 4],
    format: wgpu::TextureFormat,
    after: &mut dyn FnMut(&mut Painter, &mut wgpu::CommandEncoder, &wgpu::TextureView),
) -> Vec<u8> {
    {
        let (width, height) = size;
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Capture"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Capture") });
        painter.paint_in(&gpu.device, &gpu.queue, fonts, list, &view, area, &mut encoder);
        after(painter, &mut encoder, &view);
        let row = (width * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Capture readback"),
            size: (row * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(height) },
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        gpu.queue.submit(Some(encoder.finish()));
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let mapped = slice.get_mapped_range().expect("capture readback is mapped");
        let mut pixels = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height as usize {
            let start = y * row as usize;
            pixels.extend_from_slice(&mapped[start..start + width as usize * 4]);
        }
        drop(mapped);
        buffer.unmap();
        if matches!(format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb) {
            for pixel in pixels.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
        }
        pixels
    }
}

pub(crate) fn read_texture(gpu: &Gpu, texture: &wgpu::Texture, size: (u32, u32)) -> Vec<u8> {
    let (width, height) = size;
    let row = (width * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Texture readback"),
        size: (row * height) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Texture readback") });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(height) } },
        wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
    );
    gpu.queue.submit(Some(encoder.finish()));
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
    let mapped = slice.get_mapped_range().expect("readback is mapped");
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height as usize {
        pixels.extend_from_slice(&mapped[y * row as usize..y * row as usize + width as usize * 4]);
    }
    pixels
}

impl OutputRole {
    pub fn for_scene(scene: &Scene) -> Self {
        match scene {
            Scene::Main(_) => OutputRole::Projection,
            Scene::Confidence(_) => OutputRole::Confidence,
        }
    }
}
