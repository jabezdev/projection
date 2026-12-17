use qrcode::{Color, QrCode};

const MODULE: u32 = 8;
const QUIET: u32 = 2;

pub const PREFIX: &str = "qr:";

pub fn pixels(data: &str) -> Option<(Vec<u8>, u32)> {
    let code = QrCode::new(data.as_bytes()).ok()?;
    let modules = code.width() as u32;
    let side = (modules + 2 * QUIET) * MODULE;
    let colors = code.to_colors();
    let mut rgba = vec![255u8; (side * side * 4) as usize];
    for y in 0..side {
        for x in 0..side {
            let (mx, my) = (x / MODULE, y / MODULE);
            let inside = mx >= QUIET && my >= QUIET && mx < modules + QUIET && my < modules + QUIET;
            if inside && colors[((my - QUIET) * modules + (mx - QUIET)) as usize] == Color::Dark {
                let i = ((y * side + x) * 4) as usize;
                rgba[i..i + 3].fill(0);
            }
        }
    }
    Some((rgba, side))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_square_with_a_quiet_zone_and_a_dark_finder_corner() {
        let (rgba, side) = pixels("https://example.org").unwrap();
        assert_eq!(rgba.len() as u32, side * side * 4);
        let at = |x: u32, y: u32| rgba[((y * side + x) * 4) as usize];
        assert_eq!(at(0, 0), 255);
        assert_eq!(at(QUIET * MODULE + 1, QUIET * MODULE + 1), 0);
    }

    #[test]
    fn longer_text_makes_a_bigger_code() {
        let short = pixels("a").unwrap().1;
        let long = pixels(&"https://example.org/a/very/long/path?x=1".repeat(3)).unwrap().1;
        assert!(long > short);
    }
}
