use protocol::model::{new_id, Section, SectionKind};

#[derive(Debug, Clone)]
pub struct Part {
    pub code: String,
    pub kind: SectionKind,
    pub number: Option<u32>,
    pub name: Option<String>,
    pub lyrics: String,
}

pub fn kind_of_letter(letter: char) -> SectionKind {
    match letter.to_ascii_lowercase() {
        'c' | 'r' => SectionKind::Chorus,
        'p' => SectionKind::PreChorus,
        'b' => SectionKind::Bridge,
        'i' => SectionKind::Intro,
        'e' => SectionKind::Outro,
        't' | 'o' => SectionKind::Tag,
        _ => SectionKind::Verse,
    }
}

pub fn part_from_code(code: &str, lyrics: String) -> Part {
    let mut chars = code.chars();
    let kind = chars.next().map(kind_of_letter).unwrap_or(SectionKind::Verse);
    let digits: String = chars.take_while(char::is_ascii_digit).collect();
    Part { code: code.to_ascii_lowercase(), kind, number: digits.parse().ok(), name: None, lyrics }
}

pub fn build(parts: Vec<Part>, order: &[String]) -> (Vec<Section>, Vec<String>) {
    let parts: Vec<Part> = parts.into_iter().filter(|p| !p.lyrics.trim().is_empty()).collect();
    let mut used: Vec<(SectionKind, u32)> = Vec::new();
    let ids: Vec<String> = parts.iter().map(|_| new_id()).collect();
    let sections = parts
        .iter()
        .zip(&ids)
        .map(|(part, id)| {
            let number = if part.kind == SectionKind::Other { part.number } else {
                let mut number = part.number.unwrap_or(1);
                while used.contains(&(part.kind, number)) {
                    number += 1;
                }
                used.push((part.kind, number));
                Some(number)
            };
            Section { id: id.clone(), kind: part.kind, number, name: part.name.clone(), color: None, lyrics: part.lyrics.clone() }
        })
        .collect();
    let mut arrangement: Vec<String> = order.iter().filter_map(|code| parts.iter().position(|p| p.code.eq_ignore_ascii_case(code))).map(|i| ids[i].clone()).collect();
    if arrangement.is_empty() {
        arrangement = ids;
    }
    (sections, arrangement)
}
