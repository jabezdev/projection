use crate::Gpu;

use super::*;

#[test]
fn lays_out_at_output_size_up_to_1080p_width() {
    assert_eq!(layout_size((1280, 720)), (1280, 720));
    assert_eq!(layout_size((3840, 2160)), (1920, 1080));
    assert_eq!(layout_size((0, 0)), (1, 1));
}

#[test]
fn scales_a_full_size_frame_into_a_small_surface() {
    let gpu = Gpu::headless().expect("headless GPU");
    let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
    let mut scaler = Scaler::new(&gpu.device, FORMAT, FORMAT);
    let source = scaler.source(&gpu.device, (1920, 1080));
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: 480, height: 300, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let _ = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &source,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::WHITE), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });
    }
    scaler.draw(&gpu, &mut encoder, &view, crate::fit_aspect((480, 300), Some((1920, 1080))));
    gpu.queue.submit(Some(encoder.finish()));
    let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
    assert!(pollster::block_on(scope.pop()).is_none(), "the scale pass is valid");
    let _ = scaler.source(&gpu.device, (1280, 720));
    assert_eq!(scaler.source.as_ref().map(|(t, ..)| (t.width(), t.height())), Some((1280, 720)));
}

#[test]
fn uses_more_taps_for_larger_reductions() {
    assert_eq!(taps(1.0), 1);
    assert_eq!(taps(2.0), 1);
    assert_eq!(taps(4.0), 2);
    assert_eq!(taps(6.0), 3);
    assert_eq!(taps(20.0), 4);
}

#[test]
fn paints_the_live_motion_theme_into_the_monitor_frame() {
    use std::sync::Arc;
    use std::time::{Instant, SystemTime, UNIX_EPOCH};

    use crate::media::MediaTextures;
    use crate::output::Renderer;
    use crate::paint::Painter;
    use crate::scene::{MainScene, MotionSceneInput};
    use crate::text::Fonts;

    let gpu = Arc::new(Gpu::headless().expect("headless GPU"));
    let fonts = Fonts::load();
    let media = MediaTextures::new(gpu.clone());
    let template = motion::presets::all().into_iter().next().expect("a preset");
    let fields = [("line".to_string(), "Amazing grace how sweet".to_string())].into_iter().collect();
    let started = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_millis() as i64 - 10_000;
    let input = MotionSceneInput { template, region: motion::Region::In, region_started_ms: started, preview_time: None, fields, out_at_ms: None, effects: Default::default() };
    let mut renderer = Renderer::for_role(OutputRole::Projection);
    let now = Instant::now();
    renderer.set_scene(Scene::Main(MainScene { motion: Some(input), ..Default::default() }), &media, now);
    let layout = (640, 360);
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: layout.0, height: layout.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut painter = Painter::new(&gpu.device, FORMAT);
    let list = renderer.frame(&fonts, layout, now);
    let mut encoder = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    paint_content(&gpu, &fonts, &mut renderer, &mut painter, &list, &view, layout, &mut encoder);
    gpu.queue.submit(Some(encoder.finish()));
    let pixels = crate::capture::read_texture(&gpu, &texture, layout);
    assert!(pixels.as_chunks::<4>().0.iter().filter(|p| p[..3].iter().any(|c| *c > 80)).count() > 100, "motion text in the monitor frame");
}
