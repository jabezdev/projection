use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use render_engine::FeedFrame;
use tokio::sync::watch;

use crate::encode;

#[derive(Default)]
struct Encoded {
    png: Option<(u64, Arc<Vec<u8>>)>,
    jpeg: Option<(u64, Arc<Vec<u8>>)>,
}

struct Slot {
    latest: Mutex<Option<FeedFrame>>,
    still: Mutex<Option<Arc<Vec<u8>>>>,
    version: watch::Sender<u64>,
    encoded: Mutex<Encoded>,
}

impl Slot {
    fn new() -> Arc<Self> {
        Arc::new(Self { latest: Mutex::default(), still: Mutex::default(), version: watch::channel(0).0, encoded: Mutex::default() })
    }
}

#[derive(Default)]
pub struct FrameStore {
    slots: Mutex<HashMap<String, Arc<Slot>>>,
}

pub struct Picture {
    pub content_type: &'static str,
    pub bytes: Arc<Vec<u8>>,
}

impl FrameStore {
    fn slot(&self, id: &str) -> Arc<Slot> {
        self.slots.lock().expect("slots poisoned").entry(id.to_string()).or_insert_with(Slot::new).clone()
    }

    fn existing(&self, id: &str) -> Option<Arc<Slot>> {
        self.slots.lock().expect("slots poisoned").get(id).cloned()
    }

    pub fn publish(&self, frame: &FeedFrame) {
        if frame.repeat {
            return;
        }
        let slot = self.slot(&frame.id);
        *slot.latest.lock().expect("frame poisoned") = Some(frame.clone());
        slot.version.send_replace(frame.seq);
    }

    pub fn publish_still(&self, id: &str, jpeg: Vec<u8>) {
        let slot = self.slot(id);
        *slot.still.lock().expect("still poisoned") = Some(Arc::new(jpeg));
        slot.version.send_modify(|version| *version += 1);
    }

    pub fn subscribe(&self, id: &str) -> watch::Receiver<u64> {
        self.slot(id).version.subscribe()
    }

    pub fn viewers(&self, id: &str) -> usize {
        self.existing(id).map_or(0, |slot| slot.version.receiver_count())
    }

    pub fn remove(&self, id: &str) {
        self.slots.lock().expect("slots poisoned").remove(id);
    }

    pub fn latest(&self, id: &str) -> Option<FeedFrame> {
        self.existing(id)?.latest.lock().expect("frame poisoned").clone()
    }

    pub fn picture(&self, id: &str, want_png: bool) -> Option<Picture> {
        let slot = self.existing(id)?;
        let frame = slot.latest.lock().expect("frame poisoned").clone();
        let Some(frame) = frame else {
            let still = slot.still.lock().expect("still poisoned").clone()?;
            return Some(Picture { content_type: "image/jpeg", bytes: still });
        };
        let mut encoded = slot.encoded.lock().expect("encoded poisoned");
        if want_png {
            if let Some((seq, bytes)) = &encoded.png {
                if *seq == frame.seq {
                    return Some(Picture { content_type: "image/png", bytes: bytes.clone() });
                }
            }
            let bytes = Arc::new(encode::png(&frame).ok()?);
            encoded.png = Some((frame.seq, bytes.clone()));
            Some(Picture { content_type: "image/png", bytes })
        } else {
            if let Some((seq, bytes)) = &encoded.jpeg {
                if *seq == frame.seq {
                    return Some(Picture { content_type: "image/jpeg", bytes: bytes.clone() });
                }
            }
            let bytes = Arc::new(encode::jpeg(&frame).ok()?);
            encoded.jpeg = Some((frame.seq, bytes.clone()));
            Some(Picture { content_type: "image/jpeg", bytes })
        }
    }
}

#[cfg(test)]
pub(crate) fn test_frame(id: &str, seq: u64, repeat: bool) -> FeedFrame {
    let pixels: Vec<u8> = (0..16 * 8).flat_map(|i| [(i % 255) as u8, 20, 40, if i % 2 == 0 { 255 } else { 0 }]).collect();
    FeedFrame { id: Arc::from(id), width: 16, height: 8, pixels: Arc::new(pixels), transparent: true, straight: true, repeat, seq }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_picture_bumps_the_version_but_a_repeat_does_not() {
        let store = FrameStore::default();
        let versions = store.subscribe("a");
        store.publish(&test_frame("a", 3, false));
        assert_eq!(*versions.borrow(), 3);
        store.publish(&test_frame("a", 4, true));
        assert_eq!(*versions.borrow(), 3);
        assert_eq!(store.viewers("a"), 1);
        assert_eq!(store.viewers("b"), 0);
    }

    #[test]
    fn pictures_are_encoded_once_per_version_and_png_keeps_alpha() {
        let store = FrameStore::default();
        store.publish(&test_frame("a", 1, false));
        let first = store.picture("a", true).unwrap();
        let again = store.picture("a", true).unwrap();
        assert!(Arc::ptr_eq(&first.bytes, &again.bytes));
        assert_eq!(first.content_type, "image/png");
        let decoded = image::load_from_memory(&first.bytes).unwrap().to_rgba8();
        assert_eq!(decoded.dimensions(), (16, 8));
        assert_eq!(decoded.get_pixel(1, 0).0[3], 0);
        assert_eq!(decoded.get_pixel(0, 0).0[3], 255);
        let jpeg = store.picture("a", false).unwrap();
        assert_eq!(jpeg.content_type, "image/jpeg");
        assert_eq!(&jpeg.bytes[..2], &[0xFF, 0xD8]);
    }

    #[test]
    fn outputs_with_a_window_share_their_preview_stills() {
        let store = FrameStore::default();
        assert!(store.picture("window", true).is_none());
        let versions = store.subscribe("window");
        store.publish_still("window", vec![0xFF, 0xD8, 1]);
        store.publish_still("window", vec![0xFF, 0xD8, 2]);
        assert_eq!(*versions.borrow(), 2);
        let picture = store.picture("window", true).unwrap();
        assert_eq!((picture.content_type, picture.bytes.as_slice()), ("image/jpeg", &[0xFF, 0xD8, 2][..]));
    }
}
