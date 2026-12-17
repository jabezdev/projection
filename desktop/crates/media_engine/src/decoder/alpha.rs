use ffmpeg_next as ffmpeg;
use ffmpeg::codec::Id;

pub(super) fn decoder_name(stream: &ffmpeg::format::stream::Stream) -> Option<&'static str> {
    let name = match stream.parameters().id() {
        Id::VP9 => "libvpx-vp9",
        Id::VP8 => "libvpx",
        _ => return None,
    };
    (stream.metadata().get("alpha_mode") == Some("1")).then_some(name)
}

pub(super) fn open(mut context: ffmpeg::codec::context::Context, name: &str, threads: usize) -> Option<ffmpeg::decoder::Video> {
    let codec = ffmpeg::decoder::find_by_name(name)?;
    context.set_threading(ffmpeg::codec::threading::Config { kind: ffmpeg::codec::threading::Type::Frame, count: threads });
    match context.decoder().open_as(codec).and_then(|opened| opened.video()) {
        Ok(decoder) => Some(decoder),
        Err(e) => {
            log::warn!("Opening the {name} decoder for a transparent video failed ({e}); the transparency will be lost");
            None
        }
    }
}
