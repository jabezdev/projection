extern crate ffmpeg_next as ffmpeg;

use std::path::Path;

use ffmpeg::format::Pixel;
use ffmpeg::software::scaling::{Context as Scaler, Flags};
use ffmpeg::{codec, encoder, format, frame, Dictionary, Packet, Rational};

use super::Request;

const VIDEO_ENCODERS: [&str; 4] = ["h264_nvenc", "h264_amf", "libx264", "mpeg4"];
const ALPHA_ENCODER: &str = "prores_ks";

pub struct Session {
    output: format::context::Output,
    encoder: encoder::Video,
    scaler: Scaler,
    source: frame::Video,
    target: frame::Video,
    stream: usize,
    encoder_base: Rational,
    stream_base: Rational,
    pub codec_name: String,
}

fn candidates(alpha: bool) -> Vec<&'static str> {
    if alpha {
        vec![ALPHA_ENCODER]
    } else {
        VIDEO_ENCODERS.to_vec()
    }
}

fn options(name: &str, alpha: bool) -> Dictionary<'static> {
    let mut dict = Dictionary::new();
    match name {
        "libx264" => {
            dict.set("preset", "veryfast");
            dict.set("crf", "21");
        }
        "h264_nvenc" => {
            dict.set("preset", "p4");
            dict.set("rc", "vbr");
            dict.set("cq", "23");
        }
        "h264_amf" => dict.set("quality", "balanced"),
        "prores_ks" if alpha => dict.set("profile", "4"),
        _ => {}
    }
    dict
}

fn pixel_format(alpha: bool) -> Pixel {
    if alpha {
        Pixel::YUVA444P10LE
    } else {
        Pixel::YUV420P
    }
}

fn bit_rate(request: &Request) -> usize {
    let pixels_per_second = u64::from(request.width) * u64::from(request.height) * u64::from(request.fps);
    (pixels_per_second * 8_000_000 / (1920 * 1080 * 30)).max(1_000_000) as usize
}

impl Session {
    pub fn open(request: &Request, path: &Path) -> Result<Self, String> {
        ffmpeg::init().map_err(|e| format!("FFmpeg could not start: {e}"))?;
        let mut last = String::from("this FFmpeg has no video encoder PALTO can use");
        for name in candidates(request.alpha) {
            let Some(codec) = encoder::find_by_name(name) else {
                if request.alpha {
                    return Err("This FFmpeg cannot record transparency. Turn off Keep transparency to record a normal video.".into());
                }
                continue;
            };
            match Self::try_open(request, path, codec, name) {
                Ok(session) => return Ok(session),
                Err(e) => {
                    log::warn!("Recording with {name} failed: {e}");
                    last = e;
                    let _ = std::fs::remove_file(path);
                }
            }
        }
        Err(format!("Recording could not start: {last}"))
    }

    fn try_open(request: &Request, path: &Path, found: ffmpeg::Codec, name: &str) -> Result<Self, String> {
        let mut output = format::output(path).map_err(|e| format!("Cannot create {}: {e}", path.display()))?;
        let global_header = output.format().flags().contains(format::Flags::GLOBAL_HEADER);
        let base = Rational(1, request.fps as i32);
        let mut video = codec::context::Context::new_with_codec(found).encoder().video().map_err(|e| e.to_string())?;
        video.set_width(request.width);
        video.set_height(request.height);
        video.set_format(pixel_format(request.alpha));
        video.set_time_base(base);
        video.set_frame_rate(Some(Rational(request.fps as i32, 1)));
        video.set_gop(request.fps * 2);
        video.set_max_b_frames(0);
        video.set_colorspace(ffmpeg::color::Space::SMPTE170M);
        if !request.alpha {
            video.set_bit_rate(bit_rate(request));
        }
        if global_header {
            video.set_flags(codec::Flags::GLOBAL_HEADER);
        }
        let opened = video.open_with(options(name, request.alpha)).map_err(|e| format!("{name} would not open: {e}"))?;
        let mut stream = output.add_stream(found).map_err(|e| e.to_string())?;
        stream.set_parameters(&opened);
        stream.set_time_base(base);
        let index = stream.index();
        let mut header = Dictionary::new();
        let movflags = if request.alpha { "empty_moov+default_base_moof" } else { "empty_moov+default_base_moof+frag_keyframe" };
        header.set("movflags", movflags);
        header.set("frag_duration", "2000000");
        output.write_header_with(header).map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
        let stream_base = output.stream(index).map(|s| s.time_base()).unwrap_or(base);
        let scaler = Scaler::get(Pixel::RGBA, request.width, request.height, pixel_format(request.alpha), request.width, request.height, Flags::FAST_BILINEAR)
            .map_err(|e| format!("Cannot convert pictures: {e}"))?;
        Ok(Self {
            output,
            encoder: opened,
            scaler,
            source: frame::Video::new(Pixel::RGBA, request.width, request.height),
            target: frame::Video::new(pixel_format(request.alpha), request.width, request.height),
            stream: index,
            encoder_base: base,
            stream_base,
            codec_name: name.to_string(),
        })
    }

    pub fn encode(&mut self, rgba: &[u8], width: u32, index: i64) -> Result<(), String> {
        let stride = self.source.stride(0);
        let row = width as usize * 4;
        let plane = self.source.data_mut(0);
        for (line, pixels) in rgba.chunks_exact(row).enumerate() {
            plane[line * stride..line * stride + row].copy_from_slice(pixels);
        }
        self.scaler.run(&self.source, &mut self.target).map_err(|e| format!("Converting a picture: {e}"))?;
        self.target.set_pts(Some(index));
        self.encoder.send_frame(&self.target).map_err(|e| format!("Encoding a picture: {e}"))?;
        self.drain()
    }

    fn drain(&mut self) -> Result<(), String> {
        let mut packet = Packet::empty();
        while self.encoder.receive_packet(&mut packet).is_ok() {
            packet.set_stream(self.stream);
            packet.rescale_ts(self.encoder_base, self.stream_base);
            packet.write_interleaved(&mut self.output).map_err(|e| format!("Writing the recording: {e}"))?;
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<(), String> {
        self.encoder.send_eof().map_err(|e| e.to_string())?;
        self.drain()?;
        self.output.write_trailer().map_err(|e| format!("Finishing the recording: {e}"))
    }
}
