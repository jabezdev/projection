use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::Mutex;

use crate::clock::{audio_position, Anchor, AudioTiming, AudioTimingCell};
use crate::ring::SampleRing;

use super::route::{AudioBusKind, AudioChannelRoute};

pub(super) const RING_SECONDS: f64 = 1.0;
const REFILL_SECONDS: f64 = 0.05;
const RAMP_SECONDS: f64 = 0.012;

pub struct SessionAudio {
    pub ring: SampleRing,
    pub channels: u16,
    pub device_rate: u32,
    bus: AtomicU8,
    route: AtomicU32,
    auto_leave: AtomicBool,
    running: AtomicBool,
    leaving: AtomicBool,
    gain: AtomicU32,
    level: AtomicU32,
    ramp_step: AtomicU32,
    default_ramp_step: f32,
    pub drained: AtomicBool,
    anchor: Mutex<Anchor>,
    timing: AudioTimingCell,
    frames_since_flush: AtomicU64,
    epoch_seen: AtomicU64,
    refilling: AtomicBool,
    refill_samples: usize,
    pub underruns: AtomicU64,
    pub(super) attached: Mutex<bool>,
}

impl SessionAudio {
    pub fn new(device_rate: u32, channels: u16) -> Self {
        let capacity = (device_rate as f64 * channels as f64 * RING_SECONDS) as usize;
        let ring = SampleRing::new(capacity);
        let refill_samples = ((device_rate as f64 * channels as f64 * REFILL_SECONDS) as usize).min(ring.capacity() / 2);
        let default_ramp_step = 1.0 / (device_rate as f64 * RAMP_SECONDS).max(1.0) as f32;
        Self {
            ring,
            channels,
            device_rate,
            bus: AtomicU8::new(AudioBusKind::Video.as_u8()),
            route: AtomicU32::new(AudioChannelRoute::default().pack()),
            auto_leave: AtomicBool::new(false),
            running: AtomicBool::new(false),
            leaving: AtomicBool::new(false),
            gain: AtomicU32::new(1f32.to_bits()),
            level: AtomicU32::new(0f32.to_bits()),
            ramp_step: AtomicU32::new(default_ramp_step.to_bits()),
            default_ramp_step,
            drained: AtomicBool::new(false),
            anchor: Mutex::new(Anchor { epoch: 0, position_us: 0, rate: 1.0 }),
            timing: AudioTimingCell::default(),
            frames_since_flush: AtomicU64::new(0),
            epoch_seen: AtomicU64::new(0),
            refilling: AtomicBool::new(false),
            refill_samples,
            underruns: AtomicU64::new(0),
            attached: Mutex::new(false),
        }
    }

    pub fn set_bus(&self, bus: AudioBusKind) {
        self.bus.store(bus.as_u8(), Ordering::Release);
    }

    pub fn bus(&self) -> AudioBusKind {
        AudioBusKind::from_u8(self.bus.load(Ordering::Acquire))
    }

    pub fn set_route(&self, route: AudioChannelRoute) {
        self.route.store(route.pack(), Ordering::Release);
    }

    pub fn route(&self) -> AudioChannelRoute {
        AudioChannelRoute::unpack(self.route.load(Ordering::Acquire))
    }

    pub fn set_auto_leave(&self, auto_leave: bool) {
        self.auto_leave.store(auto_leave, Ordering::Release);
    }

    pub fn set_running(&self, running: bool) {
        self.running.store(running, Ordering::Release);
    }

    pub fn leave(&self) {
        self.ramp_step.store(self.default_ramp_step.to_bits(), Ordering::Release);
        self.leaving.store(true, Ordering::Release);
    }

    pub fn rejoin(&self) {
        self.leaving.store(false, Ordering::Release);
    }

    pub fn leave_with_fade(&self, fade_ms: u32) {
        if fade_ms == 0 {
            self.leave();
            return;
        }
        let current = f32::from_bits(self.level.load(Ordering::Acquire)).max(0.01);
        let frames = (f64::from(self.device_rate) * f64::from(fade_ms) / 1000.0).max(1.0);
        let step = (current / frames as f32).max(1e-7);
        self.ramp_step.store(step.to_bits(), Ordering::Release);
        self.leaving.store(true, Ordering::Release);
    }

