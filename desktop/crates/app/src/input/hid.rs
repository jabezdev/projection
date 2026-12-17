use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use protocol::InputTrigger;
use tauri::Manager;

use super::hidapi::SharedApi;
use crate::input::{self, InputState};
use crate::settings::ConfigStore;

const RESCAN: Duration = Duration::from_secs(3);
const READ_TIMEOUT_MS: i32 = 500;
const STREAM_DECK_VENDOR: u16 = 0x0fd9;
const GENERIC_DESKTOP: u16 = 0x01;
const CONSUMER: u16 = 0x0c;
const VENDOR_PAGE: u16 = 0xff00;
const MAX_REPORT: usize = 64;

pub fn wanted(vendor: u16, usage_page: u16, usage: u16) -> bool {
    if vendor == STREAM_DECK_VENDOR {
        return false;
    }
    match usage_page {
        GENERIC_DESKTOP => matches!(usage, 4 | 5 | 8),
        CONSUMER => true,
        page => page >= VENDOR_PAGE,
    }
}

pub fn pressed(previous: &[u8], report: &[u8]) -> Option<String> {
    let idle = |bytes: &[u8]| bytes.iter().all(|&b| b == 0);
    if report == previous || idle(report) {
        return None;
    }
    Some(report.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" "))
}

pub fn start(app: tauri::AppHandle, api: Arc<SharedApi>) -> anyhow::Result<()> {
    std::thread::Builder::new().name("hid".into()).spawn(move || run(app, api))?;
    Ok(())
}

fn enabled(app: &tauri::AppHandle) -> bool {
    app.try_state::<ConfigStore>().is_some_and(|config| config.get().hid_enabled)
}

fn run(app: tauri::AppHandle, api: Arc<SharedApi>) {
    let open: Arc<Mutex<HashSet<String>>> = Arc::default();
    loop {
        if enabled(&app) {
            let found = api.with(|api| {
                let _ = api.refresh_devices();
                let mut devices = Vec::new();
                for info in api.device_list().filter(|d| wanted(d.vendor_id(), d.usage_page(), d.usage())) {
                    let path = info.path().to_owned();
                    let key = path.to_string_lossy().into_owned();
                    if open.lock().map(|o| o.contains(&key)).unwrap_or(true) {
                        continue;
                    }
                    let name = format!("{:04x}:{:04x}", info.vendor_id(), info.product_id());
                    let label = info.product_string().filter(|p| !p.is_empty()).map_or_else(|| name.clone(), |p| format!("{p} ({name})"));
                    match api.open_path(&path) {
                        Ok(device) => devices.push((key, name, label, device)),
                        Err(e) => log::debug!("Cannot open HID device {label}: {e}"),
                    }
                }
                devices
            });
            for (key, name, label, device) in found.unwrap_or_default() {
                log::info!("HID device connected: {label}");
                if let Ok(mut o) = open.lock() {
                    o.insert(key.clone());
                }
                let (app, open) = (app.clone(), open.clone());
                let spawned = std::thread::Builder::new().name("hid-read".into()).spawn(move || {
                    read(&app, &device, &name);
                    if let Ok(mut o) = open.lock() {
                        o.remove(&key);
                    }
                    log::info!("HID device disconnected: {label}");
                });
                if let Err(e) = spawned {
                    log::error!("Starting a HID reader: {e}");
                }
            }
        }
        let count = open.lock().map(|o| o.len()).unwrap_or(0);
        app.state::<InputState>().set_devices(|devices| devices.hid = count);
        std::thread::sleep(RESCAN);
    }
}

fn read(app: &tauri::AppHandle, device: &hidapi::HidDevice, name: &str) {
    let mut previous: Vec<u8> = Vec::new();
    let mut buffer = [0u8; MAX_REPORT];
    loop {
        if !enabled(app) {
            return;
        }
        match device.read_timeout(&mut buffer, READ_TIMEOUT_MS) {
            Ok(0) => {}
            Ok(length) => {
                let report = &buffer[..length];
                if let Some(text) = pressed(&previous, report) {
                    input::triggered(app, InputTrigger::Hid { name: name.into(), report: text });
                }
                previous = report.to_vec();
            }
            Err(e) => {
                log::debug!("HID read: {e}");
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_pedals_and_button_boxes_are_read() {
        assert!(wanted(0x1234, CONSUMER, 1), "media keys and page turners");
        assert!(wanted(0x1234, GENERIC_DESKTOP, 5), "game pads and button boxes");
        assert!(wanted(0x1234, 0xff00, 1), "vendor defined");
        assert!(!wanted(0x1234, GENERIC_DESKTOP, 6), "keyboards stay with the keyboard path");
        assert!(!wanted(0x1234, GENERIC_DESKTOP, 2), "mice");
        assert!(!wanted(STREAM_DECK_VENDOR, 0xffa0, 1), "Stream Decks have their own reader");
    }

    #[test]
    fn a_press_is_a_report_that_changes_to_something_not_idle() {
        assert_eq!(pressed(&[0, 0], &[0, 4]).as_deref(), Some("00 04"));
        assert_eq!(pressed(&[0, 4], &[0, 4]), None, "held");
        assert_eq!(pressed(&[0, 4], &[0, 0]), None, "released");
        assert_eq!(pressed(&[0, 4], &[0, 8]).as_deref(), Some("00 08"), "another button");
    }
}
