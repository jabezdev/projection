use std::sync::atomic::AtomicBool;

use super::*;

fn make_clip(dir: &std::path::Path, size: &str, rate: u32) -> Option<std::path::PathBuf> {
    let exe = runner::ffmpeg_exe()?;
    let path = dir.join("heavy.mkv");
    let source = format!("testsrc2=size={size}:rate={rate}:duration=2");
    let ok = std::process::Command::new(exe)
        .args(["-nostdin", "-v", "error", "-y", "-f", "lavfi", "-i", &source, "-f", "lavfi", "-i", "sine=frequency=440:duration=2", "-c:v", "mpeg4", "-q:v", "3", "-c:a", "aac", "-shortest"])
        .arg(&path)
        .status()
        .ok()?
        .success();
    ok.then_some(path)
}

#[test]
fn a_heavy_clip_becomes_a_1080p30_copy_and_a_trim_keeps_the_codec() {
    let dir = std::env::temp_dir().join(format!("palto-convert-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let Some(input) = make_clip(&dir, "2560x1440", 60) else { return };
    let exe = runner::ffmpeg_exe().unwrap();
    let probe = media_engine::probe(input.to_str().unwrap()).unwrap();
    assert!(plan::heavy_reasons(&probe).len() >= 2);
    let Some(encoding) = plan::choose_encoding(&probe, media_engine::has_encoder) else { return };
    let output = names::unique_copy(&dir, &input, "lighter", encoding.extension);
    let args = plan::lighter_args(&probe, &encoding, input.to_str().unwrap(), output.to_str().unwrap());
    let seen = std::sync::Mutex::new(0.0f64);
    let outcome = runner::run(&exe, &args, probe.duration_ms.unwrap() * 1000, &AtomicBool::new(false), |p| *seen.lock().unwrap() = p).unwrap();
    assert!(matches!(outcome, runner::Outcome::Finished));
    assert!(*seen.lock().unwrap() > 0.5, "progress was reported");
    let light = media_engine::probe(output.to_str().unwrap()).unwrap();
    assert_eq!((light.width, light.height), (1920, 1080));
    assert!((light.fps - 30.0).abs() < 0.5, "{}", light.fps);
    assert!(light.audio_codec.is_some());
    assert!(plan::heavy_reasons(&light).is_empty());

    let trimmed = names::unique_copy(&dir, &input, "trimmed", "mkv");
    let args = plan::trim_args(input.to_str().unwrap(), trimmed.to_str().unwrap(), 500, 1500);
    runner::run(&exe, &args, 1_000_000, &AtomicBool::new(false), |_| {}).unwrap();
    let cut = media_engine::probe(trimmed.to_str().unwrap()).unwrap();
    assert_eq!(cut.video_codec, probe.video_codec);
    assert!((800..=1300).contains(&cut.duration_ms.unwrap()), "{:?}", cut.duration_ms);

    let sound = names::unique_copy(&dir, &input, "audio", "m4a");
    let args = plan::extract_audio_args(input.to_str().unwrap(), sound.to_str().unwrap());
    runner::run(&exe, &args, probe.duration_ms.unwrap() * 1000, &AtomicBool::new(false), |_| {}).unwrap();
    let extracted = media_engine::probe(sound.to_str().unwrap()).unwrap();
    assert!(extracted.video_codec.is_none());
    assert!(extracted.audio_codec.is_some());
    std::fs::remove_dir_all(dir).unwrap();
}
