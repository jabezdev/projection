use std::path::Path;

use media_engine::{now_us, FrameFormat, MediaSession, Phase};

use super::*;

fn first_alpha(path: &Path) -> (FrameFormat, u8) {
    let _serial = serial();
    let session = MediaSession::open(path.to_str().unwrap(), options(whole()), None).expect("open");
    wait_for(&session, Phase::Ready, std::time::Duration::from_secs(5));
    let frame = session.current_frame(now_us()).expect("first frame");
    let (rgba, stride) = frame.plane(0);
    let at = (frame.height as usize / 2) * stride + (frame.width as usize / 2) * 4;
    (frame.format, rgba[at + 3])
}

#[test]
fn transparent_webm_keeps_its_alpha_channel() {
    let Some(path) = alpha_fixture("alpha.webm", &["-c:v", "libvpx-vp9", "-pix_fmt", "yuva420p", "-auto-alt-ref", "0"]) else { return };
    let (format, alpha) = first_alpha(&path);
    assert_eq!(format, FrameFormat::Rgba);
    assert!((100..=155).contains(&alpha), "half transparent red stays half transparent: {alpha}");
}

#[test]
fn transparent_prores_keeps_its_alpha_channel() {
    let Some(path) = alpha_fixture("alpha.mov", &["-c:v", "prores_ks", "-profile:v", "4444", "-pix_fmt", "yuva444p10le"]) else { return };
    let (format, alpha) = first_alpha(&path);
    assert_eq!(format, FrameFormat::Rgba);
    assert!((100..=155).contains(&alpha), "half transparent red stays half transparent: {alpha}");
}
