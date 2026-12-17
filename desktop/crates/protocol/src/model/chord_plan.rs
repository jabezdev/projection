use serde::{Deserialize, Serialize};

use super::chord_math::{infer_key, key_prefers_flats, key_shift, nashville_chord, parse_key, shift_key, transpose_chord, Key};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ChordStyle {
    #[default]
    Letters,
    Shapes,
    Nashville,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChordPlan {
    shift: i32,
    flats: Option<bool>,
    nashville: Option<Key>,
}

impl ChordPlan {
    pub const UNCHANGED: ChordPlan = ChordPlan { shift: 0, flats: None, nashville: None };

    pub fn new(style: ChordStyle, source_key: Option<&str>, play_key: Option<&str>, capo: u8, first_chord: Option<&str>) -> ChordPlan {
        let source = source_key.and_then(parse_key).or_else(|| first_chord.and_then(infer_key));
        let play = play_key.and_then(parse_key);
        let moved = match (source, play) {
            (Some(source), Some(play)) => key_shift(source, play),
            _ => 0,
        };
        let capo = if style == ChordStyle::Shapes { i32::from(capo.min(11)) } else { 0 };
        let shift = (moved - capo).rem_euclid(12);
        let landing = source.map(|source| shift_key(source, shift));
        match style {
            ChordStyle::Nashville => ChordPlan { shift: 0, flats: None, nashville: source },
            _ => ChordPlan { shift, flats: landing.map(key_prefers_flats), nashville: None },
        }
    }

    pub fn is_unchanged(&self) -> bool {
        self.shift == 0 && self.nashville.is_none()
    }

    pub fn apply(&self, chord: &str) -> String {
        match self.nashville {
            Some(key) => nashville_chord(chord, key),
            None if self.shift == 0 => chord.to_string(),
            None => transpose_chord(chord, self.shift, self.flats),
        }
    }
}

pub fn first_chord_of<'a>(chords: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    chords.into_iter().find(|chord| infer_key(chord).is_some())
}
