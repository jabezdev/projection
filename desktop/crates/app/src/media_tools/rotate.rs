use std::path::Path;

use image::ImageDecoder;

pub fn rotate_file(source: &Path, target: &Path, quarter_turns: i32) -> Result<(), String> {
    let mut decoder = image::ImageReader::open(source).and_then(|r| r.with_guessed_format()).map_err(|e| format!("Opening the picture: {e}"))?.into_decoder().map_err(|e| format!("Reading the picture: {e}"))?;
    let orientation = decoder.orientation().map_err(|e| e.to_string())?;
    let mut picture = image::DynamicImage::from_decoder(decoder).map_err(|e| format!("Reading the picture: {e}"))?;
    picture.apply_orientation(orientation);
    let turned = match quarter_turns.rem_euclid(4) {
        1 => picture.rotate90(),
        2 => picture.rotate180(),
        3 => picture.rotate270(),
        _ => picture,
    };
    let jpeg = target.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"));
    if jpeg {
        let file = std::fs::File::create(target).map_err(|e| e.to_string())?;
        let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(file), 92);
        return turned.to_rgb8().write_with_encoder(encoder).map_err(|e| format!("Saving the picture: {e}"));
    }
    turned.save_with_format(target, image::ImageFormat::Png).map_err(|e| format!("Saving the picture: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quarter_turn_swaps_width_and_height_and_moves_the_pixels() {
        let dir = std::env::temp_dir().join(format!("palto-rotate-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut wide = image::RgbaImage::new(4, 2);
        wide.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
        wide.save(dir.join("wide.png")).unwrap();
        rotate_file(&dir.join("wide.png"), &dir.join("turned.png"), 1).unwrap();
        let turned = image::open(dir.join("turned.png")).unwrap().to_rgba8();
        assert_eq!(turned.dimensions(), (2, 4));
        assert_eq!(turned.get_pixel(1, 0)[0], 255, "the top-left corner moves to the top-right");
        rotate_file(&dir.join("wide.png"), &dir.join("back.jpg"), 4).unwrap();
        let back = image::open(dir.join("back.jpg")).unwrap();
        assert_eq!((back.width(), back.height()), (4, 2));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
