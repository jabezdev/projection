use serde::{Deserialize, Serialize};

pub const FILENAME: &str = "speech-settings.json";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum CaptionMode {
    #[default]
    Original,
    Translated,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct SpeechSettings {
    pub microphone: String,
    pub stt_url: String,
    pub stt_key: String,
    pub stt_model: String,
    pub language: String,
    pub vocabulary: String,
    pub server_program: String,
    pub server_model: String,
    pub captions: bool,
    pub caption_mode: CaptionMode,
    pub caption_rows: u8,
    pub verses: bool,
    pub follow: bool,
    pub commands: bool,
    pub wake_word: String,
    pub translate_url: String,
    pub translate_key: String,
    pub translate_to: String,
    pub ai_url: String,
    pub ai_key: String,
    pub ai_model: String,
    pub send_off_computer: bool,
    pub voice: String,
    pub speech_rate: i32,
    pub duck_music: bool,
}

impl Default for SpeechSettings {
    fn default() -> Self {
        Self {
            microphone: String::new(),
            stt_url: "http://127.0.0.1:8178/v1/audio/transcriptions".into(),
            stt_key: String::new(),
            stt_model: String::new(),
            language: "en".into(),
            vocabulary: String::new(),
            server_program: String::new(),
            server_model: String::new(),
            captions: true,
            caption_mode: CaptionMode::Original,
            caption_rows: 2,
            verses: true,
            follow: false,
            commands: false,
            wake_word: "palto".into(),
            translate_url: String::new(),
            translate_key: String::new(),
            translate_to: String::new(),
            ai_url: String::new(),
            ai_key: String::new(),
            ai_model: String::new(),
            send_off_computer: false,
            voice: String::new(),
            speech_rate: 0,
            duck_music: true,
        }
    }
}

impl SpeechSettings {
    pub fn validate(&mut self) -> Result<(), String> {
        for (label, url) in [("The speech server address", &self.stt_url), ("The translator address", &self.translate_url), ("The AI address", &self.ai_url)] {
            let url = url.trim();
            if !url.is_empty() && !(url.starts_with("http://") || url.starts_with("https://")) {
                return Err(format!("{label} must start with http:// or https://"));
            }
        }
        self.caption_rows = self.caption_rows.clamp(1, 3);
        self.speech_rate = self.speech_rate.clamp(-10, 10);
        self.wake_word = self.wake_word.trim().to_lowercase();
        self.language = self.language.trim().to_lowercase();
        self.translate_to = self.translate_to.trim().to_string();
        Ok(())
    }

    pub fn needs_consent(url: &str) -> bool {
        !url.trim().is_empty() && !crate::api::is_local(url)
    }

    pub fn allowed(&self, url: &str) -> Result<(), String> {
        if Self::needs_consent(url) && !self.send_off_computer {
            return Err("This address is outside your network. Allow sending to online services in Settings, Speech and AI first.".into());
        }
        Ok(())
    }

    pub fn vocabulary_glossary(&self) -> String {
        self.vocabulary.lines().filter(|l| l.contains('=')).collect::<Vec<_>>().join("\n")
    }

    pub fn prompt(&self) -> String {
        let words: Vec<&str> = self.vocabulary.lines().map(|l| l.split_once('=').map_or(l, |(_, to)| to).trim()).filter(|w| !w.is_empty()).take(40).collect();
        words.join(", ")
    }

    pub fn translator(&self) -> bool {
        !self.translate_url.trim().is_empty() || (!self.ai_url.trim().is_empty() && !self.ai_model.trim().is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_or_partial_files_get_defaults() {
        let parsed: SpeechSettings = serde_json::from_str("{\"captions\": false}").unwrap();
        assert!(!parsed.captions);
        assert_eq!(parsed.wake_word, "palto");
        assert!(!parsed.follow && !parsed.commands, "automation that moves the screens starts off");
    }

    #[test]
    fn addresses_and_limits_are_checked() {
        let mut settings = SpeechSettings { ai_url: "ftp://x".into(), ..SpeechSettings::default() };
        assert!(settings.validate().unwrap_err().contains("AI address"));
        let mut settings = SpeechSettings { caption_rows: 9, speech_rate: 99, wake_word: " Palto ".into(), ..SpeechSettings::default() };
        settings.validate().unwrap();
        assert_eq!((settings.caption_rows, settings.speech_rate, settings.wake_word.as_str()), (3, 10, "palto"));
    }

    #[test]
    fn the_vocabulary_feeds_both_the_recogniser_hint_and_the_fixes() {
        let settings = SpeechSettings { vocabulary: "Grace Church
palto = PALTO

".into(), ..SpeechSettings::default() };
        assert_eq!(settings.prompt(), "Grace Church, PALTO");
        assert_eq!(settings.vocabulary_glossary(), "palto = PALTO");
    }

    #[test]
    fn online_services_need_consent() {
        let mut settings = SpeechSettings::default();
        assert!(settings.allowed("http://127.0.0.1:11434/v1/chat/completions").is_ok());
        assert!(settings.allowed("https://api.groq.com/openai/v1/audio/transcriptions").is_err());
        settings.send_off_computer = true;
        assert!(settings.allowed("https://api.groq.com/openai/v1/audio/transcriptions").is_ok());
    }

    #[test]
    fn a_translator_is_a_translate_server_or_a_chat_model() {
        assert!(!SpeechSettings::default().translator());
        assert!(SpeechSettings { translate_url: "http://127.0.0.1:5000/translate".into(), ..SpeechSettings::default() }.translator());
        assert!(SpeechSettings { ai_url: "http://127.0.0.1:11434/v1/chat/completions".into(), ai_model: "llama3.2".into(), ..SpeechSettings::default() }.translator());
    }
}
