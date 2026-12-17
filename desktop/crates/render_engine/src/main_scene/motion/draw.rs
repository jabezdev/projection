use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use motion::{Affine2, LayerFrame, LayerFrameKind};

use crate::compositor::Target;
use crate::media::ImageSlot;
use crate::paint::{fit, DrawList, Painter, Rect};
use crate::scene::Fit;
use crate::shapes::{ShapeGeom, ShapeRenderer};
use crate::text::Fonts;
use crate::Gpu;

use super::mapping::{self, Scale};
use super::text_cache::TextCache;

pub fn flush(gpu: &Gpu, encoder: &mut wgpu::CommandEncoder) {
    let fresh = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Motion") });
    let old = std::mem::replace(encoder, fresh);
    gpu.queue.submit(Some(old.finish()));
}

pub struct Draw<'a> {
    pub gpu: &'a Gpu,
    pub painter: &'a mut Painter,
    pub fonts: &'a Fonts,
    pub shapes: &'a mut ShapeRenderer,
    pub texts: &'a RefCell<TextCache>,
    pub images: &'a HashMap<String, Arc<ImageSlot>>,
    pub scale: Scale,
}

fn tint(color: [f32; 4], opacity: f32) -> [f32; 4] {
    [color[0], color[1], color[2], color[3] * opacity]
}

impl Draw<'_> {
    pub fn paint(&mut self, encoder: &mut wgpu::CommandEncoder, target: &Target, list: &mut DrawList) {
        flush(self.gpu, encoder);
        self.painter.paint_in(&self.gpu.device, &self.gpu.queue, self.fonts, list, &target.view, [0, 0, target.size.0, target.size.1], encoder);
        *list = DrawList::new();
    }

    fn shape(&mut self, encoder: &mut wgpu::CommandEncoder, target: &Target, geom: &ShapeGeom, xf: &Affine2, fill: [f32; 4], stroke: Option<(f32, [f32; 4])>) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Motion shape"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });
        let m = mapping::matrix(xf);
        if fill[3] > 0.0 {
            self.shapes.draw_fill(&mut pass, geom, m, fill, target.size);
        }
        if let Some((width, color)) = stroke {
            self.shapes.draw_stroke(&mut pass, geom, m, width * self.scale.mean(), color, target.size);
        }
    }

    pub fn content(&mut self, encoder: &mut wgpu::CommandEncoder, target: &Target, pending: &mut DrawList, layer: &LayerFrame, xf: &Affine2, opacity: f32) {
        let stroke = mapping::stroke(&layer.effects);
        match &layer.kind {
            LayerFrameKind::Text { text, style, glyphs } => {
                let laid = self.texts.borrow_mut().get(self.fonts, text, style);
                let scaled = stroke.map(|(w, c)| (w * self.scale.mean(), c));
                let origin = text_origin(&laid.layout, style);
                pending.push_motion_text(&laid.layout, glyphs, origin_shift(xf, origin), opacity, style.color, scaled);
            }
            LayerFrameKind::Shape { path, fill } => {
                self.paint(encoder, target, pending);
                self.shape(encoder, target, &mapping::geom(path), xf, tint(*fill, opacity), stroke);
            }
            LayerFrameKind::Solid { color, w, h } => {
                self.paint(encoder, target, pending);
                let origin = xf.apply([w / 2.0, h / 2.0]);
                let placed = Affine2 { tx: origin[0], ty: origin[1], ..*xf };
                self.shape(encoder, target, &ShapeGeom::Rect { w: *w, h: *h, radius: 0.0 }, &placed, tint(*color, opacity), None);
            }
            LayerFrameKind::Image { src, w, h, fit: mode } => {
                let Some((texture, size)) = self.images.get(src).and_then(|slot| slot.ready()) else { return };
                let (width, height) = (w * xf.a.abs(), h * xf.d.abs());
                let area = Rect::new(xf.tx - width / 2.0, xf.ty - height / 2.0, width, height);
                let (rect, uv) = fit(size, area, image_fit(*mode));
                pending.image(rect, uv, &texture, opacity);
            }
        }
    }
}

fn text_origin(layout: &crate::text::TextLayout, style: &motion::TextStyle) -> [f32; 2] {
    let width = style.box_width.unwrap_or(layout.width);
    let x = match style.align {
        motion::TextAlign::Left => 0.0,
        motion::TextAlign::Center => width * 0.5,
        motion::TextAlign::Right => width,
    };
    let y = match style.vertical {
        motion::TextVertical::Top => 0.0,
        motion::TextVertical::Middle => layout.height * 0.5,
        motion::TextVertical::Bottom => layout.height,
    };
    [x, y]
}

fn origin_shift(xf: &Affine2, [dx, dy]: [f32; 2]) -> Affine2 {
    Affine2 { tx: xf.tx - xf.a * dx - xf.c * dy, ty: xf.ty - xf.b * dx - xf.d * dy, ..*xf }
}

fn image_fit(mode: motion::ImageFit) -> Fit {
    match mode {
        motion::ImageFit::Contain => Fit::Contain,
        motion::ImageFit::Cover => Fit::Cover,
        motion::ImageFit::Stretch => Fit::Stretch,
    }
}
