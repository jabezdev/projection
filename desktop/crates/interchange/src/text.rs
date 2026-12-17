const CP1252: [char; 32] = [
    '\u{20AC}', '\u{81}', '\u{201A}', '\u{192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{2C6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\u{8D}', '\u{17D}', '\u{8F}',
    '\u{90}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}', '\u{2DC}', '\u{2122}', '\u{161}', '\u{203A}', '\u{153}', '\u{9D}', '\u{17E}', '\u{178}',
];

pub fn windows_1252(byte: u8) -> char {
    match byte {
        0x80..=0x9F => CP1252[(byte - 0x80) as usize],
        other => other as char,
    }
}

pub fn decode(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(rest).into_owned();
    }
    for (prefix, little) in [([0xFF, 0xFE], true), ([0xFE, 0xFF], false)] {
        if let Some(rest) = bytes.strip_prefix(&prefix) {
            let units: Vec<u16> = rest.chunks_exact(2).map(|c| if little { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) }).collect();
            return String::from_utf16_lossy(&units);
        }
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => bytes.iter().map(|b| windows_1252(*b)).collect(),
    }
}

pub fn normalize_newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n").replace(['\u{a0}', '\u{2028}', '\u{2029}'], " ").replace('\u{feff}', "")
}

pub fn file_stem(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    base.rsplit_once('.').map(|(stem, _)| stem).unwrap_or(base).trim().to_string()
}

pub fn extension(name: &str) -> String {
    name.rsplit(['/', '\\']).next().unwrap_or(name).rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_encodings_lyrics_files_use() {
        assert_eq!(decode(&[0xEF, 0xBB, 0xBF, b'a', 0xC3, 0xA9]), "a\u{e9}");
        assert_eq!(decode(&[b'c', b'a', b'f', 0xE9]), "caf\u{e9}");
        assert_eq!(decode(&[0x93, b'h', b'i', 0x94]), "\u{201c}hi\u{201d}");
        assert_eq!(decode(&[0xFF, 0xFE, b'h', 0, b'i', 0]), "hi");
    }

    #[test]
    fn names_are_split_into_stem_and_extension() {
        assert_eq!(file_stem("C:\\songs\\Amazing Grace.CHO"), "Amazing Grace");
        assert_eq!(extension("a/b/Song.Pro6"), "pro6");
        assert_eq!(extension("noext"), "");
    }
}
