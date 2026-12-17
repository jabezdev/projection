use serde::{Deserialize, Serialize};

pub const MAX_TEXT: usize = 6000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub id: String,
    pub kind: String,
    pub created_ms: i64,
    pub version: String,
    pub os: String,
    pub thread: String,
    pub location: String,
    pub message: String,
    pub backtrace: String,
    pub graphics: String,
    pub handled: bool,
}

impl Report {
    pub fn panic(created_ms: i64, thread: &str, location: &str, message: &str, backtrace: &str, graphics: &str) -> Self {
        Self {
            id: format!("crash-{created_ms}"),
            kind: "panic".into(),
            created_ms,
            version: env!("CARGO_PKG_VERSION").into(),
            os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
            thread: thread.into(),
            location: scrub(location),
            message: scrub(message),
            backtrace: scrub(backtrace),
            graphics: graphics.into(),
            handled: false,
        }
    }

    pub fn unexpected_exit(created_ms: i64, graphics: &str) -> Self {
        Self { kind: "unexpected-exit".into(), ..Self::panic(created_ms, "", "", "PALTO stopped without writing an error. The graphics driver or the system may have ended it.", "", graphics) }
    }

    pub fn summary(&self) -> String {
        match self.kind.as_str() {
            "panic" => format!("A program error in {}", if self.location.is_empty() { "an unknown place" } else { &self.location }),
            _ => "PALTO stopped without writing an error".into(),
        }
    }

    pub fn text(&self) -> String {
        format!(
            "PALTO crash report\nVersion: {}\nSystem: {}\nGraphics: {}\nKind: {}\nThread: {}\nWhere: {}\nWhat: {}\n\n{}\n",
            self.version, self.os, self.graphics, self.kind, self.thread, self.location, self.message, self.backtrace
        )
    }
}

pub fn scrub(text: &str) -> String {
    let mut out = text.to_string();
    let mut names: Vec<String> = Vec::new();
    names.extend(dirs::home_dir().map(|home| home.to_string_lossy().into_owned()));
    names.extend(std::env::var("USERNAME").ok());
    names.extend(std::env::var("USER").ok());
    for name in names.into_iter().filter(|name| name.len() > 2) {
        out = out.replace(&name, "<user>");
    }
    if out.len() > MAX_TEXT {
        let mut end = MAX_TEXT;
        while !out.is_char_boundary(end) {
            end -= 1;
        }
        out.truncate(end);
        out.push_str("\n(cut)");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_home_folder_never_appears_in_a_report() {
        let home = dirs::home_dir().unwrap().to_string_lossy().into_owned();
        let report = Report::panic(5, "engine", &format!("{home}/src/main.rs:4:2"), &format!("cannot open {home}/Songs"), "", "automatic");
        assert!(!report.text().contains(&home));
        assert!(report.text().contains("<user>/src/main.rs:4:2"));
    }

    #[test]
    fn long_text_is_cut_on_a_character_boundary() {
        let long = "é".repeat(MAX_TEXT);
        let cut = scrub(&long);
        assert!(cut.len() <= MAX_TEXT + 8);
        assert!(cut.ends_with("(cut)"));
    }

    #[test]
    fn an_unexpected_exit_says_there_was_no_error() {
        let report = Report::unexpected_exit(9, "compatible");
        assert_eq!(report.summary(), "PALTO stopped without writing an error");
        assert_eq!(report.id, "crash-9");
    }
}
