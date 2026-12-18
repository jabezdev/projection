mod action;
mod commands;
mod events;
mod feed;
mod input;
mod library;
mod macros;
pub mod model;
mod motion_state;
mod output_config;
mod outputs;
mod playback;
mod program;
pub mod sync;

pub use action::{access_of_command, catalog as action_catalog, Access, Action, ActionGroup, ActionInfo, Origin, Role, StateDigest};
pub use input::{InputBinding, InputBindings, InputTrigger, MidiMessage, INPUT_BINDINGS_VERSION};
pub use output_config::{default_bible_looks, BackgroundFit, Easing, OutputConfig, TextAlign, TransitionDirection, TransitionKind, VerticalAlign, OUTPUT_CONFIG_VERSION, SHADER_PRESETS};
pub use outputs::{parse_hex_color, Backdrop, FeedDef, NdiDef, RecordDef, ShareDef, TextFileDef, TextFormat, FEED_MAX_FPS, FEED_MAX_HEIGHT, FEED_MAX_WIDTH, FEED_MIN_FPS, FEED_MIN_SIDE, SHARE_KEY_LEN, MaskShape, OutputDef, OutputGeometry, OutputKind, OutputLayers, OutputMask, OutputWall, OutputsConfig, TestPattern, MAIN_AUDIENCE, MAIN_STAGE, MAX_OUTPUTS, OUTPUTS_VERSION};
pub use commands::*;
pub use events::*;
pub use feed::*;
pub use library::*;
pub use macros::{Macro, MacroFile, MacroStep, MAX_MACROS, MAX_STEPS, MAX_WAIT_MS};
pub use motion_state::*;
pub use playback::*;
pub use program::*;

#[cfg(test)]
mod tests;
