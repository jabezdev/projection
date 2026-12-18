use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{anyhow, bail, Result};
use futures_util::StreamExt;
use serde::Serialize;
use speech::models::{find, Model};
use tauri::Emitter;
use tokio::io::AsyncWriteExt;

use super::state::state;

pub const PROGRESS_EVENT: &str = "speech:download";
static BUSY: AtomicBool = AtomicBool::new(false);

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Progress {
    id: String,
    received: u64,
    total: u64,
    done: bool,
    error: Option<String>,
}

pub fn path(app: &tauri::AppHandle, model: &Model) -> std::path::PathBuf {
    state(app).models.join(model.file)
}

pub async fn fetch(app: tauri::AppHandle, id: String) -> Result<String> {
    let model = *find(&id).ok_or_else(|| anyhow!("Unknown speech model {id}"))?;
    if BUSY.swap(true, Ordering::AcqRel) {
        bail!("A model is already downloading.");
    }
    state(&app).download_stop.store(false, Ordering::Release);
    let result = run(&app, &model).await;
    BUSY.store(false, Ordering::Release);
    let (done, error) = match &result {
        Ok(_) => (true, None),
        Err(e) => (false, Some(e.to_string())),
    };
    let _ = app.emit_to("main", PROGRESS_EVENT, Progress { id, received: 0, total: 0, done, error });
    result
}

async fn run(app: &tauri::AppHandle, model: &Model) -> Result<String> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let target = path(app, model);
    std::fs::create_dir_all(&state(app).models)?;
    let part = target.with_extension("part");
    let response = reqwest::Client::builder().connect_timeout(std::time::Duration::from_secs(10)).build()?.get(model.url()).send().await.map_err(|e| anyhow!("The download could not start ({e}). Check the internet connection."))?;
    if !response.status().is_success() {
        bail!("The download site answered {}.", response.status());
    }
    let total = response.content_length().unwrap_or(0);
    let mut file = tokio::fs::File::create(&part).await?;
    let mut stream = response.bytes_stream();
    let mut received = 0u64;
    let mut reported = 0u64;
    while let Some(chunk) = stream.next().await {
        if state(app).download_stop.load(Ordering::Acquire) {
            drop(file);
            let _ = std::fs::remove_file(&part);
            bail!("The download was cancelled.");
        }
        let chunk = chunk.map_err(|e| anyhow!("The download was interrupted ({e}). Try again."))?;
        file.write_all(&chunk).await?;
        received += chunk.len() as u64;
        if received - reported > 512 * 1024 {
            reported = received;
            let _ = app.emit_to("main", PROGRESS_EVENT, Progress { id: model.id.into(), received, total, done: false, error: None });
        }
    }
    file.flush().await?;
    drop(file);
    if total > 0 && received != total {
        let _ = std::fs::remove_file(&part);
        bail!("The download ended early. Try again.");
    }
    std::fs::rename(&part, &target)?;
    Ok(target.to_string_lossy().into_owned())
}
