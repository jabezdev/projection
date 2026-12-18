use serde::{Deserialize, Serialize};

pub const CHANNELS: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    #[default]
    ArtNet,
    Sacn,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Level {
    pub channel: u16,
    pub value: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Scene {
    pub name: String,
    pub levels: Vec<Level>,
    pub fade_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DmxSettings {
    pub enabled: bool,
    pub protocol: Protocol,
    pub host: String,
    pub universe: u16,
    pub scenes: Vec<Scene>,
}

impl Default for DmxSettings {
    fn default() -> Self {
        Self { enabled: false, protocol: Protocol::ArtNet, host: String::new(), universe: 1, scenes: Vec::new() }
    }
}

impl Scene {
    pub fn frame(&self) -> [u8; CHANNELS] {
        let mut frame = [0u8; CHANNELS];
        for level in &self.levels {
            if let Some(slot) = usize::from(level.channel).checked_sub(1).and_then(|index| frame.get_mut(index)) {
                *slot = level.value;
            }
        }
        frame
    }
}

pub fn blend(from: &[u8; CHANNELS], to: &[u8; CHANNELS], progress: f32) -> [u8; CHANNELS] {
    let mut frame = [0u8; CHANNELS];
    for (slot, (a, b)) in frame.iter_mut().zip(from.iter().zip(to)) {
        *slot = (f32::from(*a) + (f32::from(*b) - f32::from(*a)) * progress.clamp(0.0, 1.0)).round() as u8;
    }
    frame
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scene_is_a_whole_frame_with_unlisted_channels_dark() {
        let scene = Scene { name: "Worship".into(), levels: vec![Level { channel: 1, value: 255 }, Level { channel: 512, value: 10 }, Level { channel: 0, value: 9 }, Level { channel: 513, value: 9 }], fade_ms: 0 };
        let frame = scene.frame();
        assert_eq!((frame[0], frame[1], frame[511]), (255, 0, 10));
        assert_eq!(frame.iter().filter(|v| **v != 0).count(), 2);
    }

    #[test]
    fn fades_blend_every_channel() {
        let mut from = [0u8; CHANNELS];
        let mut to = [0u8; CHANNELS];
        from[0] = 200;
        to[1] = 100;
        let half = blend(&from, &to, 0.5);
        assert_eq!((half[0], half[1]), (100, 50));
        assert_eq!(blend(&from, &to, 1.0)[0], 0);
    }
}
