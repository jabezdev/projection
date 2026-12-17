#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

impl Mode {
    pub fn parse(text: &str) -> Option<Mode> {
        let (size, fps) = text.split_once('@')?;
        let (width, height) = size.split_once('x')?;
        let mode = Mode { width: width.trim().parse().ok()?, height: height.trim().parse().ok()?, fps: fps.trim().parse().ok()? };
        (mode.width >= 16 && mode.height >= 16 && mode.width <= 7680 && mode.height <= 4320 && (1..=120).contains(&mode.fps)).then_some(mode)
    }

    pub fn label(&self) -> String {
        format!("{}x{}@{}", self.width, self.height, self.fps)
    }
}

pub const PRESETS: &[Mode] = &[
    Mode { width: 1920, height: 1080, fps: 30 },
    Mode { width: 1280, height: 720, fps: 30 },
    Mode { width: 1280, height: 720, fps: 60 },
    Mode { width: 960, height: 540, fps: 30 },
    Mode { width: 640, height: 480, fps: 30 },
];

pub const DEFAULT: Mode = Mode { width: 1280, height: 720, fps: 30 };
