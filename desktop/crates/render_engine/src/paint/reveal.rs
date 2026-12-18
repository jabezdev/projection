use crate::text::TextLayout;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevealKind {
    Words,
    Rise,
    Lines,
    Type,
    Cascade,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reveal {
    pub kind: RevealKind,
    pub progress: f32,
    pub rise: f32,
}

impl Reveal {
    pub fn done(&self) -> bool {
        self.progress >= 1.0
    }

    pub fn glyph(&self, layout: &TextLayout, index: usize) -> (f32, f32) {
        let glyph = &layout.glyphs[index];
        let (at, total, window, rises) = match self.kind {
            RevealKind::Words => (glyph.word, layout.words, 0.4, false),
            RevealKind::Rise => (glyph.word, layout.words, 0.4, true),
            RevealKind::Lines => (glyph.line, layout.lines, 0.45, true),
            RevealKind::Cascade => (index, layout.glyphs.len(), 0.3, true),
            RevealKind::Type => {
                let shown = (self.progress.clamp(0.0, 1.0) * layout.glyphs.len() as f32).ceil() as usize;
                return (if index < shown { 1.0 } else { 0.0 }, 0.0);
            }
        };
        let start = if total > 1 { at as f32 / (total - 1) as f32 * (1.0 - window) } else { 0.0 };
        let local = ((self.progress - start) / window).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - local).powi(3);
        (eased, if rises { (1.0 - eased) * self.rise } else { 0.0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::PlacedGlyph;

    fn layout(words: usize, per_word: usize) -> TextLayout {
        let key = cosmic_text::CacheKey::new(cosmic_text::fontdb::ID::dummy(), 0, 16.0, (0.0, 0.0), cosmic_text::fontdb::Weight(400), cosmic_text::CacheKeyFlags::empty()).0;
        let glyphs = (0..words * per_word).map(|i| PlacedGlyph { key, x: 0, y: 0, char_index: i, line: i / (per_word * 2), word: i / per_word }).collect();
        TextLayout { glyphs, words, lines: words.div_ceil(2), ..Default::default() }
    }

    fn reveal(kind: RevealKind, progress: f32) -> Reveal {
        Reveal { kind, progress, rise: 10.0 }
    }

    #[test]
    fn words_appear_in_order_and_all_are_shown_at_the_end() {
        let layout = layout(4, 2);
        let early = reveal(RevealKind::Words, 0.2);
        assert!(early.glyph(&layout, 0).0 > early.glyph(&layout, 7).0);
        assert_eq!(early.glyph(&layout, 7).0, 0.0);
        let end = reveal(RevealKind::Words, 1.0);
        assert!((0..8).all(|i| end.glyph(&layout, i) == (1.0, 0.0)));
    }

    #[test]
    fn rise_lifts_hidden_words_and_settles_at_zero() {
        let layout = layout(4, 2);
        assert_eq!(reveal(RevealKind::Rise, 0.0).glyph(&layout, 0), (0.0, 10.0));
        assert_eq!(reveal(RevealKind::Rise, 1.0).glyph(&layout, 3), (1.0, 0.0));
        assert!(reveal(RevealKind::Rise, 0.3).glyph(&layout, 0).1 < 10.0);
    }

    #[test]
    fn type_on_shows_a_growing_prefix() {
        let layout = layout(5, 2);
        let half = reveal(RevealKind::Type, 0.5);
        let shown = (0..10).filter(|i| half.glyph(&layout, *i).0 == 1.0).count();
        assert_eq!(shown, 5);
        assert_eq!(half.glyph(&layout, 0), (1.0, 0.0));
        assert_eq!(reveal(RevealKind::Type, 0.0).glyph(&layout, 0).0, 0.0);
    }

    #[test]
    fn a_single_word_reveals_without_dividing_by_zero() {
        let layout = layout(1, 3);
        assert_eq!(reveal(RevealKind::Cascade, 1.0).glyph(&layout, 0).0, 1.0);
        assert_eq!(reveal(RevealKind::Lines, 0.0).glyph(&layout, 0).0, 0.0);
    }
}
