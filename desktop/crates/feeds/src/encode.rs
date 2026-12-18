use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder};
use render_engine::FeedFrame;

const PHONE_WIDTH: u32 = 960;
const JPEG_QUALITY: u8 = 78;

pub fn png(frame: &FeedFrame) -> anyhow::Result<Vec<u8>> {
    let mut out = Vec::with_capacity(frame.pixels.len() / 8);
    PngEncoder::new_with_quality(&mut out, CompressionType::Fast, FilterType::Sub).write_image(&frame.pixels, frame.width, frame.height, ExtendedColorType::Rgba8)?;
    Ok(out)
}

pub fn flatten_over_black(pixels: &[u8], straight: bool) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(pixels.len() / 4 * 3);
    for pixel in pixels.as_chunks::<4>().0 {
        if straight {
            let alpha = u32::from(pixel[3]);
            rgb.extend(pixel[..3].iter().map(|c| ((u32::from(*c) * alpha + 127) / 255) as u8));
        } else {
            rgb.extend_from_slice(&pixel[..3]);
        }
    }
    rgb
}

pub fn jpeg(frame: &FeedFrame) -> anyhow::Result<Vec<u8>> {
    let rgb = flatten_over_black(&frame.pixels, frame.straight);
    let image = image::RgbImage::from_raw(frame.width, frame.height, rgb).ok_or_else(|| anyhow::anyhow!("picture size mismatch"))?;
    let image = if frame.width > PHONE_WIDTH {
        let height = (u64::from(frame.height) * u64::from(PHONE_WIDTH) / u64::from(frame.width)).max(1) as u32;
        image::imageops::resize(&image, PHONE_WIDTH, height, image::imageops::FilterType::Triangle)
    } else {
        image
    };
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY).write_image(image.as_raw(), image.width(), image.height(), ExtendedColorType::Rgb8)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flattening_puts_straight_colour_over_black() {
        assert_eq!(flatten_over_black(&[200, 100, 50, 128, 9, 9, 9, 0], true), vec![100, 50, 25, 0, 0, 0]);
        assert_eq!(flatten_over_black(&[200, 100, 50, 128], false), vec![200, 100, 50]);
    }
}
