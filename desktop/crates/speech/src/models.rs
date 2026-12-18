use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub id: &'static str,
    pub label: &'static str,
    pub file: &'static str,
    pub megabytes: u32,
    pub english_only: bool,
    pub note: &'static str,
}

const BASE: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

pub const MODELS: [Model; 4] = [
    Model { id: "tiny-en", label: "Tiny, English", file: "ggml-tiny.en-q5_1.bin", megabytes: 32, english_only: true, note: "Fastest. Fine for clear microphones, makes more mistakes." },
    Model { id: "base-en", label: "Base, English", file: "ggml-base.en-q5_1.bin", megabytes: 60, english_only: true, note: "A good start for the church PC." },
    Model { id: "base", label: "Base, many languages", file: "ggml-base-q5_1.bin", megabytes: 60, english_only: false, note: "Tagalog, Spanish and about 100 other languages." },
    Model { id: "small", label: "Small, many languages", file: "ggml-small-q5_1.bin", megabytes: 190, english_only: false, note: "More accurate, slower. Needs a few seconds per phrase on a Ryzen 3." },
];

pub fn find(id: &str) -> Option<&'static Model> {
    MODELS.iter().find(|m| m.id == id)
}

impl Model {
    pub fn url(&self) -> String {
        format!("{BASE}/{}", self.file)
    }
}

pub fn server_command(model: &str, port: u16) -> Vec<String> {
    vec!["-m".into(), model.into(), "--host".into(), "127.0.0.1".into(), "--port".into(), port.to_string(), "--inference-path".into(), "/v1/audio/transcriptions".into()]
}

pub fn local_port(url: &str) -> Option<u16> {
    let rest = url.split("://").nth(1)?;
    let host = rest.split('/').next()?;
    let (name, port) = host.rsplit_once(':')?;
    (name == "127.0.0.1" || name == "localhost").then(|| port.parse().ok()).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_have_unique_ids_and_files() {
        let mut ids: Vec<_> = MODELS.iter().map(|m| m.id).collect();
        ids.dedup();
        assert_eq!(ids.len(), MODELS.len());
        assert!(MODELS.iter().all(|m| m.file.ends_with(".bin") && m.url().starts_with("https://huggingface.co/")));
        assert_eq!(find("base-en").map(|m| m.megabytes), Some(60));
        assert!(find("huge").is_none());
    }

    #[test]
    fn a_local_server_is_started_only_for_a_local_address() {
        assert_eq!(local_port("http://127.0.0.1:8178/v1/audio/transcriptions"), Some(8178));
        assert_eq!(local_port("http://localhost:9000/x"), Some(9000));
        assert_eq!(local_port("https://api.openai.com/v1/audio/transcriptions"), None);
        assert_eq!(local_port("http://192.168.1.4:8178/x"), None);
    }

    #[test]
    fn the_server_listens_on_this_computer_only() {
        let args = server_command("model.bin", 8178);
        assert!(args.windows(2).any(|w| w == ["--host", "127.0.0.1"]) && args.contains(&"8178".to_string()));
    }
}