    pub fn set_fade_in(&self, fade_ms: u32) {
        if fade_ms == 0 {
            self.ramp_step.store(self.default_ramp_step.to_bits(), Ordering::Release);
            return;
        }
        let target = f32::from_bits(self.gain.load(Ordering::Acquire)).max(0.01);
        let frames = (f64::from(self.device_rate) * f64::from(fade_ms) / 1000.0).max(1.0);
        let step = (target / frames as f32).max(1e-7);
        self.ramp_step.store(step.to_bits(), Ordering::Release);
    }

    pub fn is_leaving(&self) -> bool {
        self.leaving.load(Ordering::Acquire)
    }

    pub fn silent(&self) -> bool {
        f32::from_bits(self.level.load(Ordering::Acquire)) == 0.0
    }

    pub fn set_gain(&self, gain: f32) {
        self.gain.store(gain.clamp(0.0, 1.0).to_bits(), Ordering::Release);
    }

    pub fn restart(&self, position_us: i64, rate: f64) {
        let epoch = {
            let attached = self.attached.lock().expect("audio attached poisoned");
            if *attached { self.ring.request_flush() } else { self.ring.flush_unconsumed() }
        };
        self.drained.store(false, Ordering::Release);
        *self.anchor.lock().expect("audio anchor poisoned") = Anchor { epoch, position_us, rate };
    }

    pub fn position(&self, now_us: i64) -> i64 {
        let anchor = *self.anchor.lock().expect("audio anchor poisoned");
        audio_position(anchor, self.timing.get(), self.device_rate, now_us)
    }

    pub fn render(&self, out: &mut [f32], heard_at_us: i64) {
        self.ring.service_flush();
        let epoch = self.ring.epoch();
        if self.epoch_seen.swap(epoch, Ordering::AcqRel) != epoch {
            self.frames_since_flush.store(0, Ordering::Release);
            self.refilling.store(true, Ordering::Release);
        }
        let drained = self.drained.load(Ordering::Acquire);
        if self.refilling.load(Ordering::Acquire) && (drained || self.ring.len() >= self.refill_samples) {
            self.refilling.store(false, Ordering::Release);
        }
        let refilling = self.refilling.load(Ordering::Acquire);
        let running = self.running.load(Ordering::Acquire) && !refilling;
        let leaving = self.leaving.load(Ordering::Acquire);
        let target = if running && !leaving { f32::from_bits(self.gain.load(Ordering::Acquire)) } else { 0.0 };
        let mut level = f32::from_bits(self.level.load(Ordering::Acquire));
        let step = f32::from_bits(self.ramp_step.load(Ordering::Acquire));
        let fading_out = level > 0.0 && !refilling;
        let read = if running || fading_out { self.ring.pop(out) } else { 0 };
        for frame in out[..read].chunks_mut(self.channels.max(1) as usize) {
            level = if level < target { (level + step).min(target) } else { (level - step).max(target) };
            for sample in frame {
                *sample *= level;
            }
        }
        if !leaving && (level - target).abs() < 1e-6 && step != self.default_ramp_step {
            self.ramp_step.store(self.default_ramp_step.to_bits(), Ordering::Release);
        }
        if read < out.len() && !refilling && (!running || leaving || (drained && self.auto_leave.load(Ordering::Acquire))) {
            level = 0.0;
            if drained && self.auto_leave.load(Ordering::Acquire) {
                self.leaving.store(true, Ordering::Release);
            }
        }
        self.level.store(level.to_bits(), Ordering::Release);
        out[read..].fill(0.0);
        if running && !leaving && read < out.len() && !drained {
            self.underruns.fetch_add(1, Ordering::Relaxed);
        }
        let frames = (read / self.channels.max(1) as usize) as u64;
        let before = self.frames_since_flush.fetch_add(frames, Ordering::AcqRel);
        self.timing.publish(AudioTiming { epoch, frames_before_block: before, block_frames: frames, block_heard_at_us: heard_at_us });
    }
}
