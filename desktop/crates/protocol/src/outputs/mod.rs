mod feed;
mod validate;

pub use feed::*;

use serde::{Deserialize, Serialize};

pub const OUTPUTS_VERSION: u32 = 1;
pub const MAX_OUTPUTS: usize = 8;
pub const MAIN_AUDIENCE: &str = "projection";
pub const MAIN_STAGE: &str = "confidence";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "camelCase")]
pub enum OutputKind {
    #[default]
    Audience,
    Stage,
    LowerThird,
}

impl OutputKind {
    pub fn shows_slides(self) -> bool {
        self != OutputKind::Stage
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct OutputLayers {
    pub background: bool,
    pub words: bool,
    pub graphics: bool,
    pub lower_third: bool,
    pub overlays: bool,
}

impl Default for OutputLayers {
    fn default() -> Self {
        Self { background: true, words: true, graphics: true, lower_third: true, overlays: true }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TestPattern {
    #[default]
    None,
    Identify,
    ColorBars,
    Grid,
    SafeArea,
    White,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OutputGeometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum MaskShape {
    #[default]
    None,
    Rounded,
    Ellipse,
    Arch,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct OutputMask {
    pub shape: MaskShape,
    pub feather: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

impl OutputMask {
    pub fn is_empty(&self) -> bool {
        self.shape == MaskShape::None && [self.top, self.right, self.bottom, self.left].iter().all(|edge| *edge <= 0.0)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct OutputWall {
    pub columns: u32,
    pub rows: u32,
    pub column: u32,
    pub row: u32,
    pub overlap: f64,
    pub gamma: f64,
}

impl Default for OutputWall {
    fn default() -> Self {
        Self { columns: 2, rows: 1, column: 0, row: 0, overlap: 0.0, gamma: 2.2 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct OutputDef {
    pub id: String,
    pub name: String,
    pub kind: OutputKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look: Option<String>,
    pub layers: OutputLayers,
    pub max_lines: u32,
    pub inset: f64,
    pub mirror: bool,
    pub mask: OutputMask,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wall: Option<OutputWall>,
    pub hide_cursor: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed: Option<FeedDef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share: Option<ShareDef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_file: Option<TextFileDef>,
}

impl Default for OutputDef {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            kind: OutputKind::Audience,
            look: None,
            layers: OutputLayers::default(),
            max_lines: 0,
            inset: 0.0,
            mirror: false,
            mask: OutputMask::default(),
            wall: None,
            hide_cursor: true,
            feed: None,
            share: None,
            text_file: None,
        }
    }
}

impl OutputDef {
    pub fn new(id: &str, name: &str, kind: OutputKind) -> Self {
        let base = Self { id: id.into(), name: name.into(), kind, ..Self::default() };
        match kind {
            OutputKind::LowerThird => Self {
                look: Some("lower-third".into()),
                layers: OutputLayers { background: false, graphics: false, ..OutputLayers::default() },
                max_lines: 2,
                ..base
            },
            _ => base,
        }
    }

    pub fn new_feed(id: &str, name: &str, kind: OutputKind) -> Self {
        let base = Self::new(id, name, kind);
        let (width, height) = match kind {
            OutputKind::LowerThird => (1920, 360),
            OutputKind::Stage => (1280, 720),
            OutputKind::Audience => (1920, 1080),
        };
        Self { feed: Some(FeedDef { width, height, ..FeedDef::default() }), ..base }
    }

    pub fn is_windowless(&self) -> bool {
        self.feed.is_some()
    }

    pub fn is_permanent(&self) -> bool {
        self.id == MAIN_AUDIENCE || self.id == MAIN_STAGE
    }

    pub fn shows_words(&self) -> bool {
        self.kind.shows_slides() && self.layers.words
    }

    pub fn shows_background(&self) -> bool {
        self.kind == OutputKind::Audience && self.layers.background
    }

    pub fn window_title(&self) -> String {
        format!("PALTO {}", self.name)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct OutputsConfig {
    pub version: u32,
    pub outputs: Vec<OutputDef>,
}

impl Default for OutputsConfig {
    fn default() -> Self {
        Self {
            version: OUTPUTS_VERSION,
            outputs: vec![
                OutputDef::new(MAIN_AUDIENCE, "Projection", OutputKind::Audience),
                OutputDef::new(MAIN_STAGE, "Confidence", OutputKind::Stage),
            ],
        }
    }
}

impl OutputsConfig {
    pub fn get(&self, id: &str) -> Option<&OutputDef> {
        self.outputs.iter().find(|output| output.id == id)
    }

    pub fn repaired(mut self) -> Self {
        let defaults = OutputsConfig::default();
        for (index, permanent) in defaults.outputs.into_iter().enumerate() {
            match self.outputs.iter().position(|o| o.id == permanent.id) {
                Some(found) => {
                    let mut kept = self.outputs.remove(found);
                    kept.kind = permanent.kind;
                    kept.feed = None;
                    self.outputs.insert(index, kept);
                }
                None => self.outputs.insert(index, permanent),
            }
        }
        let mut seen = std::collections::HashSet::new();
        self.outputs.retain(|o| !o.id.trim().is_empty() && seen.insert(o.id.clone()));
        self.outputs.truncate(MAX_OUTPUTS);
        self.version = OUTPUTS_VERSION;
        self
    }

    pub fn next_id(&self) -> String {
        (3..).map(|n| format!("output-{n}")).find(|id| self.get(id).is_none()).unwrap_or_default()
    }

    pub fn add(&mut self, kind: OutputKind) -> Result<&OutputDef, String> {
        if self.outputs.len() >= MAX_OUTPUTS {
            return Err(format!("PALTO drives at most {MAX_OUTPUTS} outputs. Remove one before adding another."));
        }
        let id = self.next_id();
        let label = match kind {
            OutputKind::Audience => "Screen",
            OutputKind::Stage => "Stage",
            OutputKind::LowerThird => "Lower third",
        };
        let same = self.outputs.iter().filter(|o| o.kind == kind).count();
        let name = if same == 0 { label.to_string() } else { format!("{label} {}", same + 1) };
        self.outputs.push(OutputDef::new(&id, &name, kind));
        Ok(self.outputs.last().expect("just pushed"))
    }

    pub fn add_feed(&mut self, kind: OutputKind) -> Result<&OutputDef, String> {
        if self.outputs.len() >= MAX_OUTPUTS {
            return Err(format!("PALTO drives at most {MAX_OUTPUTS} outputs. Remove one before adding another."));
        }
        let id = self.next_id();
        let label = match kind {
            OutputKind::Audience => "Feed",
            OutputKind::Stage => "Stage feed",
            OutputKind::LowerThird => "Lower third feed",
        };
        let same = self.outputs.iter().filter(|o| o.is_windowless() && o.kind == kind).count();
        let name = if same == 0 { label.to_string() } else { format!("{label} {}", same + 1) };
        self.outputs.push(OutputDef::new_feed(&id, &name, kind));
        Ok(self.outputs.last().expect("just pushed"))
    }

    pub fn remove(&mut self, id: &str) -> Result<(), String> {
        let output = self.get(id).ok_or("That output no longer exists")?;
        if output.is_permanent() {
            return Err(format!("{} is built in. Turn it off instead of removing it.", output.name));
        }
        self.outputs.retain(|o| o.id != id);
        Ok(())
    }

    pub fn replace(&mut self, output: OutputDef) -> Result<(), String> {
        let slot = self.outputs.iter_mut().find(|o| o.id == output.id).ok_or("That output no longer exists")?;
        if slot.is_permanent() && slot.kind != output.kind {
            return Err(format!("{} keeps its role. Add another output for a different role.", slot.name));
        }
        if slot.is_windowless() != output.is_windowless() {
            return Err(format!("{} cannot change between a window and a feed. Add a new output instead.", slot.name));
        }
        *slot = output;
        Ok(())
    }

    pub fn feeds(&self) -> impl Iterator<Item = &OutputDef> {
        self.outputs.iter().filter(|o| o.is_windowless())
    }

    pub fn word_outputs(&self) -> impl Iterator<Item = &OutputDef> {
        self.outputs.iter().filter(|o| o.shows_words())
    }
}

#[cfg(test)]
mod tests;
