use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use crate::ring::SampleRing;

use super::route::{route_frame, AudioBusKind, AudioChannelRoute, MixerLevels};
use super::SessionAudio;

const INPUTS: usize = 8;

pub struct Mixer {
    inputs: Mutex<[Option<Arc<SessionAudio>>; INPUTS]>,
    master: AtomicU32,
    video_peak: AtomicU32,
    music_peak: AtomicU32,
    master_peak: AtomicU32,
    tap: Mutex<Option<Arc<SampleRing>>>,
}

impl Default for Mixer {
    fn default() -> Self {
        Self {
            inputs: Mutex::default(),
            master: AtomicU32::new(1f32.to_bits()),
            video_peak: AtomicU32::new(0),
            music_peak: AtomicU32::new(0),
            master_peak: AtomicU32::new(0),
            tap: Mutex::new(None),
        }
    }
}

impl Mixer {
    pub fn attach(&self, audio: Arc<SessionAudio>) {
        audio.rejoin();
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

    pub fn remove_now(&self, audio: &Arc<SessionAudio>) {
        remove(&mut self.inputs.lock().expect("audio inputs poisoned"), audio);
    }

    pub fn detach(&self, audio: &Arc<SessionAudio>) {
        audio.leave();
        if audio.silent() {
            remove(&mut self.inputs.lock().expect("audio inputs poisoned"), audio);
        }
    }

    pub fn detach_with_fade(&self, audio: &Arc<SessionAudio>, fade_ms: u32) {
        audio.leave_with_fade(fade_ms);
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

    pub fn set_tap(&self, tap: Option<Arc<SampleRing>>) {
        *self.tap.lock().expect("audio tap poisoned") = tap;
    }

    pub fn take_levels(&self) -> MixerLevels {
        MixerLevels {
            video: f32::from_bits(self.video_peak.swap(0, Ordering::AcqRel)),
            music: f32::from_bits(self.music_peak.swap(0, Ordering::AcqRel)),
            master: f32::from_bits(self.master_peak.swap(0, Ordering::AcqRel)),
        }
    }

    #[cfg(test)]
    pub(super) fn render(&self, out: &mut [f32], scratch: &mut Vec<f32>, heard_at_us: i64) {
        self.render_routed(out, scratch, heard_at_us, 0);
    }

    pub(super) fn render_routed(&self, out: &mut [f32], scratch: &mut Vec<f32>, heard_at_us: i64, out_channels: u16) {
        out.fill(0.0);
        let Ok(inputs) = self.inputs.try_lock().map(|inputs| inputs.clone()) else { return };
        let mut video_peak = 0f32;
        let mut music_peak = 0f32;
        let out_ch = usize::from(out_channels);
        for audio in inputs.iter().flatten() {
            let in_ch = usize::from(audio.channels.max(1));
            let route = audio.route();
            let direct = out_ch == 0 || (out_ch == in_ch && route == AudioChannelRoute::Stereo { first: 0 });
            if direct {
                if scratch.len() < out.len() {
                    scratch.resize(out.len(), 0.0);
                }
                let buffer = &mut scratch[..out.len()];
                audio.render(buffer, heard_at_us);
                let mut peak = 0f32;
                for (sum, &sample) in out.iter_mut().zip(buffer.iter()) {
                    *sum += sample;
                    peak = peak.max(sample.abs());
                }
                record_bus_peak(audio.bus(), peak, &mut video_peak, &mut music_peak);
            } else {
                let frames = out.len() / out_ch;
                let needed = frames * in_ch;
                if scratch.len() < needed {
                    scratch.resize(needed, 0.0);
                }
                let buffer = &mut scratch[..needed];
                audio.render(buffer, heard_at_us);
                let mut peak = 0f32;
                for frame in 0..frames {
                    let src = &buffer[frame * in_ch..(frame + 1) * in_ch];
                    for &s in src {
                        peak = peak.max(s.abs());
                    }
                    let dst = &mut out[frame * out_ch..(frame + 1) * out_ch];
                    route_frame(src, dst, route);
                }
                record_bus_peak(audio.bus(), peak, &mut video_peak, &mut music_peak);
            }
            if audio.is_leaving() && audio.silent() {
                if let Ok(mut current) = self.inputs.try_lock() {
                    remove(&mut current, audio);
                }
            }
        }
        let master = self.master();
        let mut master_peak = 0f32;
        for sample in out.iter_mut() {
            *sample = (*sample * master).clamp(-1.0, 1.0);
            master_peak = master_peak.max(sample.abs());
        }
        if let Ok(guard) = self.tap.try_lock() {
            if let Some(ring) = guard.as_ref() {
                push_stereo_tap(ring, out, out_ch);
            }
        }
        update_peak(&self.video_peak, video_peak);
        update_peak(&self.music_peak, music_peak);
        update_peak(&self.master_peak, master_peak);
    }
}

fn push_stereo_tap(ring: &SampleRing, out: &[f32], out_ch: usize) {
    if out_ch == 0 || out_ch == 2 {
        let _ = ring.push(out);
        return;
    }
    let frames = out.len() / out_ch;
    let mut stereo = [0f32; 512];
    let mut offset = 0;
    while offset < frames {
        let count = (frames - offset).min(stereo.len() / 2);
        for i in 0..count {
            let base = (offset + i) * out_ch;
            let l = out[base];
            let r = if out_ch > 1 { out[base + 1] } else { l };
            stereo[i * 2] = l;
            stereo[i * 2 + 1] = r;
        }
        let _ = ring.push(&stereo[..count * 2]);
        offset += count;
    }
}

fn record_bus_peak(bus: AudioBusKind, peak: f32, video: &mut f32, music: &mut f32) {
    match bus {
        AudioBusKind::Video => *video = video.max(peak),
        AudioBusKind::Music => *music = music.max(peak),
        AudioBusKind::Aux => {}
    }
}

fn update_peak(cell: &AtomicU32, value: f32) {
    let mut current = cell.load(Ordering::Relaxed);
    while value > f32::from_bits(current) {
        match cell.compare_exchange_weak(current, value.to_bits(), Ordering::AcqRel, Ordering::Relaxed) {
            Ok(_) => break,
            Err(next) => current = next,
        }
    }
}

fn remove(inputs: &mut [Option<Arc<SessionAudio>>; INPUTS], audio: &Arc<SessionAudio>) {
    for slot in inputs.iter_mut().filter(|slot| slot.as_ref().is_some_and(|current| Arc::ptr_eq(current, audio))) {
        *slot = None;
    }
}
