use protocol::model::{first_chord_of, format_key, infer_key, key_prefers_flats, parse_key, Section};

pub(super) struct SongKeys {
    pub source: Option<String>,
    pub play: Option<String>,
}

pub(super) fn song_keys(library_key: Option<&str>, item_key: Option<&str>, sections: &[Section]) -> SongKeys {
    let clean = |key: Option<&str>| key.map(str::trim).filter(|k| !k.is_empty() && parse_key(k).is_some()).map(str::to_string);
    let source = clean(library_key).or_else(|| {
        let chords: Vec<String> = sections.iter().flat_map(|s| s.effective_chords()).map(|c| c.chord).collect();
        let key = first_chord_of(chords.iter().map(String::as_str)).and_then(infer_key)?;
        Some(format_key(key, key_prefers_flats(key)))
    });
    let play = clean(item_key).or_else(|| source.clone());
    SongKeys { source, play }
}

#[cfg(test)]
mod tests {
    use protocol::model::{ChordMark, SectionKind};

    use super::*;

    fn section(chord: &str) -> Section {
        Section { id: "a".into(), kind: SectionKind::Verse, lyrics: "Amazing".into(), chords: vec![ChordMark { slide: 0, line: 0, column: 0, chord: chord.into() }], ..Default::default() }
    }

    #[test]
    fn the_service_key_wins_over_the_library_key_and_both_fall_back_to_the_first_chord() {
        let keys = song_keys(Some("G"), Some("A"), &[]);
        assert_eq!((keys.source.as_deref(), keys.play.as_deref()), (Some("G"), Some("A")));
        let keys = song_keys(None, None, &[section("Bbm7")]);
        assert_eq!((keys.source.as_deref(), keys.play.as_deref()), (Some("Bbm"), Some("Bbm")));
        let keys = song_keys(Some("nonsense"), Some(" "), &[]);
        assert_eq!((keys.source, keys.play), (None, None));
    }
}
