use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};

use crate::multipart::Form;
use crate::wav::wav_bytes;

pub fn is_local(url: &str) -> bool {
    let rest = url.split("://").nth(1).unwrap_or(url);
    let host = rest.split(['/', '?']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = if host.starts_with('[') { host.split(']').next().unwrap_or("").trim_start_matches('[') } else { host.split(':').next().unwrap_or(host) };
    match host.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private(),
        Ok(std::net::IpAddr::V6(ip)) => ip.is_loopback(),
        Err(_) => host == "localhost" || host.ends_with(".local"),
    }
}

pub struct Upload {
    pub content_type: String,
    pub body: Vec<u8>,
}

pub fn transcription_request(samples: &[f32], model: &str, language: &str, prompt: &str) -> Upload {
    let mut form = Form::new("----palto-speech-boundary").text("response_format", "json").text("temperature", "0");
    if !model.trim().is_empty() {
        form = form.text("model", model.trim());
    }
    let language = language.trim();
    if !language.is_empty() && language != "auto" {
        form = form.text("language", language);
    }
    if !prompt.trim().is_empty() {
        form = form.text("prompt", prompt.trim());
    }
    let form = form.file("file", "speech.wav", "audio/wav", &wav_bytes(samples));
    Upload { content_type: form.content_type(), body: form.finish() }
}

pub fn transcription_text(reply: &Value) -> Result<String> {
    reply.get("text").and_then(Value::as_str).map(|t| t.trim().to_string()).ok_or_else(|| anyhow!("The speech server answered without any text"))
}

pub fn chat_request(model: &str, system: &str, user: &str, json_reply: bool) -> Value {
    let mut body = json!({
        "model": model,
        "temperature": 0.2,
        "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}],
    });
    if json_reply {
        body["response_format"] = json!({"type": "json_object"});
    }
    body
}

pub fn chat_text(reply: &Value) -> Result<String> {
    let choice = reply.pointer("/choices/0").ok_or_else(|| anyhow!("The AI answered without a reply"))?;
    if choice.pointer("/finish_reason").and_then(Value::as_str) == Some("length") {
        bail!("The AI ran out of room and the reply was cut off");
    }
    choice.pointer("/message/content").and_then(Value::as_str).map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).ok_or_else(|| anyhow!("The AI answered with an empty reply"))
}

pub fn libre_request(lines: &[String], source: &str, target: &str, key: &str) -> Value {
    let q = if lines.len() == 1 { json!(lines[0]) } else { json!(lines) };
    let mut body = json!({"q": q, "source": if source.trim().is_empty() { "auto" } else { source.trim() }, "target": target.trim(), "format": "text"});
    if !key.trim().is_empty() {
        body["api_key"] = json!(key.trim());
    }
    body
}

pub fn libre_texts(reply: &Value, expected: usize) -> Result<Vec<String>> {
    if let Some(error) = reply.get("error").and_then(Value::as_str) {
        bail!("The translator said: {error}");
    }
    let found: Vec<String> = match reply.get("translatedText") {
        Some(Value::String(one)) => vec![one.clone()],
        Some(Value::Array(many)) => many.iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
        _ => bail!("The translator answered without a translation"),
    };
    if found.len() != expected {
        bail!("The translator returned {} lines for {expected}", found.len());
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_addresses_do_not_need_consent() {
        assert!(is_local("http://127.0.0.1:8178/v1/audio/transcriptions"));
        assert!(is_local("http://localhost:11434/v1/chat/completions"));
        assert!(is_local("http://[::1]:8080/x"));
        assert!(is_local("http://192.168.1.20:5000"));
        assert!(is_local("http://studio.local/x"));
        assert!(!is_local("https://api.openai.com/v1/chat/completions"));
        assert!(!is_local("https://localhost.evil.example/x"));
        assert!(!is_local("http://10.evil.example/x"));
        assert!(!is_local("http://127.0.0.1@evil.example/x"));
    }

    #[test]
    fn the_transcription_request_carries_the_wav_and_optional_fields() {
        let upload = transcription_request(&[0.0; 160], "base", "auto", "");
        let text = String::from_utf8_lossy(&upload.body).to_string();
        assert!(text.contains("name=\"model\"\r\n\r\nbase"));
        assert!(!text.contains("name=\"language\""));
        assert!(!text.contains("name=\"prompt\""));
        assert!(text.contains("filename=\"speech.wav\""));
        let tagged = transcription_request(&[0.0; 160], "", "en", "PALTO, Grace Church");
        let text = String::from_utf8_lossy(&tagged.body).to_string();
        assert!(!text.contains("name=\"model\""));
        assert!(text.contains("name=\"language\"\r\n\r\nen"));
        assert!(text.contains("PALTO, Grace Church"));
    }

    #[test]
    fn replies_are_read_or_explained() {
        assert_eq!(transcription_text(&json!({"text": " hello "})).unwrap(), "hello");
        assert!(transcription_text(&json!({})).is_err());
        let ok = json!({"choices": [{"finish_reason": "stop", "message": {"content": " hi "}}]});
        assert_eq!(chat_text(&ok).unwrap(), "hi");
        let cut = json!({"choices": [{"finish_reason": "length", "message": {"content": "{\"a\":"}}]});
        assert!(chat_text(&cut).unwrap_err().to_string().contains("cut off"));
        assert!(chat_text(&json!({"choices": []})).is_err());
        assert_eq!(libre_texts(&json!({"translatedText": "hola"}), 1).unwrap(), ["hola"]);
        assert_eq!(libre_texts(&json!({"translatedText": ["a", "b"]}), 2).unwrap(), ["a", "b"]);
        assert!(libre_texts(&json!({"translatedText": ["a"]}), 2).is_err());
        assert!(libre_texts(&json!({"error": "Invalid API key"}), 1).unwrap_err().to_string().contains("Invalid API key"));
    }

    #[test]
    fn requests_ask_for_json_only_when_needed() {
        assert!(chat_request("m", "s", "u", true).get("response_format").is_some());
        assert!(chat_request("m", "s", "u", false).get("response_format").is_none());
        assert_eq!(libre_request(&["hi".into()], "", "tl", "")["source"], "auto");
        assert_eq!(libre_request(&["hi".into()], "", "tl", "")["q"], "hi");
        assert_eq!(libre_request(&["a".into(), "b".into()], "", "tl", "")["q"], json!(["a", "b"]));
        assert!(libre_request(&["hi".into()], "en", "tl", "k").get("api_key").is_some());
    }
}
