use super::*;

fn probe(width: u32, height: u32, fps: f64, kbps: u64, alpha: bool) -> Probe {
    Probe { duration_ms: Some(60_000), width, height, fps, video_codec: Some("hevc".into()), audio_codec: Some("aac".into()), alpha, bitrate_kbps: Some(kbps) }
}

fn has(names: &'static [&'static str]) -> impl Fn(&str) -> bool {
    move |name| names.contains(&name)
}

#[test]
fn a_1080p30_video_is_not_heavy_and_a_4k60_one_is() {
    assert!(heavy_reasons(&probe(1920, 1080, 30.0, 8000, false)).is_empty());
    assert_eq!(heavy_reasons(&probe(3840, 2160, 60.0, 40_000, false)).len(), 3);
    assert_eq!(heavy_reasons(&probe(1920, 1080, 59.94, 9000, false)).len(), 1);
}

#[test]
fn audio_files_are_never_heavy() {
    let mut audio = probe(0, 0, 0.0, 320, false);
    audio.video_codec = None;
    assert!(heavy_reasons(&audio).is_empty());
}

#[test]
fn encoders_are_chosen_for_decoding_ease_then_availability() {
    let plain = probe(3840, 2160, 60.0, 30_000, false);
    assert_eq!(choose_encoding(&plain, has(&["libopenh264", "libx264", "libvpx-vp9"])).unwrap().video, "libopenh264");
    assert_eq!(choose_encoding(&plain, has(&["libx264", "libvpx-vp9"])).unwrap().video, "libx264");
    assert_eq!(choose_encoding(&plain, has(&["libvpx-vp9"])), Some(Encoding { video: "libvpx-vp9", extension: "webm" }));
    assert_eq!(choose_encoding(&plain, has(&[])), None);
    let clear = probe(1920, 1080, 30.0, 9000, true);
    assert_eq!(choose_encoding(&clear, has(&["libopenh264", "libvpx-vp9"])).unwrap().extension, "webm", "transparency needs VP9");
    assert_eq!(choose_encoding(&clear, has(&["libopenh264"])), None, "never flatten a transparent video silently");
}

#[test]
fn the_lighter_copy_fits_1080p_and_only_drops_the_rate_when_it_is_too_high() {
    let fast = probe(3840, 2160, 60.0, 30_000, false);
    let h264 = Encoding { video: "libopenh264", extension: "mp4" };
    let args = lighter_args(&fast, &h264, "in.mov", "out.mp4");
    let filter = &args[args.iter().position(|a| a == "-vf").unwrap() + 1];
    assert!(filter.starts_with("scale='min(1920,iw)':'min(1080,ih)'") && filter.ends_with(",fps=30"), "{filter}");
    assert_eq!(args.last().unwrap(), "out.mp4");
    let slow = lighter_args(&probe(2560, 1440, 30.0, 12_000, false), &h264, "in.mov", "out.mp4");
    assert!(!slow.iter().any(|a| a.contains("fps=")));
}

#[test]
fn a_transparent_copy_keeps_its_alpha_plane() {
    let vp9 = Encoding { video: "libvpx-vp9", extension: "webm" };
    let args = lighter_args(&probe(1920, 1080, 30.0, 9000, true), &vp9, "in.mov", "out.webm");
    assert!(args.windows(2).any(|w| w == ["-pix_fmt", "yuva420p"]));
}

#[test]
fn trimming_copies_the_streams_between_the_two_times() {
    let args = trim_args("in.mp4", "out.mp4", 1_500, 11_250);
    assert!(args.windows(2).any(|w| w == ["-ss", "1.500"]));
    assert!(args.windows(2).any(|w| w == ["-t", "9.750"]));
    assert!(args.windows(2).any(|w| w == ["-c", "copy"]));
}

#[test]
fn prores_is_flagged_heavy_and_audio_extraction_drops_video() {
    let mut prores = probe(1920, 1080, 30.0, 8000, false);
    prores.video_codec = Some("prores".into());
    assert_eq!(heavy_reasons(&prores).len(), 1);
    let args = extract_audio_args("in.mp4", "out.m4a");
    assert!(args.iter().any(|a| a == "-vn"));
    assert!(args.windows(2).any(|w| w == ["-map", "0:a:0"]));
    assert_eq!(args.last().unwrap(), "out.m4a");
}
