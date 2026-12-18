use crate::wav::RATE;

pub struct Resampler {
    step: f64,
    position: f64,
    sum: f32,
    count: u32,
}

impl Resampler {
    pub fn new(input_rate: u32) -> Self {
        Self { step: input_rate.max(1) as f64 / RATE as f64, position: 0.0, sum: 0.0, count: 0 }
    }

    pub fn push(&mut self, interleaved: &[f32], channels: usize) -> Vec<f32> {
        let channels = channels.max(1);
        let mut out = Vec::with_capacity(interleaved.len() / channels / self.step.ceil().max(1.0) as usize + 1);
        for frame in interleaved.chunks_exact(channels) {
            self.sum += frame.iter().sum::<f32>() / channels as f32;
            self.count += 1;
            self.position += 1.0;
            if self.position >= self.step {
                out.push(self.sum / self.count as f32);
                self.position -= self.step;
                self.sum = 0.0;
                self.count = 0;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forty_eight_khz_stereo_becomes_sixteen_khz_mono() {
        let mut r = Resampler::new(48_000);
        let stereo: Vec<f32> = (0..9_600).flat_map(|_| [0.5, 0.1]).collect();
        let out = r.push(&stereo, 2);
        assert_eq!(out.len(), 3_200);
        assert!(out.iter().all(|s| (s - 0.3).abs() < 1e-5));
    }

    #[test]
    fn odd_rates_keep_the_right_length_across_chunks() {
        let mut r = Resampler::new(44_100);
        let total: usize = (0..100).map(|_| r.push(&vec![0.2; 441], 1).len()).sum();
        assert!((total as i64 - 16_000).abs() <= 1, "{total}");
    }

    #[test]
    fn sixteen_khz_passes_through() {
        let mut r = Resampler::new(16_000);
        assert_eq!(r.push(&[0.1, 0.2, 0.3], 1), [0.1, 0.2, 0.3]);
    }
}
