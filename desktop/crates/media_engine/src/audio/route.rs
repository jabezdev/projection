use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioBusKind {
    Video,
    Music,
    Aux,
}

impl AudioBusKind {
    pub fn as_u8(self) -> u8 {
        match self {
            Self::Video => 0,
            Self::Music => 1,
            Self::Aux => 2,
        }
    }

    pub fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::Video,
            1 => Self::Music,
            _ => Self::Aux,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioChannelRoute {
    Stereo { first: u16 },
    Mono { channel: u16 },
    MonoSum,
}

impl Default for AudioChannelRoute {
    fn default() -> Self {
        Self::Stereo { first: 0 }
    }
}

impl AudioChannelRoute {
    pub fn pack(self) -> u32 {
        match self {
            Self::Stereo { first } => u32::from(first),
            Self::Mono { channel } => (1u32 << 24) | u32::from(channel),
            Self::MonoSum => 2u32 << 24,
        }
    }

    pub fn unpack(bits: u32) -> Self {
        match bits >> 24 {
            1 => Self::Mono { channel: (bits & 0xFFFF) as u16 },
            2 => Self::MonoSum,
            _ => Self::Stereo { first: (bits & 0xFFFF) as u16 },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BusConfig {
    pub device: Option<String>,
    pub channels: AudioChannelRoute,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDeviceInfo {
    pub name: String,
    pub channels: u16,
    pub rate: u32,
    pub is_default: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OutputStatus {
    pub active_device: Option<String>,
    pub channels: u16,
    pub rate: u32,
    pub fallback: bool,
    pub unavailable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MixerLevels {
    pub video: f32,
    pub music: f32,
    pub master: f32,
}

pub fn route_frame(input: &[f32], output: &mut [f32], route: AudioChannelRoute) {
    let n = output.len();
    if n == 0 {
        return;
    }
    let (l, r) = match input.len() {
        0 => (0.0, 0.0),
        1 => (input[0], input[0]),
        _ => (input[0], input[1]),
    };
    let mono = 0.5 * (l + r);
    match route {
        AudioChannelRoute::Stereo { first } => {
            let first = usize::from(first);
            if n == 1 {
                output[0] += mono;
            } else if first + 1 < n {
                output[first] += l;
                output[first + 1] += r;
            } else if first < n {
                output[first] += mono;
            } else {
                output[0] += l;
                output[1] += r;
            }
        }
        AudioChannelRoute::Mono { channel } => {
            let index = if usize::from(channel) < n { usize::from(channel) } else { 0 };
            output[index] += mono;
        }
        AudioChannelRoute::MonoSum => {
            if n == 1 {
                output[0] += mono;
            } else {
                output[0] += mono;
                output[1] += mono;
            }
        }
    }
}

pub fn test_chime_samples(rate: u32, channels: u16) -> Vec<f32> {
    let ch = usize::from(channels.max(1));
    let total_frames = ((rate as f64) * 0.55) as usize;
    let split = ((rate as f64) * 0.22) as usize;
    let mut out = Vec::with_capacity(total_frames * ch);
    for frame in 0..total_frames {
        let t = frame as f32 / rate.max(1) as f32;
        let (freq, local_t, dur) = if frame < split {
            (523.25f32, frame as f32 / rate.max(1) as f32, 0.22f32)
        } else {
            (659.25f32, (frame - split) as f32 / rate.max(1) as f32, 0.33f32)
        };
        let attack = (local_t / 0.015).min(1.0);
        let release = ((dur - local_t) / dur).clamp(0.0, 1.0).powf(1.4);
        let env = attack * release * 0.25;
        let sample = (TAU * freq * t).sin() * env;
        for _ in 0..ch {
            out.push(sample);
        }
    }
    out
}
