mod api;
mod eval;
pub mod frame;
pub mod model;
pub mod presets;

pub use api::{evaluate, Playhead};
pub use frame::*;
pub use model::*;

#[cfg(test)]
mod tests;
