use tauri::Manager;

use protocol::model::MediaKind;

use crate::media_tools::{jobs, names, plan, rotate, runner};
use crate::AppState;

use super::*;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    duration_ms: Option<u64>,
    width: u32,
    height: u32,
    fps: f64,
    video_codec: Option<String>,
    audio_codec: Option<String>,
    alpha: bool,
    bitrate_kbps: Option<u64>,
    size_bytes: u64,
    heavy: Vec<String>,
    can_convert: bool,
    can_extract_audio: bool,
}

fn library_media(app: &tauri::AppHandle, id: &str) -> Result<(protocol::model::MediaFile, String), String> {
    let state = app.state::<AppState>();
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let media = db.media_file(id).map_err(|e| e.to_string())?.ok_or_else(|| "This file is no longer in the library.".to_string())?;
    let path = media.path.clone().filter(|p| std::path::Path::new(p).is_file()).ok_or_else(|| "This file is missing. Find it again from Missing files first.".to_string())?;
    Ok((media, path))
}

#[tauri::command]
pub async fn media_info(app: tauri::AppHandle, id: String) -> Result<MediaInfo, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (media, path) = library_media(&app, &id)?;
        let size_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        if media.kind == MediaKind::Image {
            let (width, height) = image::image_dimensions(&path).unwrap_or((0, 0));
            return Ok(MediaInfo {
                duration_ms: None,
                width,
                height,
                fps: 0.0,
                video_codec: None,
                audio_codec: None,
                alpha: false,
                bitrate_kbps: None,
                size_bytes,
                heavy: Vec::new(),
                can_convert: false,
                can_extract_audio: false,
            });
        }
        let probe = media_engine::probe(&path).map_err(|e| format!("Reading {path}: {e:#}"))?;
        let has_ffmpeg = runner::ffmpeg_exe().is_some();
        let can_convert = has_ffmpeg && plan::choose_encoding(&probe, media_engine::has_encoder).is_some();
        let can_extract_audio = has_ffmpeg && probe.video_codec.is_some() && probe.audio_codec.is_some();
        Ok(MediaInfo {
            heavy: plan::heavy_reasons(&probe),
            can_convert,
            can_extract_audio,
            size_bytes,
            duration_ms: probe.duration_ms,
            width: probe.width,
            height: probe.height,
            fps: probe.fps,
            video_codec: probe.video_codec,
            audio_codec: probe.audio_codec,
            alpha: probe.alpha,
            bitrate_kbps: probe.bitrate_kbps,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

struct JobPlan {
    args: Vec<String>,
    output: std::path::PathBuf,
    partial: std::path::PathBuf,
    total_us: u64,
    title: String,
    kind: MediaKind,
}

fn plan_job(app: &tauri::AppHandle, id: &str, trim: Option<(u64, u64)>) -> Result<JobPlan, String> {
    let (media, path) = library_media(app, id)?;
    let probe = media_engine::probe(&path).map_err(|e| format!("Reading {path}: {e:#}"))?;
    let source = std::path::Path::new(&path);
    let folder = app.state::<DataDir>().0.join(crate::library::MEDIA_FOLDER);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let (suffix, extension, total_ms) = match trim {
        Some((start, end)) => {
            if end <= start {
                return Err("Choose an end that is after the start.".into());
            }
            ("trimmed", source.extension().and_then(|e| e.to_str()).unwrap_or("mp4").to_string(), end - start)
        }
        None => {
            let encoding = plan::choose_encoding(&probe, media_engine::has_encoder).ok_or("This computer's FFmpeg has no encoder that can make a lighter copy of this file.")?;
            ("lighter", encoding.extension.to_string(), probe.duration_ms.unwrap_or(0))
        }
    };
    let output = names::unique_copy(&folder, source, suffix, &extension);
    let partial = names::partial_of(&output);
    let (input, out) = (path.as_str(), partial.to_string_lossy().into_owned());
    let args = match trim {
        Some((start, end)) => plan::trim_args(input, &out, start, end),
        None => {
            let encoding = plan::choose_encoding(&probe, media_engine::has_encoder).ok_or("No encoder is available.")?;
            plan::lighter_args(&probe, &encoding, input, &out)
        }
    };
    Ok(JobPlan { args, output, partial, total_us: total_ms * 1000, title: format!("{} ({suffix})", media.title), kind: media.kind })
}

#[tauri::command]
pub async fn start_media_job(app: tauri::AppHandle, id: String, start_ms: Option<u64>, end_ms: Option<u64>) -> Result<(), String> {
    let exe = runner::ffmpeg_exe().ok_or("FFmpeg is missing from this copy of PALTO, so files cannot be converted. Reinstall PALTO to restore it.")?;
    let trim = start_ms.zip(end_ms);
    let job = {
        let app = app.clone();
        tauri::async_runtime::spawn_blocking(move || plan_job(&app, &id, trim)).await.map_err(|e| e.to_string())??
    };
    let label = format!("{} {}", if trim.is_some() { "Trimming" } else { "Making a lighter copy of" }, job.title);
    let cancel = jobs::begin(label)?;
    std::thread::spawn(move || {
        let JobPlan { args, output, partial, total_us, title, kind } = job;
        let result = match runner::run(&exe, &args, total_us, &cancel, jobs::progress) {
            Ok(runner::Outcome::Finished) => finish_copy(&app, &partial, &output, title, kind).map(Some),
            Ok(runner::Outcome::Cancelled) => Ok(None),
            Err(e) => Err(e),
        };
        let _ = std::fs::remove_file(&partial);
        jobs::finish(result);
    });
    Ok(())
}

fn finish_copy(app: &tauri::AppHandle, partial: &std::path::Path, output: &std::path::Path, title: String, kind: MediaKind) -> Result<String, String> {
    std::fs::rename(partial, output).map_err(|e| format!("Saving the new file: {e}"))?;
    let path = output.to_string_lossy().into_owned();
    app.asset_protocol_scope().allow_file(&path).map_err(|e| e.to_string())?;
    add_media(app, title, kind, path).map(|media| media.id)
}

#[tauri::command]
pub fn media_job_status() -> jobs::JobStatus {
    jobs::status()
}

#[tauri::command]
pub fn cancel_media_job() {
    jobs::cancel();
}

#[tauri::command]
pub async fn extract_audio(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let exe = runner::ffmpeg_exe().ok_or("FFmpeg is missing from this copy of PALTO, so audio cannot be extracted. Reinstall PALTO to restore it.")?;
    let job = {
        let app = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let (media, path) = library_media(&app, &id)?;
            let probe = media_engine::probe(&path).map_err(|e| format!("Reading {path}: {e:#}"))?;
            if probe.audio_codec.is_none() {
                return Err("This video has no sound track.".into());
            }
            let source = std::path::Path::new(&path);
            let folder = app.state::<DataDir>().0.join(crate::library::MEDIA_FOLDER);
            std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            let output = names::unique_copy(&folder, source, "audio", "m4a");
            let partial = names::partial_of(&output);
            let args = plan::extract_audio_args(&path, &partial.to_string_lossy());
            Ok::<_, String>(JobPlan {
                args,
                output,
                partial,
                total_us: probe.duration_ms.unwrap_or(0) * 1000,
                title: format!("{} (audio)", media.title),
                kind: MediaKind::Audio,
            })
        })
        .await
        .map_err(|e| e.to_string())??
    };
    let cancel = jobs::begin(format!("Extracting audio from {}", job.title))?;
    std::thread::spawn(move || {
        let JobPlan { args, output, partial, total_us, title, kind } = job;
        let result = match runner::run(&exe, &args, total_us, &cancel, jobs::progress) {
            Ok(runner::Outcome::Finished) => finish_copy(&app, &partial, &output, title, kind).map(Some),
            Ok(runner::Outcome::Cancelled) => Ok(None),
            Err(e) => Err(e),
        };
        let _ = std::fs::remove_file(&partial);
        jobs::finish(result);
    });
    Ok(())
}

