use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::Context;

use crate::{process, scripts};

const LIMIT: Duration = Duration::from_secs(240);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Slides,
    Document,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    PowerPoint,
    Word,
    LibreOffice,
}

impl Engine {
    pub fn name(self) -> &'static str {
        match self {
            Engine::PowerPoint => "PowerPoint",
            Engine::Word => "Word",
            Engine::LibreOffice => "LibreOffice",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Availability {
    pub powerpoint: bool,
    pub word: bool,
    pub libreoffice: bool,
}

fn registered(class: &str) -> bool {
    if !cfg!(windows) {
        return false;
    }
    let mut command = process::command("reg");
    command.args(["query", &format!(r"HKCR\{class}\CLSID")]);
    matches!(process::run(command, Duration::from_secs(5)), Ok(Ok(())))
}

fn libreoffice() -> Option<PathBuf> {
    let names = ["soffice", "soffice.exe", "libreoffice"];
    let on_path = std::env::var_os("PATH").into_iter().flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>());
    let installed = ["ProgramFiles", "ProgramFiles(x86)"].into_iter().filter_map(std::env::var_os).map(|root| PathBuf::from(root).join("LibreOffice").join("program"));
    on_path.chain(installed).find_map(|folder| names.iter().map(|n| folder.join(n)).find(|p| p.is_file()))
}

pub fn powerpoint_installed() -> bool {
    registered("PowerPoint.Application")
}

pub fn available() -> Availability {
    Availability { powerpoint: registered("PowerPoint.Application"), word: registered("Word.Application"), libreoffice: libreoffice().is_some() }
}

pub fn kind_of(path: &Path) -> Option<Kind> {
    match extension(path).as_str() {
        "ppt" | "pptx" | "pptm" | "pps" | "ppsx" | "ppsm" | "pot" | "potx" | "odp" | "fodp" | "key" => Some(Kind::Slides),
        "doc" | "docx" | "docm" | "dotx" | "rtf" | "odt" | "fodt" => Some(Kind::Document),
        _ => None,
    }
}

fn extension(path: &Path) -> String {
    path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase()
}

pub fn choose(kind: Kind, extension: &str, available: Availability) -> Vec<Engine> {
    let microsoft = match kind {
        Kind::Slides => !matches!(extension, "odp" | "fodp" | "key"),
        Kind::Document => !matches!(extension, "odt" | "fodt"),
    };
    let office = match kind {
        Kind::Slides => (Engine::PowerPoint, available.powerpoint),
        Kind::Document => (Engine::Word, available.word),
    };
    let libre = (Engine::LibreOffice, available.libreoffice);
    let order = if microsoft { [office, libre] } else { [libre, office] };
    order.into_iter().filter(|(_, ready)| *ready).map(|(engine, _)| engine).collect()
}

fn file_url(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/").replace('%', "%25").replace(' ', "%20").replace('#', "%23");
    format!("file:///{}", text.trim_start_matches('/'))
}

fn run_engine(engine: Engine, input: &Path, output: &Path) -> anyhow::Result<Result<(), String>> {
    let directory = output.parent().context("The output has no folder")?;
    match engine {
        Engine::LibreOffice => {
            let program = libreoffice().context("LibreOffice is not installed")?;
            let profile = scripts::folder().join("libreoffice-profile");
            let mut command = process::command(program);
            command.args(["--headless", "--norestore", "--nologo", "--nofirststartwizard"]);
            command.arg(format!("-env:UserInstallation={}", file_url(&profile)));
            command.args(["--convert-to", "pdf", "--outdir"]).arg(directory).arg(input);
            process::run(command, LIMIT)
        }
        Engine::PowerPoint | Engine::Word => {
            let script = scripts::write(if engine == Engine::PowerPoint { scripts::POWERPOINT_PDF } else { scripts::WORD_PDF })?;
            let mut command = scripts::powershell(&script);
            command.arg("-InputPath").arg(input).arg("-OutputPath").arg(output);
            process::run(command, LIMIT)
        }
    }
}

pub fn convert_to_pdf(input: &Path, directory: &Path, available: Availability) -> Result<(PathBuf, Engine), String> {
    let kind = kind_of(input).ok_or("PALTO can turn PowerPoint, Impress, Word and Writer files into pictures. Choose a .pptx, .ppt, .odp, .docx, .doc or .odt file, or a PDF")?;
    let engines = choose(kind, &extension(input), available);
    if engines.is_empty() {
        return Err(match kind {
            Kind::Slides => "No program on this computer can turn slides into pictures. Install LibreOffice (free) or PowerPoint, or import the slides as text instead, or export a PDF from the program that made them".into(),
            Kind::Document => "No program on this computer can turn this document into pictures. Install LibreOffice (free) or Word, or import the document as text instead, or save it as a PDF first".into(),
        });
    }
    std::fs::create_dir_all(directory).map_err(|e| format!("Creating {}: {e}", directory.display()))?;
    let stem = input.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "slides".into());
    let output = directory.join(format!("{stem}.pdf"));
    let mut problems = Vec::new();
    for engine in engines {
        let _ = std::fs::remove_file(&output);
        match run_engine(engine, input, &output) {
            Ok(Ok(())) if output.is_file() => return Ok((output, engine)),
            Ok(Ok(())) => problems.push(format!("{} finished but made no PDF", engine.name())),
            Ok(Err(why)) => problems.push(format!("{} could not open the file: {why}", engine.name())),
            Err(e) => problems.push(format!("{} did not start: {e:#}", engine.name())),
        }
    }
    Err(problems.join(". "))
}

#[cfg(test)]
mod tests;
