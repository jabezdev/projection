use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use serde_json::Value;

const TIMEOUT: Duration = Duration::from_secs(15);
const LIMIT: usize = 2 * 1024 * 1024;
pub const PCO_BASE: &str = "https://api.planningcenteronline.com/services/v2";

fn client() -> Result<reqwest::Client> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    Ok(reqwest::Client::builder().connect_timeout(Duration::from_secs(8)).timeout(TIMEOUT).user_agent("PALTO").build()?)
}

pub fn allowed(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://localhost") || lower.starts_with("http://127.0.0.1")
}

async fn read(request: reqwest::RequestBuilder) -> Result<String> {
    let response = request.send().await.context("Could not reach the server. Check the internet connection and try again.")?;
    let status = response.status();
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        bail!("The server refused the sign-in. Check the access details in Settings, Planning.");
    }
    if !status.is_success() {
        bail!("The server answered {status}.");
    }
    if response.content_length().is_some_and(|n| n as usize > LIMIT) {
        bail!("The answer was too large to read.");
    }
    let text = response.text().await.context("The answer could not be read")?;
    if text.len() > LIMIT {
        bail!("The answer was too large to read.");
    }
    Ok(text)
}

pub async fn pco(path: &str, app_id: &str, secret: &str) -> Result<Value> {
    let text = read(client()?.get(format!("{PCO_BASE}{path}")).basic_auth(app_id, Some(secret))).await?;
    serde_json::from_str(&text).map_err(|e| anyhow!("Planning Center sent something unexpected: {e}"))
}

pub async fn url(address: &str, token: Option<&str>) -> Result<String> {
    if !allowed(address) {
        bail!("Use an address that starts with https://");
    }
    let request = client()?.get(address.trim());
    read(match token.filter(|t| !t.trim().is_empty()) {
        Some(token) => request.bearer_auth(token.trim()),
        None => request,
    })
    .await
}
