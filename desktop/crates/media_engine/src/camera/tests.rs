use std::sync::atomic::{AtomicBool, Ordering};

use super::*;

#[test]
fn modes_parse_and_reject_nonsense() {
    assert_eq!(Mode::parse("1280x720@30"), Some(Mode { width: 1280, height: 720, fps: 30 }));
    assert_eq!(Mode::parse("1920x1080@60").map(|m| m.label()), Some("1920x1080@60".into()));
    for bad in ["", "1280x720", "0x0@30", "1280x720@0", "1280x720@500", "axb@c", "99999x720@30"] {
        assert_eq!(Mode::parse(bad), None, "{bad}");
    }
    assert!(PRESETS.contains(&DEFAULT));
}

#[test]
fn a_virtual_device_streams_bgra_frames_until_stopped() {
    let running = AtomicBool::new(true);
    let mut seen = Vec::new();
    let result = run::stream("lavfi", "testsrc=size=320x180:rate=30", None, &running, |frame| {
        assert_eq!((frame.width, frame.height), (320, 180));
        assert!(frame.stride >= 320 * 4 && frame.data.len() >= frame.stride * 179 + 320 * 4);
        seen.push(frame.data.iter().any(|&b| b != 0));
        if seen.len() == 5 {
            running.store(false, Ordering::Release);
        }
    });
    result.expect("the virtual device runs");
    assert_eq!(seen.len(), 5);
    assert!(seen.iter().all(|&drawn| drawn), "test pattern frames are not black");
}

#[test]
fn an_unknown_device_explains_itself() {
    let running = AtomicBool::new(true);
    let error = run::stream(if cfg!(windows) { "dshow" } else { "video4linux2" }, "/dev/definitely-not-a-camera", None, &running, |_| {}).unwrap_err();
    assert!(format!("{error:#}").starts_with("Cannot open the camera"), "{error:#}");
}

#[test]
fn listing_never_fails_on_a_computer_without_cameras() {
    assert!(list().is_ok());
}
