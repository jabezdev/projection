use std::time::Duration;

use crate::Gpu;

pub(crate) fn surface_config(
    gpu: &Gpu,
    surface: &wgpu::Surface<'_>,
    label: &str,
    width: u32,
    height: u32,
) -> anyhow::Result<(wgpu::SurfaceConfiguration, wgpu::TextureFormat)> {
    let caps = surface.get_capabilities(&gpu.adapter);
    anyhow::ensure!(!caps.formats.is_empty(), "{label} surface has no supported formats");
    let format = caps.formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(caps.formats[0]);
    let view_format = format.remove_srgb_suffix();
    let alpha_mode = if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::Opaque) {
        wgpu::CompositeAlphaMode::Opaque
    } else {
        caps.alpha_modes[0]
    };
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: width.max(1),
        height: height.max(1),
        present_mode: wgpu::PresentMode::Fifo,
        alpha_mode,
        view_formats: if view_format != format { vec![view_format] } else { vec![] },
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    };
    log::info!("{label} surface: {format:?} {width}x{height}");
    Ok((config, view_format))
}

pub(crate) fn configure_surface(gpu: &Gpu, surface: &wgpu::Surface<'_>, config: &wgpu::SurfaceConfiguration, label: &str) -> bool {
    const ATTEMPTS: u32 = 5;
    for attempt in 1..=ATTEMPTS {
        let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
        surface.configure(&gpu.device, config);
        match pollster::block_on(scope.pop()) {
            None => return true,
            Some(error) if attempt == ATTEMPTS => {
                log::warn!("{label} surface configure failed; retrying next frame: {error}");
            }
            Some(_) => std::thread::sleep(Duration::from_millis(2)),
        }
    }
    false
}

pub(super) const REFRESH_MS: f64 = 1000.0 / 60.0;

pub(super) fn stretched(area: [u32; 4], canvas: Option<(u32, u32)>, aspect: Option<(u32, u32)>) -> Option<(u32, u32)> {
    let [_, _, width, height] = crate::fit_aspect(canvas?, aspect);
    let drawn = u64::from(area[2]) * u64::from(height);
    let wanted = u64::from(area[3]) * u64::from(width);
    (drawn.abs_diff(wanted) * 100 > wanted).then_some((width, height))
}

pub(super) fn dropped_refreshes(interval_ms: f64) -> u64 {
    if interval_ms <= REFRESH_MS * 1.5 {
        return 0;
    }
    ((interval_ms / REFRESH_MS).round() as u64).saturating_sub(1).max(1)
}

#[cfg(test)]
mod dropped_tests {
    use super::{dropped_refreshes, stretched};

    #[test]
    fn stretches_only_when_the_window_shape_leaves_the_canvas() {
        assert_eq!(stretched([0, 0, 1280, 720], None, None), None);
        assert_eq!(stretched([0, 0, 1280, 720], Some((1920, 1080)), None), None);
        assert_eq!(stretched([0, 0, 900, 1000], Some((1280, 720)), None), Some((1280, 720)));
        assert_eq!(stretched([0, 0, 900, 675], Some((1920, 1080)), Some((4, 3))), None);
    }

    #[test]
    fn counts_whole_refreshes_missed_and_ignores_jitter() {
        assert_eq!(dropped_refreshes(0.0), 0);
        assert_eq!(dropped_refreshes(16.7), 0);
        assert_eq!(dropped_refreshes(22.0), 0);
        assert_eq!(dropped_refreshes(33.3), 1);
        assert_eq!(dropped_refreshes(50.0), 2);
        assert_eq!(dropped_refreshes(26.7), 1);
    }
}
