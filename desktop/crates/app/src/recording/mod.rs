mod files;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use media_engine::{AudioRecorder, SampleRing, INTERNAL_FORMAT};
use protocol::{RecordingConfig, RecordingEntry, RecordingMarker, RecordingSource, RecordingStatus};
use tauri_plugin_dialog::DialogExt;

use crate::commands::{reveal, DataDir};
use crate::output::media::NativeMedia;
use crate::settings::ConfigStore;
use crate::AppState;

use files::{delete_recording_in, list_recordings_in, recording_filename, recordings_dir, write_markers, RECORDINGS_FOLDER};

struct ActiveRecording {
    recorder: AudioRecorder,
    path: PathBuf,
    is_program: bool,
    auto_markers: bool,
    markers: Vec<RecordingMarker>,
    last_item_id: Option<String>,
}

#[derive(Default)]
pub struct RecorderState {
    active: Mutex<Option<ActiveRecording>>,
}

impl RecorderState {
    pub fn start(
        &self,
        config: &RecordingConfig,
        media: &NativeMedia,
        data_dir: &Path,
        service_title: Option<&str>,
    ) -> Result<RecordingStatus, String> {
        let mut guard = self.active.lock().map_err(|e| e.to_string())?;
        if guard.is_some() {
            return Err("A recording is already running.".into());
        }
        let dir = recordings_dir(config, data_dir);
        std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create recordings folder: {e}"))?;
        let path = dir.join(recording_filename(service_title));
        let (recorder, is_program) = match &config.source {
            RecordingSource::Input { device } => {
                let rec = AudioRecorder::start_input(device.as_deref(), &path)
                    .map_err(|e| format!("Could not start audio input recording: {e:#}"))?;
                (rec, false)
            }
            RecordingSource::Program => {
                let rate = INTERNAL_FORMAT.rate;
                let channels = INTERNAL_FORMAT.channels;
                let ring = Arc::new(SampleRing::new((rate as usize) * usize::from(channels) * 2));
                let rec = AudioRecorder::start_program(ring.clone(), rate, channels, &path)
                    .map_err(|e| format!("Could not start program recording: {e:#}"))?;
                media.set_program_tap(Some(ring));
                (rec, true)
            }
        };
        let active = ActiveRecording {
            recorder,
            path,
            is_program,
            auto_markers: config.auto_markers,
            markers: Vec::new(),
            last_item_id: None,
        };
        let status = build_status(&active);
        *guard = Some(active);
        Ok(status)
    }

    pub fn set_paused(&self, paused: bool) -> Result<RecordingStatus, String> {
        let guard = self.active.lock().map_err(|e| e.to_string())?;
        let active = guard.as_ref().ok_or_else(|| "No recording is running.".to_string())?;
        active.recorder.set_paused(paused);
        Ok(build_status(active))
    }

    pub fn add_marker(&self, label: String, kind: &str) -> Result<RecordingStatus, String> {
        let mut guard = self.active.lock().map_err(|e| e.to_string())?;
        let active = guard.as_mut().ok_or_else(|| "No recording is running.".to_string())?;
        let trimmed = label.trim();
        let text = if trimmed.is_empty() {
            format!("Marker {}", active.markers.len() + 1)
        } else {
            trimmed.to_string()
        };
        active.markers.push(RecordingMarker {
            at_ms: active.recorder.elapsed_ms(),
            label: text,
            kind: kind.to_string(),
        });
        let _ = write_markers(&active.path, &active.markers);
        Ok(build_status(active))
    }

    pub fn record_program_item(&self, item_id: &str, label: &str) {
        let Ok(mut guard) = self.active.lock() else { return };
        let Some(active) = guard.as_mut() else { return };
        if !active.auto_markers || active.recorder.is_paused() || active.last_item_id.as_deref() == Some(item_id) {
            return;
        }
        active.last_item_id = Some(item_id.to_string());
        let label = label.trim();
        if label.is_empty() {
            return;
        }
        active.markers.push(RecordingMarker {
            at_ms: active.recorder.elapsed_ms(),
            label: label.to_string(),
            kind: "item".into(),
        });
        let _ = write_markers(&active.path, &active.markers);
    }

    pub fn stop(&self, media: &NativeMedia) -> Result<RecordingStatus, String> {
        let taken = self.active.lock().map_err(|e| e.to_string())?.take();
        let Some(active) = taken else {
            return Ok(RecordingStatus::default());
        };
        if active.is_program {
            media.set_program_tap(None);
        }
        let elapsed_ms = active.recorder.elapsed_ms();
        let source_label = active.recorder.source_label().to_string();
        let error = active.recorder.error();
        let bytes_written = active.recorder.stop();
        if !active.markers.is_empty() {
            let _ = write_markers(&active.path, &active.markers);
        }
        Ok(RecordingStatus {
            active: false,
            paused: false,
            elapsed_ms,
            bytes_written,
            level: 0.0,
            file_path: Some(active.path.to_string_lossy().into_owned()),
            source_label,
            markers: active.markers,
            error,
        })
    }

