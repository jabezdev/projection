pub fn to_straight(pixels: &mut [u8]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        let alpha = u32::from(pixel[3]);
        if alpha == 0 {
            pixel[0] = 0;
            pixel[1] = 0;
            pixel[2] = 0;
        } else if alpha < 255 {
            for channel in &mut pixel[..3] {
                *channel = ((u32::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8;
            }
        }
    }
}

pub fn key_matte(pixels: &[u8]) -> Vec<u8> {
    let mut matte = Vec::with_capacity(pixels.len());
    for pixel in pixels.as_chunks::<4>().0 {
        matte.extend_from_slice(&[pixel[3], pixel[3], pixel[3], 255]);
    }
    matte
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premultiplied_colour_becomes_straight() {
        let mut pixels = vec![64, 32, 0, 128, 10, 20, 30, 255, 9, 9, 9, 0];
        to_straight(&mut pixels);
        assert_eq!(pixels, vec![128, 64, 0, 128, 10, 20, 30, 255, 0, 0, 0, 0]);
    }

    #[test]
    fn the_key_matte_is_the_alpha_as_grey() {
        assert_eq!(key_matte(&[1, 2, 3, 200, 9, 9, 9, 0]), vec![200, 200, 200, 255, 0, 0, 0, 255]);
    }
}
