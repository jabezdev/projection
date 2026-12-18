use std::time::Duration;

use anyhow::{anyhow, bail, Result};
use speech::api::{chat_request, chat_text, libre_request, libre_texts};
use speech::design::{parse_design, system_prompt as design_prompt, Design};
use speech::plan::{parse_reply, system_prompt, user_prompt, Plan};
use speech::settings::SpeechSettings;
use speech::translate::{caption_prompt, lyrics_prompt, numbered, parse_numbered};

use super::http;

const CHAT_WAIT: Duration = Duration::from_secs(60);
const TRANSLATE_BATCH: usize = 100;

pub async fn chat(settings: &SpeechSettings, system: &str, user: &str, json_reply: bool) -> Result<String> {
    if settings.ai_url.trim().is_empty() || settings.ai_model.trim().is_empty() {
        bail!("No AI model is set up. Add one in Settings, Speech and AI (Ollama or LM Studio on this computer work offline).");
    }
    let body = chat_request(settings.ai_model.trim(), system, user, json_reply);
    let reply = http::post_json(settings, settings.ai_url.trim(), &settings.ai_key, &body, CHAT_WAIT).await?;
    chat_text(&reply)
}

pub async fn assist(settings: &SpeechSettings, request: &str, active: Option<&str>, titles: &[String]) -> Result<Plan> {
    parse_reply(&chat(settings, &system_prompt(), &user_prompt(request, active, titles), true).await?)
}

pub async fn design(settings: &SpeechSettings, request: &str) -> Result<Design> {
    parse_design(&chat(settings, &design_prompt(), request.trim(), true).await?)
}

async fn libre(settings: &SpeechSettings, lines: &[String], language: &str) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for batch in lines.chunks(TRANSLATE_BATCH) {
        let body = libre_request(batch, &settings.language, language, &settings.translate_key);
        let reply = http::post_json(settings, settings.translate_url.trim(), &settings.translate_key, &body, CHAT_WAIT).await?;
        out.extend(libre_texts(&reply, batch.len())?);
    }
    Ok(out)
}

pub async fn translate_lines(settings: &SpeechSettings, lines: &[String], language: &str) -> Result<Vec<String>> {
    if language.trim().is_empty() {
        bail!("Choose the language to translate into.");
    }
    if !settings.translate_url.trim().is_empty() {
        return libre(settings, lines, language).await;
    }
    let reply = chat(settings, &lyrics_prompt(language), &numbered(lines), false).await?;
    parse_numbered(&reply, lines.len())
}

pub async fn translate_caption(settings: &SpeechSettings, text: &str) -> Result<String> {
    let language = settings.translate_to.trim();
    if !settings.translate_url.trim().is_empty() {
        return libre(settings, &[text.to_string()], language).await?.into_iter().next().ok_or_else(|| anyhow!("The translator answered with nothing"));
    }
    chat(settings, &caption_prompt(language), text, false).await
}

