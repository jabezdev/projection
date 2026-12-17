use serde::{Deserialize, Serialize};

use crate::model::Credits;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum CreditShow {
    Off,
    #[default]
    First,
    Last,
    All,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CreditConfig {
    #[serde(rename = "creditShow")]
    pub show: CreditShow,
    #[serde(rename = "creditTitle")]
    pub title: bool,
    #[serde(rename = "creditAuthors")]
    pub authors: bool,
    #[serde(rename = "creditCcli")]
    pub ccli: bool,
    #[serde(rename = "creditLicense")]
    pub license: bool,
    #[serde(rename = "creditSize")]
    pub size: f64,
    #[serde(rename = "creditOpacity")]
    pub opacity: f64,
    #[serde(rename = "creditTop")]
    pub top: bool,
    #[serde(rename = "churchLicense")]
    pub church_license: String,
    #[serde(rename = "logSongUsage")]
    pub log_usage: bool,
}

impl Default for CreditConfig {
    fn default() -> Self {
        Self {
            show: CreditShow::First,
            title: false,
            authors: true,
            ccli: true,
            license: true,
            size: 1.7,
            opacity: 85.0,
            top: false,
            church_license: String::new(),
            log_usage: true,
        }
    }
}

impl CreditConfig {
    pub fn validate(&self) -> Result<(), String> {
        if !self.size.is_finite() || !self.opacity.is_finite() || self.size <= 0.0 {
            return Err("Copyright line size must be a number greater than zero".into());
        }
        if !(0.0..=100.0).contains(&self.opacity) {
            return Err("Opacity must be between 0 and 100".into());
        }
        Ok(())
    }

    pub fn shows(&self, step: u32, steps: usize) -> bool {
        match self.show {
            CreditShow::Off => false,
            CreditShow::First => step == 0,
            CreditShow::Last => steps > 0 && step as usize == steps - 1,
            CreditShow::All => true,
        }
    }

    pub fn line(&self, title: &str, credits: &Credits) -> String {
        let mut parts: Vec<String> = Vec::new();
        let names: Vec<&str> = credits.authors.iter().map(|a| a.name.trim()).filter(|n| !n.is_empty()).collect();
        let by = if self.authors && !names.is_empty() { Some(names.join(", ")) } else { None };
        let head = [Some(title.trim()).filter(|t| self.title && !t.is_empty()).map(String::from), by].into_iter().flatten().collect::<Vec<_>>().join(", ");
        if !head.is_empty() {
            parts.push(head);
        }
        if let Some(copyright) = credits.copyright.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
            parts.push(copyright_text(copyright));
        }
        let number = credits.ccli.as_deref().map(str::trim).filter(|n| !n.is_empty());
        if let Some(number) = number.filter(|_| self.ccli) {
            parts.push(format!("CCLI Song #{number}"));
        }
        let license = self.church_license.trim();
        if self.license && number.is_some() && !license.is_empty() {
            parts.push(format!("CCLI License #{license}"));
        }
        let mut line = parts.iter().map(|p| p.trim_end_matches('.')).collect::<Vec<_>>().join(". ");
        if !line.is_empty() {
            line.push('.');
        }
        line
    }
}

fn copyright_text(text: &str) -> String {
    let lower = text.to_lowercase();
    let marked = ["©", "(c)", "copyright", "public domain"].iter().any(|m| lower.contains(m));
    if marked { text.to_string() } else { format!("© {text}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Author;

    fn credits() -> Credits {
        Credits {
            authors: vec![Author { name: "John Newton".into(), role: None }, Author { name: "Edwin Excell".into(), role: None }],
            copyright: Some("Public Domain".into()),
            ccli: Some("22025".into()),
            publisher: None,
            year: Some(1779),
        }
    }

    #[test]
    fn the_line_joins_what_the_song_has() {
        let config = CreditConfig { church_license: "123456".into(), ..Default::default() };
        assert_eq!(config.line("Amazing Grace", &credits()), "John Newton, Edwin Excell. Public Domain. CCLI Song #22025. CCLI License #123456.");
    }

    #[test]
    fn missing_parts_leave_no_gaps() {
        let config = CreditConfig { church_license: "123456".into(), ..Default::default() };
        let bare = Credits { copyright: Some("2006 Sixsteps Music".into()), ..Default::default() };
        assert_eq!(config.line("Song", &bare), "© 2006 Sixsteps Music.");
        assert_eq!(config.line("Song", &Credits::default()), "");
    }

    #[test]
    fn the_license_number_only_goes_with_a_song_number() {
        let config = CreditConfig { church_license: "9".into(), ..Default::default() };
        let no_number = Credits { ccli: None, ..credits() };
        assert!(!config.line("Song", &no_number).contains("License"));
    }

    #[test]
    fn parts_can_be_switched_off_and_the_title_added() {
        let config = CreditConfig { title: true, authors: false, ccli: false, church_license: "9".into(), ..Default::default() };
        assert_eq!(config.line("Amazing Grace", &credits()), "Amazing Grace. Public Domain. CCLI License #9.");
    }

    #[test]
    fn settings_files_keep_the_flat_names() {
        let config: crate::OutputConfig = serde_json::from_str(r#"{"creditShow":"all","churchLicense":"77","creditSize":2,"futureOption":1}"#).unwrap();
        assert_eq!((config.credit.show, config.credit.church_license.as_str(), config.credit.size), (CreditShow::All, "77", 2.0));
        assert!(config.credit.log_usage);
        assert_eq!(config.extra.keys().collect::<Vec<_>>(), ["futureOption"]);
        let written = serde_json::to_value(&config).unwrap();
        assert_eq!((written["creditShow"].as_str(), written["churchLicense"].as_str()), (Some("all"), Some("77")));
        config.validate().unwrap();
    }

    #[test]
    fn first_last_and_all_pick_the_slides() {
        let first = CreditConfig::default();
        assert!(first.shows(0, 5) && !first.shows(1, 5));
        let last = CreditConfig { show: CreditShow::Last, ..Default::default() };
        assert!(last.shows(4, 5) && !last.shows(0, 5));
        let all = CreditConfig { show: CreditShow::All, ..Default::default() };
        assert!(all.shows(2, 5));
        assert!(!CreditConfig { show: CreditShow::Off, ..Default::default() }.shows(0, 5));
    }
}
