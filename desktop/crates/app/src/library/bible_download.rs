use std::time::Duration;

use bible::{BibleInfo, CatalogueEntry};
use futures_util::StreamExt;
use protocol::EngineCommand;
use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::{Emitter, Manager};

use crate::library::bibles::BibleStore;
use crate::AppState;

const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(45);
const MAX_BIBLE_BYTES: usize = 40 * 1024 * 1024;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogueItem {
    #[serde(flatten)]
    pub entry: CatalogueEntry,
    pub installed: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub id: String,
    pub received: usize,
    pub total: Option<u64>,
}

fn verify_sha256(bytes: &[u8], expected: &str) -> Result<(), String> {
    let digest = Sha256::digest(bytes);
    let actual: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    if actual.eq_ignore_ascii_case(expected.trim()) {
        Ok(())
    } else {
        Err(format!("Downloaded file checksum did not match (got {}, expected {})", &actual[..12], &expected.trim()[..expected.trim().len().min(12)]))
    }
}

#[tauri::command]
pub fn list_bible_catalogue(app: tauri::AppHandle) -> Vec<CatalogueItem> {
    let installed: Vec<String> = app.state::<BibleStore>().0.list().into_iter().map(|b| b.id).collect();
    bible::catalogue()
        .iter()
        .map(|entry| CatalogueItem { entry: entry.clone(), installed: installed.iter().any(|id| id == &entry.id) })
        .collect()
}

#[tauri::command]
pub async fn download_bible(app: tauri::AppHandle, id: String) -> Result<BibleInfo, String> {
    let entry = bible::catalogue_entry(&id).ok_or_else(|| format!("Unknown catalogue Bible {id}"))?;
    let client = reqwest::Client::builder()
        .timeout(DOWNLOAD_TIMEOUT)
        .user_agent(concat!("PALTO/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| format!("Could not start download client: {e}"))?;
    let response = client
        .get(&entry.url)
        .send()
        .await
        .map_err(|e| format!("Could not download {} (check your internet connection): {e}", entry.name))?;
    if !response.status().is_success() {
        return Err(format!("Server returned {} while downloading {}", response.status(), entry.name));
    }
    let total = response.content_length();
    let mut stream = response.bytes_stream();
    let mut bytes = Vec::with_capacity(total.unwrap_or(1_500_000).min(MAX_BIBLE_BYTES as u64) as usize);
    let mut last_emit = 0usize;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("Download interrupted for {}: {e}", entry.name))?;
        if bytes.len() + chunk.len() > MAX_BIBLE_BYTES {
            return Err("Downloaded Bible file is larger than 40 MB".into());
        }
        bytes.extend_from_slice(&chunk);
        if bytes.len().saturating_sub(last_emit) >= 65_536 {
            last_emit = bytes.len();
            let _ = app.emit("bible:download-progress", DownloadProgress { id: entry.id.clone(), received: bytes.len(), total });
        }
    }
    let _ = app.emit("bible:download-progress", DownloadProgress { id: entry.id.clone(), received: bytes.len(), total });
    if let Some(expected) = entry.sha256.as_deref() {
        verify_sha256(&bytes, expected)?;
    }

    let bibles = app.state::<BibleStore>().0.clone();
    let entry_owned = entry.clone();
    let info = tauri::async_runtime::spawn_blocking(move || {
        let mut parsed = bible::import_bytes(&bytes, &entry_owned.name).map_err(|e| format!("{e:#}"))?;
        parsed.info.name = entry_owned.name.clone();
        parsed.info.abbreviation = entry_owned.abbreviation.clone();
        parsed.info.language = entry_owned.language.clone();
        parsed.info.versification = entry_owned.versification;
        parsed.info.license = Some(entry_owned.license.clone());
        parsed.info.copyright = Some(entry_owned.copyright.clone());
        parsed.info.licensed = false;
        bibles.install(parsed, Some(&entry_owned.id)).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| e.to_string())??;

    app.state::<AppState>().send(EngineCommand::RefreshService)?;
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_verification_accepts_matching_digest_and_rejects_mismatch() {
        let data = b"In the beginning";
        let expected = "38297312c8225c92b0290e4a520266041761529f85b4739a3290e68f3df6962a";
        let actual: String = Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect();
        assert!(verify_sha256(data, &actual).is_ok());
        assert!(verify_sha256(data, expected).is_err());
    }
}
