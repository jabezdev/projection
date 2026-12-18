use serde::{Deserialize, Serialize};

pub const FEED_MIN_SIDE: u32 = 64;
pub const FEED_MAX_WIDTH: u32 = 3840;
pub const FEED_MAX_HEIGHT: u32 = 2160;
pub const FEED_MIN_FPS: u32 = 5;
pub const FEED_MAX_FPS: u32 = 60;
pub const SHARE_KEY_LEN: usize = 16;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum Backdrop {
    #[default]
    Transparent,
    Chroma,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct NdiDef {
    pub name: String,
    pub key_source: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct RecordDef {
    pub folder: String,
    pub alpha: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct FeedDef {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub backdrop: Backdrop,
    pub color: String,
    pub straight_alpha: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ndi: Option<NdiDef>,
    pub record: RecordDef,
}

impl Default for FeedDef {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            fps: 30,
            backdrop: Backdrop::Transparent,
            color: "#00ff00".into(),
            straight_alpha: true,
            ndi: None,
            record: RecordDef::default(),
        }
    }
}

impl FeedDef {
    pub fn is_transparent(&self) -> bool {
        self.backdrop == Backdrop::Transparent
    }

    pub fn backdrop_rgba(&self) -> [u8; 4] {
        match self.backdrop {
            Backdrop::Transparent => [0, 0, 0, 0],
            Backdrop::Chroma => {
                let [r, g, b] = parse_hex_color(&self.color).unwrap_or([0, 255, 0]);
                [r, g, b, 255]
            }
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if !(FEED_MIN_SIDE..=FEED_MAX_WIDTH).contains(&self.width) || !(FEED_MIN_SIDE..=FEED_MAX_HEIGHT).contains(&self.height) {
            return Err(format!("A feed must be between {FEED_MIN_SIDE} by {FEED_MIN_SIDE} and {FEED_MAX_WIDTH} by {FEED_MAX_HEIGHT} pixels"));
        }
        if !self.width.is_multiple_of(2) || !self.height.is_multiple_of(2) {
            return Err("A feed width and height must be even numbers".into());
        }
        if !(FEED_MIN_FPS..=FEED_MAX_FPS).contains(&self.fps) {
            return Err(format!("A feed frame rate must be between {FEED_MIN_FPS} and {FEED_MAX_FPS}"));
        }
        if parse_hex_color(&self.color).is_none() {
            return Err("The chroma key colour must look like #00ff00".into());
        }
        if let Some(ndi) = &self.ndi {
            if ndi.name.chars().any(char::is_control) || ndi.name.len() > 120 {
                return Err("Give the NDI source a shorter name without special characters".into());
            }
        }
        Ok(())
    }
}

pub fn parse_hex_color(text: &str) -> Option<[u8; 3]> {
    let hex = text.strip_prefix('#')?;
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct ShareDef {
    pub key: String,
}

impl ShareDef {
    pub fn validate(&self) -> Result<(), String> {
        if self.key.len() < SHARE_KEY_LEN || !self.key.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err("The sharing key is missing. Turn sharing off and on again.".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum TextFormat {
    #[default]
    Text,
    Subtitles,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct TextFileDef {
    pub path: String,
    pub format: TextFormat,
}

impl TextFileDef {
    pub fn validate(&self) -> Result<(), String> {
        if self.path.trim().is_empty() {
            return Err("Choose a file for the text output".into());
        }
        if self.path.contains('\0') {
            return Err("The text file path is not valid".into());
        }
        Ok(())
    }
}
