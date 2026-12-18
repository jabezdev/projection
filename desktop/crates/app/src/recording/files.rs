use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use media_engine::read_wav_duration_ms;
use protocol::{RecordingConfig, RecordingEntry, RecordingMarker};

use crate::settings::{write_atomic, write_bytes_atomic};

pub const RECORDINGS_FOLDER: &str = "recordings";

pub fn recordings_dir(config: &RecordingConfig, data_dir: &Path) -> PathBuf {
    match config.folder.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(custom) => PathBuf::from(custom),
        None => data_dir.join(RECORDINGS_FOLDER),
    }
}

pub fn recording_filename(service_title: Option<&str>) -> String {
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

pub fn marker_paths(wav_path: &Path) -> (PathBuf, PathBuf) {
    (wav_path.with_extension("markers.txt"), wav_path.with_extension("markers.json"))
}

fn format_clock(ms: u64) -> String {
    let total = ms / 1000;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

pub fn write_markers(wav_path: &Path, markers: &[RecordingMarker]) -> anyhow::Result<()> {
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
