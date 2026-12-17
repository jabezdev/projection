use std::ffi::CString;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Context;
use ffmpeg_next as ffmpeg;
use ffmpeg::format::{context::Input as InputContext, Pixel};
use ffmpeg::software::scaling::{Context as Scaler, Flags};
use ffmpeg::{codec, frame, Dictionary};

use super::list::{format_name, open_path};
use super::Mode;

pub struct BgraFrame<'a> {
    pub width: u32,
    pub height: u32,
    pub stride: usize,
    pub data: &'a [u8],
}

fn options(mode: Option<Mode>) -> Dictionary<'static> {
    let mut dict = Dictionary::new();
    if let Some(mode) = mode {
        dict.set("video_size", &format!("{}x{}", mode.width, mode.height));
        dict.set("framerate", &mode.fps.to_string());
    }
    if cfg!(windows) {
        dict.set("rtbufsize", "64M");
    } else if mode.is_some_and(|m| m.width > 640) {
        dict.set("input_format", "mjpeg");
    }
    dict
}

fn open(format: &str, path: &str, mode: Option<Mode>) -> anyhow::Result<InputContext> {
    ffmpeg::init()?;
    let name = CString::new(format)?;
    let found = unsafe { ffmpeg::ffi::av_find_input_format(name.as_ptr()) };
    anyhow::ensure!(!found.is_null(), "This FFmpeg build cannot read {format} devices");
    let mut last = None;
    for attempt in [mode, None].into_iter().take(if mode.is_some() { 2 } else { 1 }) {
        let device = ffmpeg::Format::Input(unsafe { ffmpeg::format::format::Input::wrap(found as *mut _) });
        match ffmpeg::format::open_with(path, &device, options(attempt)) {
            Ok(ffmpeg::format::Context::Input(context)) => return Ok(context),
            Ok(_) => anyhow::bail!("Not an input device"),
            Err(e) => last = Some(e),
        }
    }
    Err(anyhow::anyhow!(last.map_or_else(|| "unknown error".to_string(), |e| e.to_string())))
}

pub fn run(device_id: &str, mode: Option<Mode>, running: &AtomicBool, on_frame: impl FnMut(BgraFrame<'_>)) -> anyhow::Result<()> {
    stream(format_name(), &open_path(device_id), mode, running, on_frame)
}

pub(super) fn stream(format: &str, path: &str, mode: Option<Mode>, running: &AtomicBool, mut on_frame: impl FnMut(BgraFrame<'_>)) -> anyhow::Result<()> {
    let mut input = open(format, path, mode).map_err(|e| anyhow::anyhow!("Cannot open the camera: {e:#}"))?;
    let video = input.streams().best(ffmpeg::media::Type::Video).context("This device sends no picture")?;
    let index = video.index();
    let mut decoder = codec::context::Context::from_parameters(video.parameters())?.decoder().video()?;
    let mut scaler: Option<(Scaler, (Pixel, u32, u32))> = None;
    let mut decoded = frame::Video::empty();
    let mut converted = frame::Video::empty();
    let mut ended = None;
    for (stream, packet) in input.packets() {
        if !running.load(Ordering::Acquire) {
            return Ok(());
        }
        if stream.index() != index || decoder.send_packet(&packet).is_err() {
            continue;
        }
        while decoder.receive_frame(&mut decoded).is_ok() {
            let key = (decoded.format(), decoded.width(), decoded.height());
            if scaler.as_ref().is_none_or(|(_, k)| *k != key) {
                scaler = Some((Scaler::get(key.0, key.1, key.2, Pixel::BGRA, key.1, key.2, Flags::FAST_BILINEAR)?, key));
            }
            let Some((scale, _)) = scaler.as_mut() else { continue };
            if scale.run(&decoded, &mut converted).is_err() {
                continue;
            }
            on_frame(BgraFrame { width: converted.width(), height: converted.height(), stride: converted.stride(0), data: converted.data(0) });
        }
        ended = Some(());
    }
    if running.load(Ordering::Acquire) {
        anyhow::bail!(if ended.is_some() { "The camera stopped sending a picture. Check the cable and try again." } else { "The camera sent no picture" });
    }
    Ok(())
}
