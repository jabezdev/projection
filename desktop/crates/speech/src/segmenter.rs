use std::collections::VecDeque;

use crate::wav::RATE;

const FRAME: usize = (RATE / 50) as usize;
const FRAME_MS: usize = 20;
const MIN_LEVEL: f32 = 0.008;
const FLOOR_RISE: f32 = 0.002;
const FLOOR_FALL: f32 = 0.2;
const SPEECH_OVER_FLOOR: f32 = 3.0;

#[derive(Debug, Clone, Copy)]
pub struct SegmenterConfig {
    pub silence_ms: usize,
    pub min_speech_ms: usize,
    pub max_ms: usize,
    pub pre_roll_ms: usize,
}

impl Default for SegmenterConfig {
    fn default() -> Self {
        Self { silence_ms: 600, min_speech_ms: 300, max_ms: 8_000, pre_roll_ms: 200 }
    }
}

pub struct Segmenter {
    config: SegmenterConfig,
    partial: Vec<f32>,
    pre_roll: VecDeque<Vec<f32>>,
    segment: Vec<f32>,
    speech_frames: usize,
    silent_frames: usize,
    speaking: bool,
    floor: f32,
}

fn level(frame: &[f32]) -> f32 {
    (frame.iter().map(|s| s * s).sum::<f32>() / frame.len().max(1) as f32).sqrt()
}

impl Segmenter {
    pub fn new(config: SegmenterConfig) -> Self {
        Self { config, partial: Vec::new(), pre_roll: VecDeque::new(), segment: Vec::new(), speech_frames: 0, silent_frames: 0, speaking: false, floor: MIN_LEVEL }
    }

    pub fn push(&mut self, samples: &[f32]) -> Vec<Vec<f32>> {
        self.partial.extend_from_slice(samples);
        let mut done = Vec::new();
        while self.partial.len() >= FRAME {
            let frame: Vec<f32> = self.partial.drain(..FRAME).collect();
            if let Some(segment) = self.frame(frame) {
                done.push(segment);
            }
        }
        done
    }

    pub fn flush(&mut self) -> Option<Vec<f32>> {
        self.finish()
    }

    pub fn speaking(&self) -> bool {
        self.speaking
    }

    fn frame(&mut self, frame: Vec<f32>) -> Option<Vec<f32>> {
        let now = level(&frame);
        let loud = now > (self.floor * SPEECH_OVER_FLOOR).max(MIN_LEVEL * 2.0);
        if !loud {
            let rate = if now < self.floor { FLOOR_FALL } else { FLOOR_RISE };
            self.floor = (self.floor + (now - self.floor) * rate).max(MIN_LEVEL);
        }
        if !self.speaking {
            if loud {
                self.speaking = true;
                self.silent_frames = 0;
                self.speech_frames = 1;
                for old in self.pre_roll.drain(..) {
                    self.segment.extend(old);
                }
                self.segment.extend(frame);
            } else {
                self.pre_roll.push_back(frame);
                while self.pre_roll.len() > self.config.pre_roll_ms / FRAME_MS {
                    self.pre_roll.pop_front();
                }
            }
            return None;
        }
        self.segment.extend(frame);
        if loud {
            self.speech_frames += 1;
            self.silent_frames = 0;
        } else {
            self.silent_frames += 1;
        }
        let length_ms = self.segment.len() / FRAME * FRAME_MS;
        if self.silent_frames * FRAME_MS >= self.config.silence_ms || length_ms >= self.config.max_ms {
            return self.finish();
        }
        None
    }

    fn finish(&mut self) -> Option<Vec<f32>> {
        let segment = std::mem::take(&mut self.segment);
        let spoken = self.speech_frames * FRAME_MS;
        self.speaking = false;
        self.speech_frames = 0;
        self.silent_frames = 0;
        self.pre_roll.clear();
        (spoken >= self.config.min_speech_ms).then_some(segment)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(ms: usize, amplitude: f32) -> Vec<f32> {
        (0..ms * RATE as usize / 1000).map(|i| (i as f32 * 0.3).sin() * amplitude).collect()
    }

    fn quiet(ms: usize) -> Vec<f32> {
        tone(ms, 0.001)
    }

    #[test]
    fn a_phrase_ends_after_a_pause() {
        let mut s = Segmenter::new(SegmenterConfig::default());
        assert!(s.push(&quiet(500)).is_empty());
        assert!(s.push(&tone(1500, 0.3)).is_empty());
        assert!(s.speaking());
        let out = s.push(&quiet(800));
        assert_eq!(out.len(), 1);
        assert!(out[0].len() >= 1500 * 16, "keeps the whole phrase");
        assert!(!s.speaking());
    }

    #[test]
    fn silence_and_blips_produce_nothing() {
        let mut s = Segmenter::new(SegmenterConfig::default());
        assert!(s.push(&quiet(5000)).is_empty());
        assert!(s.push(&tone(60, 0.3)).is_empty());
        assert!(s.push(&quiet(1000)).is_empty());
    }

    #[test]
    fn long_speech_is_cut_at_the_maximum_length() {
        let mut s = Segmenter::new(SegmenterConfig { max_ms: 2000, ..SegmenterConfig::default() });
        let out = s.push(&tone(5000, 0.3));
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|segment| segment.len() <= 2100 * 16));
    }

    #[test]
    fn steady_background_noise_is_learned_as_the_floor() {
        let mut s = Segmenter::new(SegmenterConfig::default());
        s.push(&tone(2000, 0.004));
        assert!(!s.speaking());
        s.push(&tone(1000, 0.4));
        assert!(s.speaking());
    }

    #[test]
    fn flush_returns_the_phrase_in_progress() {
        let mut s = Segmenter::new(SegmenterConfig::default());
        s.push(&tone(1000, 0.3));
        assert!(s.flush().is_some());
        assert!(s.flush().is_none());
    }
}
