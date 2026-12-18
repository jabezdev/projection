use std::path::{Path, PathBuf};

use anyhow::Context;

pub const SLIDESHOW: (&str, &str) = ("slideshow.ps1", include_str!("scripts/slideshow.ps1"));
pub const POWERPOINT_PDF: (&str, &str) = ("powerpoint-pdf.ps1", include_str!("scripts/powerpoint-pdf.ps1"));
pub const WORD_PDF: (&str, &str) = ("word-pdf.ps1", include_str!("scripts/word-pdf.ps1"));

pub fn folder() -> PathBuf {
    std::env::temp_dir().join("palto-office")
}

pub fn write(script: (&str, &str)) -> anyhow::Result<PathBuf> {
    let directory = folder();
    std::fs::create_dir_all(&directory).with_context(|| format!("Creating {}", directory.display()))?;
    let path = directory.join(script.0);
    if std::fs::read_to_string(&path).ok().as_deref() != Some(script.1) {
        std::fs::write(&path, script.1).with_context(|| format!("Writing {}", path.display()))?;
    }
    Ok(path)
}

pub fn powershell(script: &Path) -> std::process::Command {
    let mut command = crate::process::command("powershell.exe");
    command.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"]).arg(script);
    command
}
