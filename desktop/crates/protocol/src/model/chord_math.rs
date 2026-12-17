#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Note {
    pub pitch: u8,
    pub flat: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    pub tonic: Note,
    pub minor: bool,
}

const SHARP_NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
const FLAT_NAMES: [&str; 12] = ["C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B"];
const DEGREES: [&str; 12] = ["1", "b2", "2", "b3", "3", "4", "b5", "5", "b6", "6", "b7", "7"];
const FLAT_MAJOR_TONICS: [u8; 6] = [5, 10, 3, 8, 1, 6];

pub fn parse_note(text: &str) -> Option<(Note, &str)> {
    let mut chars = text.chars();
    let letter = chars.next()?;
    let natural: i32 = match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' | 'H' => 11,
        _ => return None,
    };
    let rest = chars.as_str();
    let (shift, rest) = match rest.chars().next() {
        Some('#' | '♯') => (1, &rest[rest.chars().next()?.len_utf8()..]),
        Some('b' | '♭') if letter != 'H' => (-1, &rest[rest.chars().next()?.len_utf8()..]),
        _ => (0, rest),
    };
    let pitch = (natural + shift).rem_euclid(12) as u8;
    Some((Note { pitch, flat: shift < 0 }, rest))
}

pub fn spell(pitch: u8, flats: bool) -> &'static str {
    let names = if flats { &FLAT_NAMES } else { &SHARP_NAMES };
    names[(pitch % 12) as usize]
}

pub fn parse_key(text: &str) -> Option<Key> {
    let (tonic, rest) = parse_note(text.trim())?;
    let minor = match rest {
        "" | "maj" | "major" | "M" => false,
        "m" | "min" | "minor" | "-" => true,
        _ => return None,
    };
    Some(Key { tonic, minor })
}

pub fn format_key(key: Key, flats: bool) -> String {
    format!("{}{}", spell(key.tonic.pitch, flats), if key.minor { "m" } else { "" })
}

pub fn key_prefers_flats(key: Key) -> bool {
    let major_tonic = if key.minor { (key.tonic.pitch + 3) % 12 } else { key.tonic.pitch };
    FLAT_MAJOR_TONICS.contains(&major_tonic)
}

pub fn key_shift(from: Key, to: Key) -> i32 {
    (i32::from(to.tonic.pitch) - i32::from(from.tonic.pitch)).rem_euclid(12)
}

pub fn shift_key(key: Key, semitones: i32) -> Key {
    let pitch = (i32::from(key.tonic.pitch) + semitones).rem_euclid(12) as u8;
    Key { tonic: Note { pitch, flat: key.tonic.flat }, minor: key.minor }
}

fn split(chord: &str) -> Option<(Note, &str, Option<Note>)> {
    let (root, rest) = parse_note(chord.trim())?;
    match rest.rsplit_once('/') {
        Some((suffix, bass)) => match parse_note(bass) {
            Some((bass, "")) => Some((root, suffix, Some(bass))),
            _ => Some((root, rest, None)),
        },
        None => Some((root, rest, None)),
    }
}

pub fn transpose_chord(chord: &str, semitones: i32, flats: Option<bool>) -> String {
    let Some((root, suffix, bass)) = split(chord) else { return chord.to_string() };
    let flats = flats.unwrap_or(root.flat);
    let move_note = |note: Note| spell((i32::from(note.pitch) + semitones).rem_euclid(12) as u8, flats);
    let mut out = String::from(move_note(root));
    out.push_str(suffix);
    if let Some(bass) = bass {
        out.push('/');
        out.push_str(move_note(bass));
    }
    out
}

pub fn nashville_chord(chord: &str, key: Key) -> String {
    let Some((root, suffix, bass)) = split(chord) else { return chord.to_string() };
    let tonic = if key.minor { (key.tonic.pitch + 3) % 12 } else { key.tonic.pitch };
    let degree = |note: Note| DEGREES[((12 + note.pitch - tonic) % 12) as usize];
    let mut out = String::from(degree(root));
    out.push_str(suffix);
    if let Some(bass) = bass {
        out.push('/');
        out.push_str(degree(bass));
    }
    out
}

pub fn infer_key(first_chord: &str) -> Option<Key> {
    let (root, suffix, _) = split(first_chord)?;
    let minor = (suffix.starts_with('m') && !suffix.starts_with("maj")) || suffix.starts_with('-');
    Some(Key { tonic: root, minor })
}
