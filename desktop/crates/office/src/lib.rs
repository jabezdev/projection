mod docx;
mod engine;
mod google;
mod package;
mod pptx;
mod process;
mod scripts;
mod show;
mod xml;

#[cfg(test)]
mod fixtures;

pub use docx::read_docx;
pub use engine::{available, choose, convert_to_pdf, kind_of, powerpoint_installed, Availability, Engine, Kind};
pub use google::{export_url, file_name, is_pdf};
pub use pptx::read_pptx;
pub use show::{Show, State, Step};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Imported {
    pub slides: Vec<String>,
    pub notes: String,
    pub left_out: usize,
}

pub fn read_text(path: &std::path::Path) -> anyhow::Result<Imported> {
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    match extension.as_str() {
        "pptx" | "pptm" | "ppsx" | "ppsm" | "potx" => read_pptx(path),
        "docx" | "docm" | "dotx" => read_docx(path),
        _ => anyhow::bail!("PALTO reads the text of .pptx and .docx files. Save this file in one of those formats, or import it as pictures"),
    }
}
