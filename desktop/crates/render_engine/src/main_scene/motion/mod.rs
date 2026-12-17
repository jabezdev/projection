mod draw;
mod envelope;
mod layers;
mod mapping;
mod text_cache;
mod timing;

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use crate::media::{ImageSlot, MediaTextures};
use crate::compositor::{CompositeParams, Compositor};
use crate::paint::{DrawList, Painter};
use crate::scene::{Activity, MotionSceneInput};
use crate::shapes::{MaskRenderer, ShapeRenderer};
use crate::text::Fonts;
use crate::Gpu;

pub use draw::flush;
use draw::Draw;
use mapping::Scale;
use text_cache::TextCache;

pub use timing::now_ms;

struct Gears {
    format: wgpu::TextureFormat,
    compositor: Compositor,
    shapes: ShapeRenderer,
    masks: MaskRenderer,
}

impl Gears {
    fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        Self {
            format,
            compositor: Compositor::new(&gpu.device, &gpu.queue, format),
            shapes: ShapeRenderer::new(&gpu.device, &gpu.queue, format),
            masks: MaskRenderer::new(&gpu.device, &gpu.queue),
        }
    }
}

pub struct MotionContext<'a> {
    pub gpu: &'a Gpu,
    pub painter: &'a mut Painter,
    pub fonts: &'a Fonts,
    pub encoder: &'a mut wgpu::CommandEncoder,
    pub view: &'a wgpu::TextureView,
    pub format: wgpu::TextureFormat,
    pub area: [u32; 4],
    pub now_ms: i64,
}

#[derive(Default)]
pub struct MotionStage {
    inputs: Vec<MotionSceneInput>,
    texts: RefCell<TextCache>,
    images: HashMap<String, Arc<ImageSlot>>,
    gears: Option<Gears>,
}

impl MotionStage {
    pub fn set(&mut self, inputs: Vec<MotionSceneInput>, media: &MediaTextures) {
        self.images = inputs.iter().flat_map(|i| i.image_sources()).map(|src| (src.to_string(), media.image(src))).collect();
        self.inputs = inputs;
    }

    pub fn active(&self) -> bool {
        !self.inputs.is_empty()
    }

    pub fn activity(&self, now_ms: i64) -> Activity {
        let loading = self.images.values().any(|slot| slot.ready().is_none() && !slot.failed());
        let own = timing::activity(&self.inputs, now_ms);
        Activity { redraw: own.redraw || loading, settled: own.settled && !loading, loading, ..own }
    }

    pub fn paint(&mut self, ctx: MotionContext) {
        let MotionContext { gpu, painter, fonts, encoder, view, format, area, now_ms } = ctx;
        for index in 0..self.inputs.len() {
            self.paint_one(index, gpu, &mut *painter, fonts, &mut *encoder, view, format, area, now_ms);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_one(&mut self, index: usize, gpu: &Gpu, painter: &mut Painter, fonts: &Fonts, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView, format: wgpu::TextureFormat, area: [u32; 4], now_ms: i64) {
        let input = &self.inputs[index];
        let size = (area[2], area[3]);
        if size.0 == 0 || size.1 == 0 {
            return;
        }
        if self.gears.as_ref().is_some_and(|g| g.format != format) {
            self.gears = None;
        }
        let gears = self.gears.get_or_insert_with(|| Gears::new(gpu, format));
        let template = &input.template;
        let scale = Scale { x: size.0 as f32 / template.width.max(1) as f32, y: size.1 as f32 / template.height.max(1) as f32 };
        let playhead = timing::playhead(input, now_ms);
        let mut frame = motion::evaluate(template, &playhead, &input.fields, &|id| self.texts.borrow_mut().units_for(fonts, template, &input.fields, id));
        let (region, local) = timing::current(input, now_ms);
        if let Some(effect) = envelope::chosen(&input.effects, region) {
            envelope::apply(&mut frame, &envelope::envelope(effect, region, local));
        }

        gears.compositor.begin_frame(size);
        gears.shapes.begin_frame();
        let stage = gears.compositor.layer_target(encoder);
        let hidden = layers::hidden_mattes(&frame);
        let mut pending = DrawList::new();
        let mut draw = Draw { gpu, painter, fonts, shapes: &mut gears.shapes, texts: &self.texts, images: &self.images, scale };
        for (index, layer) in frame.layers.iter().enumerate() {
            if hidden[index] || layer.opacity <= 0.0 {
                continue;
            }
            if layers::is_simple(layer) {
                draw.content(encoder, &stage, &mut pending, layer, &scale.apply(&layer.transform), layer.opacity);
            } else {
                draw.paint(encoder, &stage, &mut pending);
                layers::complex(&mut draw, &mut gears.compositor, &mut gears.masks, encoder, &stage, &frame, layer);
            }
        }
        draw.paint(encoder, &stage, &mut pending);
        gears.compositor.composite_in(encoder, &stage, view, Some(area), &CompositeParams::new());
        gears.compositor.release(&stage);
        gears.compositor.end_frame();
        flush(gpu, encoder);
    }
}
