mod batching;
mod color;
mod draw_list;
mod motion_text;
mod painter;
mod reveal;

pub use color::*;
pub use draw_list::*;
pub use motion_text::*;
pub use painter::*;
pub use reveal::*;
use batching::*;

#[cfg(test)]
mod tests;
