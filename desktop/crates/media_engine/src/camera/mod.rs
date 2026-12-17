mod list;
mod mode;
mod run;

pub use list::list;
pub use mode::{Mode, DEFAULT, PRESETS};
pub use run::{run, BgraFrame};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub name: String,
}

#[cfg(test)]
mod tests;
