use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use super::SessionAudio;

const INPUTS: usize = 4;

pub struct Mixer {
    inputs: Mutex<[Option<Arc<SessionAudio>>; INPUTS]>,
    master: AtomicU32,
}

impl Default for Mixer {
    fn default() -> Self {
        Self { inputs: Mutex::default(), master: AtomicU32::new(1f32.to_bits()) }
    }
}

impl Mixer {
    pub fn attach(&self, audio: Arc<SessionAudio>) {
        *audio.attached.lock().expect("audio attached poisoned") = true;
        let mut inputs = self.inputs.lock().expect("audio inputs poisoned");
        if inputs.iter().flatten().any(|current| Arc::ptr_eq(current, &audio)) {
            return;
        }
        match inputs.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => *slot = Some(audio),
            None => {
                log::warn!("Audio mixer is full; replacing the oldest input");
                inputs[0] = Some(audio);
            }
        }
    }

    pub fn detach(&self, audio: &Arc<SessionAudio>) {
        audio.leave();
        if audio.silent() {
            remove(&mut self.inputs.lock().expect("audio inputs poisoned"), audio);
        }
    }

    pub fn set_master(&self, gain: f32) {
        self.master.store(gain.clamp(0.0, 1.0).to_bits(), Ordering::Release);
    }

    pub fn master(&self) -> f32 {
        f32::from_bits(self.master.load(Ordering::Acquire))
    }

    pub(super) fn render(&self, out: &mut [f32], scratch: &mut Vec<f32>, heard_at_us: i64) {
        out.fill(0.0);
        let Ok(inputs) = self.inputs.try_lock().map(|inputs| inputs.clone()) else { return };
        if scratch.len() < out.len() {
            scratch.resize(out.len(), 0.0);
        }
        let buffer = &mut scratch[..out.len()];
        for audio in inputs.iter().flatten() {
            audio.render(buffer, heard_at_us);
            for (sum, sample) in out.iter_mut().zip(buffer.iter()) {
                *sum += sample;
            }
            if audio.is_leaving() && audio.silent() {
                if let Ok(mut current) = self.inputs.try_lock() {
                    remove(&mut current, audio);
                }
            }
        }
        let master = self.master();
        for sample in out.iter_mut() {
            *sample = (*sample * master).clamp(-1.0, 1.0);
        }
    }
}

fn remove(inputs: &mut [Option<Arc<SessionAudio>>; INPUTS], audio: &Arc<SessionAudio>) {
    for slot in inputs.iter_mut().filter(|slot| slot.as_ref().is_some_and(|current| Arc::ptr_eq(current, audio))) {
        *slot = None;
    }
}
