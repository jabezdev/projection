use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use crossbeam::channel::{unbounded, Sender};

use crate::frame::{SharedFrame, VideoKey};
use crate::paint::GpuTexture;
use crate::{Gpu, FRAME_CAPACITY};

const MAX_IMAGE: u32 = 3840;
const BLUR_WIDTH: u32 = 480;
const BLUR_MARK: char = '\u{1f}';
pub const BLUR_FILL_PERCENT: u8 = 55;

pub fn blurred_image(path: &str, percent: u8) -> String {
    let raw = blur_request(path).0;
    format!("{percent}{BLUR_MARK}{raw}")
}

fn blur_request(key: &str) -> (&str, Option<u8>) {
    match key.split_once(BLUR_MARK) {
        Some((percent, path)) => (path, percent.parse::<u8>().ok().filter(|p| *p > 0)),
        None => (key, None),
    }
}

fn blur_sigma(percent: u8) -> f32 {
    f32::from(percent.min(100)) / 100.0 * 14.0
}

pub enum ImageState {
    Loading,
    Ready { texture: Arc<GpuTexture>, size: (u32, u32) },
    Failed,
}

pub struct ImageSlot {
    state: Mutex<ImageState>,
}

impl ImageSlot {
    pub fn ready(&self) -> Option<(Arc<GpuTexture>, (u32, u32))> {
        match &*self.state.lock().expect("image slot poisoned") {
            ImageState::Ready { texture, size } => Some((texture.clone(), *size)),
            _ => None,
        }
    }

    pub fn failed(&self) -> bool {
        matches!(&*self.state.lock().expect("image slot poisoned"), ImageState::Failed)
    }
}

pub struct MediaTextures {
    gpu: Arc<Gpu>,
    videos: Mutex<HashMap<VideoKey, Arc<SharedFrame>>>,
    images: Mutex<HashMap<String, Arc<ImageSlot>>>,
    loads: Sender<(String, Arc<ImageSlot>)>,
}

impl MediaTextures {
    pub fn new(gpu: Arc<Gpu>) -> Arc<Self> {
        let (loads, requests) = unbounded::<(String, Arc<ImageSlot>)>();
        let loader_gpu = gpu.clone();
        std::thread::Builder::new()
            .name("image-loader".into())
            .spawn(move || {
                for (path, slot) in requests {
                    let state = match load_image(&loader_gpu, &path) {
                        Ok((texture, size)) => ImageState::Ready { texture, size },
                        Err(e) => {
                            log::error!("Loading image {path}: {e:#}");
                            ImageState::Failed
                        }
                    };
                    *slot.state.lock().expect("image slot poisoned") = state;
                }
            })
            .expect("spawning image loader");
        Arc::new(Self { gpu, videos: Mutex::default(), images: Mutex::default(), loads })
    }

    pub fn video(&self, key: &VideoKey) -> Arc<SharedFrame> {
        self.videos
            .lock()
            .expect("video textures poisoned")
            .entry(key.clone())
            .or_insert_with(|| Arc::new(SharedFrame::new(&self.gpu.device, FRAME_CAPACITY.0, FRAME_CAPACITY.1)))
            .clone()
    }

    pub fn image(&self, path: &str) -> Arc<ImageSlot> {
        let mut images = self.images.lock().expect("image textures poisoned");
        if let Some(slot) = images.get(path) {
            return slot.clone();
        }
        let slot = Arc::new(ImageSlot { state: Mutex::new(ImageState::Loading) });
        images.insert(path.to_string(), slot.clone());
        let _ = self.loads.send((path.to_string(), slot.clone()));
        slot
    }

    pub fn videos(&self) -> Vec<(VideoKey, Arc<SharedFrame>)> {
        self.videos.lock().expect("video textures poisoned").iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }

    pub fn retain(&self, videos: &HashSet<VideoKey>, images: &HashSet<String>) {
        self.videos.lock().expect("video textures poisoned").retain(|key, _| videos.contains(key));
        self.images.lock().expect("image textures poisoned").retain(|path, _| images.contains(path));
    }
}

fn load_image(gpu: &Gpu, key: &str) -> anyhow::Result<(Arc<GpuTexture>, (u32, u32))> {
    use image::ImageDecoder;
    let (path, blur) = blur_request(key);
    let mut decoder = image::ImageReader::open(path)?.with_guessed_format()?.into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut decoded = image::DynamicImage::from_decoder(decoder)?;
    decoded.apply_orientation(orientation);
    let limit = MAX_IMAGE.min(gpu.device.limits().max_texture_dimension_2d);
    if decoded.width() > limit || decoded.height() > limit {
        decoded = decoded.resize(limit, limit, image::imageops::FilterType::Triangle);
    }
    if let Some(percent) = blur {
        decoded = soften(decoded, percent);
    }
    let rgba = decoded.to_rgba8();
    let (width, height) = rgba.dimensions();
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Image"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        &rgba,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: Some(height) },
        wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
    );
    gpu.queue.submit(None);
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    Ok((Arc::new(GpuTexture { id: GpuTexture::next_id(), view, owner: Some(texture) }), (width, height)))
}

fn soften(decoded: image::DynamicImage, percent: u8) -> image::DynamicImage {
    let small = if decoded.width() > BLUR_WIDTH { decoded.resize(BLUR_WIDTH, BLUR_WIDTH * 4, image::imageops::FilterType::Triangle) } else { decoded };
    image::DynamicImage::ImageRgba8(image::imageops::fast_blur(&small.to_rgba8(), blur_sigma(percent)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blurred_key_names_the_file_and_the_amount() {
        assert_eq!(blur_request(&blurred_image("/media/hills.png", 40)), ("/media/hills.png", Some(40)));
        assert_eq!(blur_request(&blurred_image(&blurred_image("/media/hills.png", 40), 55)), ("/media/hills.png", Some(55)));
        assert_eq!(blur_request("/media/hills.png"), ("/media/hills.png", None));
        assert_eq!(blur_request(&blurred_image("/media/hills.png", 0)).1, None);
    }

    #[test]
    fn blurring_shrinks_the_picture_and_smooths_an_edge() {
        let mut edge = image::RgbaImage::new(960, 540);
        for (x, _, pixel) in edge.enumerate_pixels_mut() {
            *pixel = if x < 480 { image::Rgba([0, 0, 0, 255]) } else { image::Rgba([255, 255, 255, 255]) };
        }
        let soft = soften(image::DynamicImage::ImageRgba8(edge), 60).to_rgba8();
        assert_eq!(soft.width(), BLUR_WIDTH);
        let middle = soft.get_pixel(soft.width() / 2, soft.height() / 2)[0];
        assert!(middle > 40 && middle < 215, "the hard edge became a gradient: {middle}");
    }
}
