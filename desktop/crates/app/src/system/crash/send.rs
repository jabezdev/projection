use std::time::Duration;

use super::report::Report;

const COMPILED: Option<&str> = option_env!("PALTO_CRASH_URL");
const ENV: &str = "PALTO_CRASH_URL";
const TIMEOUT: Duration = Duration::from_secs(15);

pub fn address() -> Option<String> {
    std::env::var(ENV).ok().or_else(|| COMPILED.map(str::to_string)).map(|url| url.trim().to_string()).filter(|url| url.starts_with("https://"))
}

pub async fn post(url: &str, report: &Report) -> Result<(), String> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let client = reqwest::Client::builder().timeout(TIMEOUT).build().map_err(|e| e.to_string())?;
    let response = client.post(url).json(report).send().await.map_err(|e| format!("The report could not be sent: {e}"))?;
    if response.status().is_success() {
        Ok(())
    } else {
        Err(format!("The report address answered {}", response.status()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_secure_addresses_are_used() {
        std::env::set_var(ENV, "http://example.test/crash");
        assert_eq!(address(), None);
        std::env::set_var(ENV, " https://example.test/crash ");
        assert_eq!(address().as_deref(), Some("https://example.test/crash"));
        std::env::remove_var(ENV);
    }
}
