use crate::shapes::{PathPoint, ShapeGeom, ShapeRenderer};
use crate::Gpu;

const PEN_WIDTH: f32 = 0.006;
const HIGHLIGHT_WIDTH: f32 = 0.028;
const HIGHLIGHT_ALPHA: f32 = 0.4;
const SPOTLIGHT_RADIUS: f32 = 0.11;
const DIM: f32 = 0.72;
const IDENTITY: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

#[derive(Debug, Clone, PartialEq)]
pub struct PenStroke {
    pub points: Vec<[f32; 2]>,
    pub color: [f32; 3],
    pub highlight: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DrawingScene {
    pub strokes: Vec<PenStroke>,
    pub spotlight: Option<[f32; 2]>,
}

impl DrawingScene {
    pub fn is_empty(&self) -> bool {
        self.strokes.is_empty() && self.spotlight.is_none()
    }
}

#[derive(Default)]
pub struct DrawingStage {
    shapes: Option<(wgpu::TextureFormat, ShapeRenderer)>,
}

fn path(points: &[[f32; 2]], size: (f32, f32)) -> ShapeGeom {
    let mut placed: Vec<[f32; 2]> = points.iter().map(|p| [p[0] * size.0, p[1] * size.1]).collect();
    if placed.len() == 1 {
        placed.push([placed[0][0] + 0.1, placed[0][1]]);
    }
    let points = placed.into_iter().map(|pos| PathPoint { pos, in_tangent: [0.0; 2], out_tangent: [0.0; 2] }).collect();
    ShapeGeom::Path { points, closed: false }
}

impl DrawingStage {
    pub fn paint(&mut self, gpu: &Gpu, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView, format: wgpu::TextureFormat, area: [u32; 4], drawing: &DrawingScene) {
        if drawing.is_empty() || area[2] == 0 || area[3] == 0 {
            return;
        }
        if self.shapes.as_ref().is_none_or(|(have, _)| *have != format) {
            self.shapes = Some((format, ShapeRenderer::new(&gpu.device, &gpu.queue, format)));
        }
        let Some((_, shapes)) = self.shapes.as_mut() else { return };
        let (w, h) = (area[2] as f32, area[3] as f32);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Drawing"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });
        pass.set_viewport(area[0] as f32, area[1] as f32, w, h, 0.0, 1.0);
        pass.set_scissor_rect(area[0], area[1], area[2], area[3]);
        shapes.begin_frame();
        let size = (area[2], area[3]);
        if let Some([x, y]) = drawing.spotlight {
            let reach = (w * w + h * h).sqrt();
            let radius = SPOTLIGHT_RADIUS * w;
            let diameter = 2.0 * (radius + reach);
            shapes.draw_stroke(&mut pass, &ShapeGeom::Ellipse { w: diameter, h: diameter }, [1.0, 0.0, 0.0, 1.0, x * w, y * h], 2.0 * reach, [0.0, 0.0, 0.0, DIM], size);
        }
        for stroke in &drawing.strokes {
            let (width, alpha) = if stroke.highlight { (HIGHLIGHT_WIDTH * w, HIGHLIGHT_ALPHA) } else { (PEN_WIDTH * w, 1.0) };
            let [r, g, b] = stroke.color;
            shapes.draw_stroke(&mut pass, &path(&stroke.points, (w, h)), IDENTITY, width, [r, g, b, alpha], size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dot_becomes_a_tiny_segment_and_points_scale_to_pixels() {
        let ShapeGeom::Path { points, closed } = path(&[[0.5, 0.25]], (1000.0, 400.0)) else { panic!("a path") };
        assert!(!closed);
        assert_eq!(points.len(), 2);
        assert_eq!(points[0].pos, [500.0, 100.0]);
    }

    #[test]
    fn only_marks_make_a_scene_non_empty() {
        assert!(DrawingScene::default().is_empty());
        assert!(!DrawingScene { strokes: Vec::new(), spotlight: Some([0.5, 0.5]) }.is_empty());
    }
}
