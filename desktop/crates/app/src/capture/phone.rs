use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use network_server::live::{Hub, Sink};
use protocol::{CaptureKind, CaptureSource};

use super::{CaptureStream, Env, FrameSlot, Input};

const GONE_AFTER: Duration = Duration::from_secs(2);

pub struct Phones {
    hub: Arc<Hub>,
}

impl Phones {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self { hub }
    }
}

#[derive(Default)]
struct Latest {
    jpeg: Mutex<Option<Vec<u8>>>,
    wake: Condvar,
}

struct Running {
    hub: Arc<Hub>,
    slot: usize,
    keep: Arc<AtomicBool>,
    latest: Arc<Latest>,
}

impl CaptureStream for Running {}

impl Drop for Running {
    fn drop(&mut self) {
        self.keep.store(false, Ordering::Release);
        self.hub.detach(self.slot);
        self.latest.wake.notify_all();
    }
}

pub fn slot_of(id: &str) -> Option<usize> {
    id.strip_prefix("phone:")?.parse().ok().filter(|slot| (1..=network_server::live::SLOTS).contains(slot))
}

pub fn decode(jpeg: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let image = image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg).ok()?;
    let (width, height) = (image.width(), image.height());
    let mut pixels = image.into_rgba8().into_raw();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Some((width, height, pixels))
}

impl Input for Phones {
    fn kind(&self) -> CaptureKind {
        CaptureKind::Phone
    }

    fn label(&self) -> &'static str {
        "Phones, tablets and laptops sending video"
    }

    fn sources(&self) -> anyhow::Result<Vec<CaptureSource>> {
        Ok(self
            .hub
            .senders()
            .into_iter()
            .map(|sender| {
                let state = match &sender.name {
                    Some(name) if sender.screen => format!("{name}, screen"),
                    Some(name) => name.clone(),
                    None => "waiting for a phone".into(),
                };
                CaptureSource::new(CaptureKind::Phone, format!("phone:{}", sender.slot), format!("Sender {} ({state})", sender.slot))
            })
            .collect())
    }

    fn start(&self, source: &CaptureSource, slot: FrameSlot, _env: &Env) -> anyhow::Result<Box<dyn CaptureStream>> {
        anyhow::ensure!(self.hub.enabled(), "Sending video from phones is turned off. Turn it on in this item's settings.");
        let number = slot_of(&source.id).ok_or_else(|| anyhow::anyhow!("Unknown sender {}", source.id))?;
        let latest = Arc::new(Latest::default());
        let keep = Arc::new(AtomicBool::new(true));
        let sink: Sink = {
            let latest = latest.clone();
            Arc::new(move |bytes: &[u8]| {
                *latest.jpeg.lock().expect("sender frame poisoned") = Some(bytes.to_vec());
                latest.wake.notify_one();
            })
        };
        let hub = self.hub.clone();
        let (thread_latest, thread_keep, thread_hub) = (latest.clone(), keep.clone(), hub.clone());
        std::thread::Builder::new().name("capture-phone".into()).spawn(move || {
            let mut absent_since = Some(Instant::now());
            let mut told = false;
            while thread_keep.load(Ordering::Acquire) {
                let jpeg = {
                    let guard = thread_latest.jpeg.lock().expect("sender frame poisoned");
                    let (mut guard, _) = thread_latest.wake.wait_timeout_while(guard, Duration::from_millis(250), |j| j.is_none() && thread_keep.load(Ordering::Acquire)).expect("sender frame poisoned");
                    guard.take()
                };
                let connected = thread_hub.senders().get(number - 1).is_some_and(|s| s.name.is_some());
                if connected {
                    absent_since = None;
                    told = false;
                } else if absent_since.get_or_insert_with(Instant::now).elapsed() > GONE_AFTER && !told {
                    slot.lose(format!("Sender {number} is not connected. Open the link or scan the code on the phone."));
                    told = true;
                }
                if let Some((width, height, pixels)) = jpeg.as_deref().and_then(decode) {
                    slot.publish(width, height, width as usize * 4, pixels);
                }
            }
        })?;
        hub.attach(number, sink);
        Ok(Box::new(Running { hub, slot: number, keep, latest }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpeg(width: u32, height: u32, color: [u8; 3]) -> Vec<u8> {
        let image = image::RgbImage::from_pixel(width, height, image::Rgb(color));
        let mut bytes = std::io::Cursor::new(Vec::new());
        image.write_to(&mut bytes, image::ImageFormat::Jpeg).unwrap();
        bytes.into_inner()
    }

    #[test]
    fn slots_come_from_the_source_id() {
        assert_eq!(slot_of("phone:3"), Some(3));
        assert_eq!(slot_of("phone:0"), None);
        assert_eq!(slot_of("phone:9"), None);
        assert_eq!(slot_of("camera:1"), None);
    }

    #[test]
    fn decoding_gives_bgra_pixels() {
        let (width, height, pixels) = decode(&jpeg(16, 8, [250, 10, 10])).unwrap();
        assert_eq!((width, height, pixels.len()), (16, 8, 16 * 8 * 4));
        assert!(pixels[0] < 60 && pixels[2] > 190, "red ends up in the third byte: {:?}", &pixels[..4]);
        assert!(decode(b"not a jpeg").is_none());
    }

    #[test]
    fn a_connected_sender_reaches_the_slot_and_the_cue_explains_a_missing_one() {
        let hub = Hub::new();
        let phones = Phones::new(hub.clone());
        let slot = FrameSlot::default();
        assert!(phones.start(&CaptureSource::new(CaptureKind::Phone, "phone:1", "Sender 1"), slot.clone(), &Env { screens: None }).is_err(), "off by default");
        hub.set_enabled(true);
        let slot = FrameSlot::default();
        let stream = phones.start(&CaptureSource::new(CaptureKind::Phone, "phone:1", "Sender 1"), slot.clone(), &Env { screens: None }).unwrap();
        let (wanted, _) = hub.watch(1).unwrap();
        assert!(*wanted.borrow(), "the phone is told to start sending");
        let id = hub.join(1, "Pastor".into(), false).unwrap();
        hub.deliver(1, &jpeg(32, 18, [10, 200, 10]));
        let mut size = None;
        for _ in 0..100 {
            size = slot.frame(Instant::now()).map(|f| render_engine::PixelFrame::size(&*f));
            if size == Some((32, 18)) {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(size, Some((32, 18)));
        hub.leave(1, id);
        for _ in 0..200 {
            if slot.lost().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(slot.lost().unwrap().contains("not connected"));
        drop(stream);
        assert!(!*wanted.borrow(), "the phone is told to stop when the source leaves the air");
    }
}
