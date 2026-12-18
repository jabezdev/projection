use crate::model::Look;
use crate::OutputConfig;

fn look(id: &str, name: &str, changes: &[(&str, &str)]) -> Look {
    Look { id: id.into(), name: name.into(), changes: changes.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }
}

pub fn default_bible_looks() -> Vec<Look> {
    vec![
        look("bible-lower-third", "Lower third", &[("vertical", "bottom"), ("align", "left"), ("size", "3.6"), ("weight", "600"), ("marginX", "6"), ("marginY", "6"), ("lineHeight", "1.3"), ("boxColor", "#000000"), ("boxOpacity", "70")]),
        look("bible-big-centered", "Big centered", &[("vertical", "center"), ("size", "6.5"), ("lineHeight", "1.15"), ("textShadow", "true"), ("shadowSize", "16"), ("shadowOpacity", "85")]),
        look("bible-clean-white", "Clean white", &[("vertical", "center"), ("size", "4.6"), ("weight", "600"), ("color", "#111111"), ("boxColor", "#ffffff"), ("boxOpacity", "92"), ("lineHeight", "1.3")]),
        look("bible-reading", "Reading", &[("vertical", "center"), ("align", "left"), ("size", "4.2"), ("weight", "500"), ("marginX", "10"), ("lineHeight", "1.45"), ("verseNumbers", "superscript"), ("redLetter", "true")]),
    ]
}

impl OutputConfig {
    pub fn with_bible_look(&self, id: Option<&str>) -> OutputConfig {
        let Some(look) = id.and_then(|id| self.bible_looks.iter().find(|l| l.id == id)) else { return self.clone() };
        Some(self.with_changes(&look.changes)).filter(|c| c.validate().is_ok()).unwrap_or_else(|| self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bible_look_changes_only_text_style() {
        let base = OutputConfig { logo_path: "logo.png".into(), ..OutputConfig::default() };
        let looked = base.with_bible_look(Some("bible-clean-white"));
        assert_eq!((looked.color.as_str(), looked.box_opacity, looked.logo_path.as_str()), ("#111111", 92.0, "logo.png"));
        assert_eq!(base.with_bible_look(Some("missing")), base);
        assert_eq!(base.with_bible_look(None), base);
    }

    #[test]
    fn broken_values_fall_back_to_the_settings_style() {
        let base = OutputConfig { bible_looks: vec![look("bad", "Bad", &[("size", "-4")])], ..OutputConfig::default() };
        assert_eq!(base.with_bible_look(Some("bad")), base);
    }

    #[test]
    fn old_settings_files_get_the_built_in_bible_looks() {
        let config: OutputConfig = serde_json::from_str(r#"{"size": 5}"#).unwrap();
        assert_eq!(config.bible_looks.len(), 4);
        let cleared: OutputConfig = serde_json::from_str(r#"{"bibleLooks": []}"#).unwrap();
        assert!(cleared.bible_looks.is_empty());
    }
}
