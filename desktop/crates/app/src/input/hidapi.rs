use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use elgato_streamdeck::new_hidapi;
use hidapi::HidApi;

#[derive(Default)]
pub struct SharedApi {
    api: Mutex<Option<HidApi>>,
    warned: AtomicBool,
}

impl SharedApi {
    pub fn with<T>(&self, work: impl FnOnce(&mut HidApi) -> T) -> Option<T> {
        let mut api = self.api.lock().ok()?;
        if api.is_none() {
            match new_hidapi() {
                Ok(new) => *api = Some(new),
                Err(e) => {
                    if !self.warned.swap(true, Ordering::Relaxed) {
                        log::warn!("USB device support is unavailable: {e}");
                    }
                    return None;
                }
            }
        }
        api.as_mut().map(work)
    }
}
