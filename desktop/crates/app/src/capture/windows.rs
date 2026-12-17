use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use protocol::{CaptureKind, CaptureSource};
use windows_capture::capture::{CaptureControl, Context, GraphicsCaptureApiHandler};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::{GraphicsCaptureApi, InternalCaptureControl};
use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings, MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};
use windows_capture::window::Window;

use super::{Backend, CaptureStream, FrameSlot};

const INTERVAL: Duration = Duration::from_millis(33);

pub fn wgc_supported() -> bool {
    GraphicsCaptureApi::is_supported().unwrap_or(false)
}

fn monitors() -> anyhow::Result<Vec<CaptureSource>> {
    use crate::output::display_names::{display_names, readable_name, system_number};
    let names = display_names();
    let mut found = Vec::new();
    for (index, monitor) in Monitor::enumerate().map_err(|e| anyhow::anyhow!("{e}"))?.into_iter().enumerate() {
        let device = monitor.device_name().map_err(|e| anyhow::anyhow!("{e}"))?;
        let size = match (monitor.width(), monitor.height()) {
            (Ok(w), Ok(h)) => Some(format!("{w}×{h}")),
            _ => None,
        };
        let number = system_number(&device).unwrap_or(index as u32 + 1);
        found.push((device.clone(), readable_name(Some(&device), names.get(&device)), number, size));
    }
    let sources = found
        .iter()
        .map(|(device, name, number, size)| {
            let mut details = Vec::new();
            if found.iter().filter(|(_, other, ..)| other == name).count() > 1 {
                details.push(format!("Display {number}"));
            }
            details.extend(size.clone());
            let name = if details.is_empty() { name.clone() } else { format!("{name} ({})", details.join(", ")) };
            CaptureSource { kind: CaptureKind::Screen, id: format!("monitor:{device}"), name, mode: None }
        })
        .collect();
    Ok(sources)
}

fn window_key(window: &Window) -> Option<(String, String)> {
    let title = window.title().ok().filter(|t| !t.trim().is_empty())?;
    Some((window.process_name().unwrap_or_default(), title))
}

fn windows(include_own: bool) -> anyhow::Result<Vec<(Window, String, String)>> {
    let own = std::process::id();
    Ok(Window::enumerate()
        .map_err(|e| anyhow::anyhow!("{e}"))?
        .into_iter()
        .filter(|w| w.is_valid() && (include_own || w.process_id().ok() != Some(own)))
        .filter_map(|w| window_key(&w).map(|(program, title)| (w, program, title)))
        .collect())
}

fn find_monitor(device: &str) -> anyhow::Result<Monitor> {
    Monitor::enumerate()
        .map_err(|e| anyhow::anyhow!("{e}"))?
        .into_iter()
        .find(|m| m.device_name().is_ok_and(|d| d == device))
        .ok_or_else(|| anyhow::anyhow!("The display {device} is not connected"))
}

fn find_window(key: &str, name: &str) -> anyhow::Result<Window> {
    let (program, title) = key.split_once('|').unwrap_or(("", key));
    let candidates = windows(program.is_empty())?;
    if program.is_empty() {
        return candidates.iter().find(|(_, _, t)| t == title).map(|(window, ..)| *window).ok_or_else(|| anyhow::anyhow!("The window \"{name}\" is not open"));
    }
    if let Some((window, ..)) = candidates.iter().find(|(_, p, t)| p == program && t == title) {
        return Ok(*window);
    }
    let same_program: Vec<_> = candidates.iter().filter(|(_, p, _)| p == program).collect();
    match same_program.as_slice() {
        [(window, ..)] => Ok(*window),
        _ => anyhow::bail!("The window \"{name}\" is not open"),
    }
}

pub struct Wgc;

struct Handler {
    slot: FrameSlot,
}

impl GraphicsCaptureApiHandler for Handler {
    type Flags = FrameSlot;
    type Error = Box<dyn std::error::Error + Send + Sync>;

    fn new(context: Context<Self::Flags>) -> Result<Self, Self::Error> {
        Ok(Self { slot: context.flags })
    }

    fn on_frame_arrived(&mut self, frame: &mut Frame, _control: InternalCaptureControl) -> Result<(), Self::Error> {
        let mut buffer = frame.buffer()?;
        let (width, height, pitch) = (buffer.width(), buffer.height(), buffer.row_pitch() as usize);
        let bytes = buffer.as_raw_buffer();
        if let Some(rows) = bytes.get(..pitch * height as usize) {
            self.slot.publish(width, height, pitch, rows.to_vec());
        }
        Ok(())
    }

    fn on_closed(&mut self) -> Result<(), Self::Error> {
        self.slot.lose("The window was closed".into());
        Ok(())
    }
}