    pub fn status(&self) -> RecordingStatus {
        let Ok(guard) = self.active.lock() else { return RecordingStatus::default() };
        match guard.as_ref() {
            Some(active) => build_status(active),
            None => RecordingStatus::default(),
        }
    }
}

fn build_status(active: &ActiveRecording) -> RecordingStatus {
    RecordingStatus {
        active: true,
        paused: active.recorder.is_paused(),
        elapsed_ms: active.recorder.elapsed_ms(),
        bytes_written: active.recorder.bytes_written(),
        level: active.recorder.take_level(),
        file_path: Some(active.path.to_string_lossy().into_owned()),
        source_label: active.recorder.source_label().to_string(),
        markers: active.markers.clone(),
        error: active.recorder.error(),
    }
}

#[tauri::command]
pub fn get_recording_config(config: tauri::State<ConfigStore>, data: tauri::State<DataDir>) -> RecordingConfig {
    let mut rec = config.get().recording;
    if rec.folder.as_deref().is_none_or(|s| s.trim().is_empty()) {
        rec.folder = Some(data.0.join(RECORDINGS_FOLDER).to_string_lossy().into_owned());
    }
    rec
}

#[tauri::command]
pub fn set_recording_config(config: tauri::State<ConfigStore>, recording: RecordingConfig) -> Result<RecordingConfig, String> {
    config.update(|c| c.recording = recording.clone())?;
    Ok(recording)
}

#[tauri::command]
pub fn get_recording_status(recorder: tauri::State<Arc<RecorderState>>) -> RecordingStatus {
    recorder.status()
}

#[tauri::command]
pub fn start_recording(
    config: tauri::State<ConfigStore>,
    media: tauri::State<Arc<NativeMedia>>,
    data: tauri::State<DataDir>,
    app_state: tauri::State<AppState>,
    recorder: tauri::State<Arc<RecorderState>>,
) -> Result<RecordingStatus, String> {
    let rec_cfg = config.get().recording;
    let title = app_state
        .snapshot
        .read()
        .ok()
        .and_then(|s| s.service.as_ref().map(|svc| svc.service.title.clone()));
    recorder.start(&rec_cfg, &media, &data.0, title.as_deref())
}

#[tauri::command]
pub fn set_recording_paused(recorder: tauri::State<Arc<RecorderState>>, paused: bool) -> Result<RecordingStatus, String> {
    recorder.set_paused(paused)
}

#[tauri::command]
pub fn add_recording_marker(recorder: tauri::State<Arc<RecorderState>>, label: String) -> Result<RecordingStatus, String> {
    recorder.add_marker(label, "manual")
}

#[tauri::command]
pub fn stop_recording(media: tauri::State<Arc<NativeMedia>>, recorder: tauri::State<Arc<RecorderState>>) -> Result<RecordingStatus, String> {
    recorder.stop(&media)
}

#[tauri::command]
pub fn list_recordings(config: tauri::State<ConfigStore>, data: tauri::State<DataDir>) -> Vec<RecordingEntry> {
    let dir = recordings_dir(&config.get().recording, &data.0);
    list_recordings_in(&dir)
}

#[tauri::command]
pub fn delete_recording(config: tauri::State<ConfigStore>, data: tauri::State<DataDir>, file_name: String) -> Result<(), String> {
    let dir = recordings_dir(&config.get().recording, &data.0);
    delete_recording_in(&dir, &file_name)
}

#[tauri::command]
pub fn open_recordings_folder(config: tauri::State<ConfigStore>, data: tauri::State<DataDir>) -> Result<(), String> {
    let dir = recordings_dir(&config.get().recording, &data.0);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    reveal(&dir)
}

#[tauri::command]
pub async fn choose_recordings_folder(app: tauri::AppHandle, config: tauri::State<'_, ConfigStore>) -> Result<Option<String>, String> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().set_title("Choose recordings folder").pick_folder(move |folder| {
        let _ = tx.send(folder);
    });
    let Some(folder) = rx.await.map_err(|e| e.to_string())? else { return Ok(None) };
    let path = folder.into_path().map_err(|e| e.to_string())?;
    let text = path.to_string_lossy().into_owned();
    config.update(|c| c.recording.folder = Some(text.clone()))?;
    Ok(Some(text))
}
