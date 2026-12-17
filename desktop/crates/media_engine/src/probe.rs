use anyhow::Context;
use ffmpeg_next as ffmpeg;

use crate::decoder::{alpha, packing};

#[derive(Debug, Clone, PartialEq)]
pub struct Probe {
    pub duration_ms: Option<u64>,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub alpha: bool,
    pub bitrate_kbps: Option<u64>,
}

pub fn has_encoder(name: &str) -> bool {
    let _ = ffmpeg::init();
    ffmpeg::encoder::find_by_name(name).is_some()
}

pub fn probe(path: &str) -> anyhow::Result<Probe> {
    ffmpeg::init()?;
    let input = ffmpeg::format::input(&path).with_context(|| format!("Opening {path}"))?;
    let duration_ms = (input.duration() > 0).then(|| (input.duration() / 1000) as u64);
    let bitrate_kbps = (input.bit_rate() > 0).then(|| input.bit_rate() as u64 / 1000);
    let audio_codec = input.streams().best(ffmpeg::media::Type::Audio).map(|s| s.parameters().id().name().to_string());
    let Some(stream) = input.streams().best(ffmpeg::media::Type::Video) else {
        return Ok(Probe { duration_ms, width: 0, height: 0, fps: 0.0, video_codec: None, audio_codec, alpha: false, bitrate_kbps });
    };
    let parameters = stream.parameters();
    let (width, height, format) = unsafe {
        let raw = &*parameters.as_ptr();
        (raw.width.max(0) as u32, raw.height.max(0) as u32, raw.format)
    };
    let pixel = ffmpeg::format::Pixel::from(unsafe { std::mem::transmute::<i32, ffmpeg::ffi::AVPixelFormat>(format) });
    let rate = stream.avg_frame_rate();
    let fps = if rate.denominator() > 0 { f64::from(rate.numerator()) / f64::from(rate.denominator()) } else { 0.0 };
    Ok(Probe {
        duration_ms,
        width,
        height,
        fps,
        video_codec: Some(parameters.id().name().to_string()),
        audio_codec,
        alpha: packing::has_alpha(pixel) || alpha::decoder_name(&stream).is_some(),
        bitrate_kbps,
    })
}
