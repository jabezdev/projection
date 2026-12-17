use std::sync::Arc;

use anyhow::Context;

use crate::*;

pub struct Gpu {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub(super) yuv: std::sync::OnceLock<yuv::YuvPipeline>,
}

impl Gpu {
    pub(super) fn open(instance: wgpu::Instance, adapter: wgpu::Adapter) -> anyhow::Result<Self> {
        let info = adapter.get_info();
        log::info!("Native output adapter: {} ({:?}, {:?})", info.name, info.backend, info.device_type);
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("Native output device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::Performance,
                ..Default::default()
            },
        ))?;
        device.on_uncaptured_error(Arc::new(|error| log::error!("GPU error: {error}")));
        Ok(Self { instance, adapter, device, queue, yuv: std::sync::OnceLock::new() })
    }

    pub fn label(&self) -> String {
        let info = self.adapter.get_info();
        format!("{} ({:?})", info.name, info.backend)
    }

    pub fn headless() -> anyhow::Result<Self> {
        let instance = new_instance(GpuMode::Automatic);
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .context("No GPU adapter available")?;
        Self::open(instance, adapter)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GpuMode {
    #[default]
    Automatic,
    Compatible,
    Software,
}

impl GpuMode {
    pub const LADDER: [GpuMode; 3] = [GpuMode::Automatic, GpuMode::Compatible, GpuMode::Software];

    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "automatic" => Some(Self::Automatic),
            "compatible" => Some(Self::Compatible),
            "software" => Some(Self::Software),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Automatic => "automatic",
            Self::Compatible => "compatible",
            Self::Software => "software",
        }
    }

    pub fn backends(self) -> wgpu::Backends {
        match self {
            Self::Automatic | Self::Software => wgpu::Backends::PRIMARY,
            Self::Compatible => wgpu::Backends::GL,
        }
    }

    pub fn forces_software(self) -> bool {
        self == Self::Software
    }

    pub fn next(self) -> Option<Self> {
        let at = Self::LADDER.iter().position(|mode| *mode == self)?;
        Self::LADDER.get(at + 1).copied()
    }
}

pub(super) fn new_instance(mode: GpuMode) -> wgpu::Instance {
    let backends = match wgpu::Backends::from_env().filter(|_| mode == GpuMode::Automatic) {
        Some(chosen) => {
            log::info!("GPU backends limited by WGPU_BACKEND to {chosen:?}");
            chosen
        }
        None => mode.backends(),
    };
    wgpu::Instance::new(wgpu::InstanceDescriptor { backends, ..wgpu::InstanceDescriptor::new_without_display_handle() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ladder_steps_down_from_automatic_to_software_and_stops() {
        assert_eq!(GpuMode::Automatic.next(), Some(GpuMode::Compatible));
        assert_eq!(GpuMode::Compatible.next(), Some(GpuMode::Software));
        assert_eq!(GpuMode::Software.next(), None);
    }

    #[test]
    fn modes_round_trip_through_their_names() {
        for mode in GpuMode::LADDER {
            assert_eq!(GpuMode::parse(mode.name()), Some(mode));
        }
        assert_eq!(GpuMode::parse("fast"), None);
    }

    #[test]
    fn only_the_last_step_asks_for_the_software_adapter() {
        assert!(GpuMode::Software.forces_software());
        assert!(!GpuMode::Compatible.forces_software());
        assert_eq!(GpuMode::Compatible.backends(), wgpu::Backends::GL);
    }
}