#[tauri::command]
pub async fn rotate_image(app: tauri::AppHandle, id: String, quarter_turns: i32) -> Result<protocol::model::MediaFile, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (media, path) = library_media(&app, &id)?;
        let source = std::path::Path::new(&path);
        let folder = app.state::<DataDir>().0.join(crate::library::MEDIA_FOLDER);
        let extension = if source.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg")) { "jpg" } else { "png" };
        let target = names::unique_copy(&folder, source, "rotated", extension);
        rotate::rotate_file(source, &target, quarter_turns)?;
        let path = target.to_string_lossy().into_owned();
        app.asset_protocol_scope().allow_file(&path).map_err(|e| e.to_string())?;
        add_media(&app, format!("{} (rotated)", media.title), MediaKind::Image, path)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn crop_image(app: tauri::AppHandle, id: String, x: f64, y: f64, width: f64, height: f64) -> Result<protocol::model::MediaFile, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (media, path) = library_media(&app, &id)?;
        let source = std::path::Path::new(&path);
        let folder = app.state::<DataDir>().0.join(crate::library::MEDIA_FOLDER);
        let extension = if source.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg")) { "jpg" } else { "png" };
        let target = names::unique_copy(&folder, source, "cropped", extension);
        rotate::crop_file(source, &target, x, y, width, height)?;
        let path = target.to_string_lossy().into_owned();
        app.asset_protocol_scope().allow_file(&path).map_err(|e| e.to_string())?;
        add_media(&app, format!("{} (cropped)", media.title), MediaKind::Image, path)
    })
    .await
    .map_err(|e| e.to_string())?
}
