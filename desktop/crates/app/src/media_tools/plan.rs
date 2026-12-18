use media_engine::Probe;

pub const MAX_WIDTH: u32 = 1920;
pub const MAX_HEIGHT: u32 = 1088;
pub const MAX_FPS: f64 = 30.5;
pub const MAX_KBPS: u64 = 16_000;

pub fn heavy_reasons(probe: &Probe) -> Vec<String> {
    let mut reasons = Vec::new();
    if probe.video_codec.is_none() {
        return reasons;
    }
    if probe.width > MAX_WIDTH || probe.height > MAX_HEIGHT {
        reasons.push(format!("{} by {} pixels is larger than a 1080p projector can show", probe.width, probe.height));
    }
    if probe.fps > MAX_FPS {
        reasons.push(format!("{:.0} frames per second is more than the 30 a church computer can comfortably decode", probe.fps));
    }
    if probe.bitrate_kbps.is_some_and(|k| k > MAX_KBPS) {
        reasons.push(format!("{} Mbps is a very high bit rate", probe.bitrate_kbps.unwrap_or(0) / 1000));
    }
    if probe.video_codec.as_deref().is_some_and(|c| c.starts_with("prores")) {
        reasons.push("ProRes files are very large and decode in software on Windows".into());
    }
    reasons
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encoding {
    pub video: &'static str,
    pub extension: &'static str,
}

pub fn choose_encoding(probe: &Probe, has: impl Fn(&str) -> bool) -> Option<Encoding> {
    let vp9 = Encoding { video: "libvpx-vp9", extension: "webm" };
    if probe.alpha {
        return has(vp9.video).then_some(vp9);
    }
    ["libopenh264", "libx264"].into_iter().find(|name| has(name)).map(|video| Encoding { video, extension: "mp4" }).or_else(|| has(vp9.video).then_some(vp9))
}

fn push(args: &mut Vec<String>, items: &[&str]) {
    args.extend(items.iter().map(|s| s.to_string()));
}

pub fn lighter_args(probe: &Probe, encoding: &Encoding, input: &str, output: &str) -> Vec<String> {
    let mut args = Vec::new();
    push(&mut args, &["-nostdin", "-y", "-v", "error", "-nostats", "-progress", "pipe:1", "-threads", "2", "-i", input]);
    push(&mut args, &["-map", "0:v:0", "-map", "0:a:0?", "-sn", "-dn"]);
    let mut filter = format!("scale='min({MAX_WIDTH},iw)':'min(1080,ih)':force_original_aspect_ratio=decrease:force_divisible_by=2");
    if probe.fps > MAX_FPS {
        filter.push_str(",fps=30");
    }
    push(&mut args, &["-vf", &filter]);
    match encoding.video {
        "libopenh264" => push(&mut args, &["-c:v", "libopenh264", "-b:v", "8M", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart"]),
        "libx264" => push(&mut args, &["-c:v", "libx264", "-preset", "veryfast", "-crf", "23", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart"]),
        _ => {
            let pixel = if probe.alpha { "yuva420p" } else { "yuv420p" };
            push(&mut args, &["-c:v", "libvpx-vp9", "-b:v", "0", "-crf", "33", "-row-mt", "1", "-cpu-used", "4", "-deadline", "good", "-auto-alt-ref", "0", "-pix_fmt", pixel, "-c:a", "libopus", "-b:a", "128k"]);
        }
    }
    args.push(output.to_string());
    args
}

pub fn trim_args(input: &str, output: &str, start_ms: u64, end_ms: u64) -> Vec<String> {
    let mut args = Vec::new();
    push(&mut args, &["-nostdin", "-y", "-v", "error", "-nostats", "-progress", "pipe:1", "-ss", &seconds(start_ms), "-i", input]);
    push(&mut args, &["-t", &seconds(end_ms.saturating_sub(start_ms)), "-map", "0", "-c", "copy", "-avoid_negative_ts", "make_zero", output]);
    args
}

pub fn extract_audio_args(input: &str, output: &str) -> Vec<String> {
    let mut args = Vec::new();
    push(&mut args, &["-nostdin", "-y", "-v", "error", "-nostats", "-progress", "pipe:1", "-i", input]);
    push(&mut args, &["-vn", "-map", "0:a:0", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart", output]);
    args
}

fn seconds(ms: u64) -> String {
    format!("{}.{:03}", ms / 1000, ms % 1000)
}

#[cfg(test)]
mod tests;
