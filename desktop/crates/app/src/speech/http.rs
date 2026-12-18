use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{anyhow, bail, Result};
use serde_json::Value;
use speech::settings::SpeechSettings;

fn client() -> Result<&'static reqwest::Client> {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    if let Some(client) = CLIENT.get() {
        return Ok(client);
    }
    let _ = rustls::crypto::ring::default_provider().install_default();
    let built = reqwest::Client::builder().connect_timeout(Duration::from_secs(5)).build()?;
    Ok(CLIENT.get_or_init(|| built))
}

fn host(url: &str) -> &str {
    url.split("://").nth(1).unwrap_or(url).split('/').next().unwrap_or(url)
}

pub async fn post(settings: &SpeechSettings, url: &str, key: &str, content_type: &str, body: Vec<u8>, wait: Duration) -> Result<Value> {
    settings.allowed(url).map_err(|e| anyhow!(e))?;
    let mut request = client()?.post(url).header("Content-Type", content_type).timeout(wait).body(body);
    if !key.trim().is_empty() {
        request = request.bearer_auth(key.trim());
    }
    let response = request.send().await.map_err(|e| {
        if e.is_connect() {
            anyhow!("Could not reach {}. Check that it is running and the address is right.", host(url))
        } else if e.is_timeout() {
            anyhow!("{} took too long to answer.", host(url))
        } else {
            anyhow!("Talking to {} failed: {e}", host(url))
        }
    })?;
    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    if !status.is_success() {
        let detail: String = text.chars().take(160).collect();
        bail!("{} answered {status}: {detail}", host(url));
    }
    serde_json::from_str(&text).map_err(|_| anyhow!("{} did not answer with JSON", host(url)))
}

pub async fn post_json(settings: &SpeechSettings, url: &str, key: &str, body: &Value, wait: Duration) -> Result<Value> {
    post(settings, url, key, "application/json", serde_json::to_vec(body)?, wait).await
}