type Control = CaptureControl<Handler, Box<dyn std::error::Error + Send + Sync>>;

struct WgcRunning(Option<Control>);

impl CaptureStream for WgcRunning {}

impl Drop for WgcRunning {
    fn drop(&mut self) {
        if let Some(control) = self.0.take() {
            let _ = control.stop();
        }
    }
}

fn settings<T: windows_capture::settings::TryIntoCaptureItemWithType>(item: T, slot: FrameSlot) -> Settings<FrameSlot, T> {
    let supported = |check: Result<bool, windows_capture::graphics_capture_api::Error>| check.unwrap_or(false);
    Settings::new(
        item,
        if supported(GraphicsCaptureApi::is_cursor_settings_supported()) { CursorCaptureSettings::WithCursor } else { CursorCaptureSettings::Default },
        if supported(GraphicsCaptureApi::is_border_settings_supported()) { DrawBorderSettings::WithoutBorder } else { DrawBorderSettings::Default },
        SecondaryWindowSettings::Default,
        if supported(GraphicsCaptureApi::is_minimum_update_interval_supported()) { MinimumUpdateIntervalSettings::Custom(INTERVAL) } else { MinimumUpdateIntervalSettings::Default },
        DirtyRegionSettings::Default,
        ColorFormat::Bgra8,
        slot,
    )
}

impl Backend for Wgc {
    fn name(&self) -> &'static str {
        "wgc"
    }

    fn label(&self) -> &'static str {
        "Windows.Graphics.Capture"
    }

    fn sources(&self) -> anyhow::Result<Vec<CaptureSource>> {
        let mut sources = monitors()?;
        for (_, program, title) in windows(false)? {
            let label = if program.is_empty() { title.clone() } else { format!("{title} ({})", program.trim_end_matches(".exe")) };
            sources.push(CaptureSource { kind: CaptureKind::Window, id: format!("window:{program}|{title}"), name: label, mode: None });
        }
        Ok(sources)
    }

    fn own_window(&self, title: &str) -> Option<CaptureSource> {
        Some(CaptureSource::new(CaptureKind::Window, format!("window:|{title}"), title))
    }

    fn start(&self, source: &CaptureSource, slot: FrameSlot) -> anyhow::Result<Box<dyn CaptureStream>> {
        let control = if let Some(device) = source.id.strip_prefix("monitor:") {
            Handler::start_free_threaded(settings(find_monitor(device)?, slot))
        } else if let Some(key) = source.id.strip_prefix("window:") {
            Handler::start_free_threaded(settings(find_window(key, &source.name)?, slot))
        } else {
            anyhow::bail!("This source belongs to another capture method")
        };
        Ok(Box::new(WgcRunning(Some(control.map_err(|e| anyhow::anyhow!("{e}"))?))))
    }
}

pub struct Dxgi;

struct DxgiRunning(Arc<AtomicBool>);

impl CaptureStream for DxgiRunning {}

impl Drop for DxgiRunning {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Backend for Dxgi {
    fn name(&self) -> &'static str {
        "dxgi"
    }

    fn label(&self) -> &'static str {
        "Desktop Duplication (whole screens)"
    }

    fn sources(&self) -> anyhow::Result<Vec<CaptureSource>> {
        monitors()
    }

    fn start(&self, source: &CaptureSource, slot: FrameSlot) -> anyhow::Result<Box<dyn CaptureStream>> {
        let Some(device) = source.id.strip_prefix("monitor:").map(str::to_string) else {
            anyhow::bail!("Desktop Duplication captures whole screens only; choose Windows.Graphics.Capture for windows");
        };
        let mut duplication = duplication::Duplication::open(&device)?;
        let running = Arc::new(AtomicBool::new(true));
        let keep = running.clone();
        std::thread::Builder::new().name("capture-dxgi".into()).spawn(move || {
            while keep.load(Ordering::Acquire) {
                let started = Instant::now();
                match duplication.next_frame(&slot) {
                    Ok(()) => {}
                    Err(duplication::Problem::AccessLost) => {
                        std::thread::sleep(Duration::from_millis(200));
                        match duplication::Duplication::open(&device) {
                            Ok(reopened) => duplication = reopened,
                            Err(e) if keep.load(Ordering::Acquire) => return slot.lose(format!("{e:#}")),
                            Err(_) => return,
                        }
                    }
                    Err(duplication::Problem::Failed(e)) => return slot.lose(e),
                }
                std::thread::sleep(INTERVAL.saturating_sub(started.elapsed()));
            }
        })?;
        Ok(Box::new(DxgiRunning(running)))
    }
}

mod duplication;
