mod batching;
mod color;
mod draw_list;
mod motion_text;
mod painter;

pub use color::*;
pub use draw_list::*;
pub use motion_text::*;
pub use painter::*;
use batching::*;

#[cfg(test)]
mod tests;
