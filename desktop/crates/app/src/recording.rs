use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;

use media_engine::{read_wav_duration_ms, AudioRecorder, SampleRing, INTERNAL_FORMAT};
use protocol::{RecordingConfig, RecordingEntry, RecordingMarker, RecordingSource, RecordingStatus};
use tauri_plugin_dialog::DialogExt;

use crate::commands::{reveal, DataDir};
use crate::output::media::NativeMedia;
use crate::settings::{write_atomic, write_bytes_atomic, ConfigStore};
use crate::AppState;

pub const RECORDINGS_FOLDER: &str = "recordings";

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
        let filename = recording_filename(service_title);
        let path = dir.join(filename);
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
        let marker = RecordingMarker {
            at_ms: active.recorder.elapsed_ms(),
            label: text,
            kind: kind.to_string(),
        };
        active.markers.push(marker);
        let _ = write_markers(&active.path, &active.markers);
        Ok(build_status(active))
    }

    pub fn record_program_item(&self, item_id: &str, label: &str) {
        let Ok(mut guard) = self.active.lock() else { return };
        let Some(active) = guard.as_mut() else { return };
        if !active.auto_markers || active.recorder.is_paused() {
            return;
        }
        if active.last_item_id.as_deref() == Some(item_id) {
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

pub fn recordings_dir(config: &RecordingConfig, data_dir: &Path) -> PathBuf {
    match config.folder.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(custom) => PathBuf::from(custom),
        None => data_dir.join(RECORDINGS_FOLDER),
    }
}

fn recording_filename(service_title: Option<&str>) -> String {
    let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S");
    let suffix = service_title
        .map(sanitize_name)
        .filter(|s| !s.is_empty())
        .map(|s| format!("_{s}"))
        .unwrap_or_default();
    format!("{stamp}{suffix}.wav")
}

fn sanitize_name(raw: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('_');
            last_dash = true;
        }
        if out.len() >= 40 {
            break;
        }
    }
    out.trim_end_matches('_').to_string()
}

fn marker_paths(wav_path: &Path) -> (PathBuf, PathBuf) {
    (wav_path.with_extension("markers.txt"), wav_path.with_extension("markers.json"))
}

fn format_clock(ms: u64) -> String {
    let total = ms / 1000;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

fn write_markers(wav_path: &Path, markers: &[RecordingMarker]) -> anyhow::Result<()> {
    let (txt_path, json_path) = marker_paths(wav_path);
    let mut text = String::new();
    for m in markers {
        text.push_str(&format!("{}  {}\n", format_clock(m.at_ms), m.label));
    }
    write_bytes_atomic(&txt_path, text.as_bytes())?;
    write_atomic(&json_path, &markers)?;
    Ok(())
}

pub fn list_recordings_in(dir: &Path) -> Vec<RecordingEntry> {
    let mut entries = Vec::new();
    let Ok(read_dir) = std::fs::read_dir(dir) else { return entries };
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()).is_none_or(|e| !e.eq_ignore_ascii_case("wav")) {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        if !meta.is_file() {
            continue;
        }
        let file_name = entry.file_name().to_string_lossy().into_owned();
        let modified_ms = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        let (_, json_path) = marker_paths(&path);
        let markers: Vec<RecordingMarker> = std::fs::read(&json_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        entries.push(RecordingEntry {
            file_name,
            path: path.to_string_lossy().into_owned(),
            bytes: meta.len(),
            duration_ms: read_wav_duration_ms(&path).unwrap_or(0),
            modified_ms,
            markers,
        });
    }
    entries.sort_by_key(|e| std::cmp::Reverse(e.modified_ms));
    entries
}

pub fn delete_recording_in(dir: &Path, file_name: &str) -> Result<(), String> {
    if file_name.is_empty() || file_name.contains('/') || file_name.contains('\\') || file_name.contains("..") || !file_name.ends_with(".wav") {
        return Err("Invalid recording file name.".into());
    }
    let path = dir.join(file_name);
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("Could not delete recording: {e}"))?;
    }
    let (txt_path, json_path) = marker_paths(&path);
    let _ = std::fs::remove_file(txt_path);
    let _ = std::fs::remove_file(json_path);
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_and_marker_sidecars_round_trip_and_delete_cleanly() {
        assert_eq!(sanitize_name("Sunday Service (10 AM)!"), "Sunday_Service_10_AM");
        let dir = std::env::temp_dir().join(format!("palto-rec-store-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let wav = dir.join("2026-12-18_10-00-00_Sunday.wav");
        let mut writer = media_engine::CrashSafeWavWriter::create(&wav, 48_000, 2).unwrap();
        writer.write_f32(&vec![0.1; 48_000]).unwrap();
        writer.finalize().unwrap();
        let markers = vec![
            RecordingMarker { at_ms: 0, label: "Welcome".into(), kind: "item".into() },
            RecordingMarker { at_ms: 65_000, label: "Sermon start".into(), kind: "manual".into() },
        ];
        write_markers(&wav, &markers).unwrap();

        let listed = list_recordings_in(&dir);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].duration_ms, 500);
        assert_eq!(listed[0].markers, markers);
        let txt = std::fs::read_to_string(wav.with_extension("markers.txt")).unwrap();
        assert!(txt.contains("00:01:05  Sermon start"));

        assert!(delete_recording_in(&dir, "../escape.wav").is_err());
        delete_recording_in(&dir, "2026-12-18_10-00-00_Sunday.wav").unwrap();
        assert!(list_recordings_in(&dir).is_empty());
        assert!(!wav.with_extension("markers.txt").exists());
        assert!(!wav.with_extension("markers.json").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
