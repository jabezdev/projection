use std::path::Path;

use image::ImageDecoder;

fn open_oriented(source: &Path) -> Result<image::DynamicImage, String> {
    let mut decoder = image::ImageReader::open(source).and_then(|r| r.with_guessed_format()).map_err(|e| format!("Opening the picture: {e}"))?.into_decoder().map_err(|e| format!("Reading the picture: {e}"))?;
    let orientation = decoder.orientation().map_err(|e| e.to_string())?;
    let mut picture = image::DynamicImage::from_decoder(decoder).map_err(|e| format!("Reading the picture: {e}"))?;
    picture.apply_orientation(orientation);
    Ok(picture)
}

fn save_like(picture: &image::DynamicImage, target: &Path) -> Result<(), String> {
    let jpeg = target.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"));
    if jpeg {
        let file = std::fs::File::create(target).map_err(|e| e.to_string())?;
        let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(file), 92);
        return picture.to_rgb8().write_with_encoder(encoder).map_err(|e| format!("Saving the picture: {e}"));
    }
    picture.save_with_format(target, image::ImageFormat::Png).map_err(|e| format!("Saving the picture: {e}"))
}

pub fn rotate_file(source: &Path, target: &Path, quarter_turns: i32) -> Result<(), String> {
    let picture = open_oriented(source)?;
    let turned = match quarter_turns.rem_euclid(4) {
        1 => picture.rotate90(),
        2 => picture.rotate180(),
        3 => picture.rotate270(),
        _ => picture,
    };
    save_like(&turned, target)
}

pub fn crop_file(source: &Path, target: &Path, x: f64, y: f64, width: f64, height: f64) -> Result<(), String> {
    if ![x, y, width, height].into_iter().all(f64::is_finite) || width <= 0.0 || height <= 0.0 {
        return Err("Choose a valid crop area.".into());
    }
    let picture = open_oriented(source)?;
    let (total_w, total_h) = (picture.width(), picture.height());
    let px = ((x.clamp(0.0, 1.0) * f64::from(total_w)).round() as u32).min(total_w.saturating_sub(1));
    let py = ((y.clamp(0.0, 1.0) * f64::from(total_h)).round() as u32).min(total_h.saturating_sub(1));
    let pw = ((width.clamp(0.0, 1.0) * f64::from(total_w)).round() as u32).max(1).min(total_w - px);
    let ph = ((height.clamp(0.0, 1.0) * f64::from(total_h)).round() as u32).max(1).min(total_h - py);
    let cropped = picture.crop_imm(px, py, pw, ph);
    save_like(&cropped, target)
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

    #[test]
    fn cropping_cuts_the_chosen_region_and_clamps_bounds() {
        let dir = std::env::temp_dir().join(format!("palto-crop-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut img = image::RgbaImage::new(10, 10);
        img.put_pixel(5, 4, image::Rgba([0, 200, 100, 255]));
        img.save(dir.join("full.png")).unwrap();
        crop_file(&dir.join("full.png"), &dir.join("cut.png"), 0.5, 0.4, 0.4, 0.5).unwrap();
        let cut = image::open(dir.join("cut.png")).unwrap().to_rgba8();
        assert_eq!(cut.dimensions(), (4, 5));
        assert_eq!(cut.get_pixel(0, 0), &image::Rgba([0, 200, 100, 255]));
        assert!(crop_file(&dir.join("full.png"), &dir.join("bad.png"), 0.0, 0.0, 0.0, 0.5).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
