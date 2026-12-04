use super::TextLayout;

pub fn glyph_units(layout: &TextLayout, text: &str) -> motion::GlyphUnits {
    let chars: Vec<char> = text.replace("\r\n", "\n").chars().collect();
    let mut word_of_char = Vec::with_capacity(chars.len());
    let mut word = 0usize;
    let mut in_word = false;
    for c in &chars {
        if c.is_whitespace() {
            if in_word {
                word += 1;
            }
            in_word = false;
        } else {
            in_word = true;
        }
        word_of_char.push(word);
    }
    let mut units = motion::GlyphUnits { glyph_count: layout.glyphs.len(), ..Default::default() };
    for glyph in &layout.glyphs {
        let index = glyph.char_index.min(chars.len().saturating_sub(1));
        units.char_of_glyph.push(glyph.char_index);
        units.word_of_glyph.push(word_of_char.get(index).copied().unwrap_or(0));
        units.line_of_glyph.push(glyph.line);
        units.is_space.push(chars.get(glyph.char_index).is_none_or(|c| c.is_whitespace()));
    }
    units
}
