use protocol::model::{new_id, Section, SectionKind};

use crate::headings;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Spec {
    kind: SectionKind,
    number: Option<u32>,
    name: Option<String>,
}

impl Spec {
    fn key(&self) -> String {
        format!("{:?}|{}|{}", self.kind, self.number.map(|n| n.to_string()).unwrap_or_default(), self.name.as_deref().unwrap_or("").to_lowercase())
    }
}

struct Block {
    heading: Option<Spec>,
    slides: Vec<Vec<String>>,
}

impl Block {
    fn words(&self) -> String {
        self.slides.iter().flatten().cloned().collect::<Vec<_>>().join("\n")
    }

    fn lyrics(&self) -> String {
        self.slides.iter().map(|s| s.join("\n")).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n")
    }
}

fn spec_of(text: &str) -> Spec {
    let text = text.trim();
    let named = text.rfind('(').filter(|_| text.ends_with(')')).map(|at| (text[..at].trim(), text[at + 1..text.len() - 1].trim()));
    let (base, name) = match named {
        Some((base, name)) if !base.is_empty() && !name.is_empty() => (base, Some(name.to_string())),
        _ => (text, None),
    };
    match headings::parse(base, true) {
        Some(h) if h.kind == SectionKind::Other => Spec { kind: SectionKind::Other, number: None, name: h.name },
        Some(h) => Spec { kind: h.kind, number: h.number, name },
        None => Spec { kind: SectionKind::Other, number: None, name: Some(text.to_string()) },
    }
}

fn blocks_of(text: &str) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut current: Option<usize> = None;
    let mut gap = false;
    for raw in text.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
        let line = raw.trim();
        if line.len() > 2 && line.starts_with('[') && line.ends_with(']') {
            blocks.push(Block { heading: Some(spec_of(&line[1..line.len() - 1])), slides: Vec::new() });
            current = Some(blocks.len() - 1);
            gap = false;
            continue;
        }
        if line.is_empty() {
            gap = true;
            if current.is_some_and(|i| blocks[i].heading.is_none()) {
                current = None;
            }
            continue;
        }
        let at = *current.get_or_insert_with(|| {
            blocks.push(Block { heading: None, slides: vec![Vec::new()] });
            blocks.len() - 1
        });
        let block = &mut blocks[at];
        if block.slides.is_empty() || (gap && block.slides.last().is_some_and(|s| !s.is_empty())) {
            block.slides.push(Vec::new());
        }
        block.slides.last_mut().expect("a slide was just added").push(line.to_string());
        gap = false;
    }
    blocks
}

fn detect(blocks: &[Block]) -> Vec<Spec> {
    let loose: Vec<usize> = blocks.iter().enumerate().filter(|(_, b)| b.heading.is_none()).map(|(i, _)| i).collect();
    let count = |i: usize| loose.iter().filter(|j| blocks[**j].words() == blocks[i].words()).count();
    let mut top: Option<usize> = None;
    for &i in &loose {
        if count(i) > top.map(count).unwrap_or(1) {
            top = Some(i);
        }
    }
    let chorus = top.map(|i| blocks[i].words());
    let mut verses: Vec<String> = Vec::new();
    let mut choruses = 0;
    blocks
        .iter()
        .enumerate()
        .map(|(i, block)| {
            if let Some(heading) = &block.heading {
                return heading.clone();
            }
            let text = block.words();
            let next = blocks.get(i + 1).filter(|b| b.heading.is_none()).map(Block::words);
            let plain = |kind| Spec { kind, number: None, name: None };
            let spec = if Some(&text) == chorus.as_ref() {
                plain(SectionKind::Chorus)
            } else if count(i) > 1 && next.is_some() && next == chorus {
                plain(SectionKind::PreChorus)
            } else if count(i) == 1 && choruses >= 2 {
                plain(SectionKind::Bridge)
            } else {
                if !verses.contains(&text) {
                    verses.push(text.clone());
                }
                Spec { kind: SectionKind::Verse, number: Some(verses.iter().position(|v| *v == text).unwrap_or(0) as u32 + 1), name: None }
            };
            if Some(&text) == chorus.as_ref() {
                choruses += 1;
            }
            spec
        })
        .collect()
}

pub fn parse(text: &str) -> (Vec<Section>, Vec<String>) {
    let blocks = blocks_of(text);
    let specs = detect(&blocks);
    let mut sections: Vec<Section> = Vec::new();
    let mut keys: Vec<String> = Vec::new();
    let mut contents: Vec<String> = Vec::new();
    let mut arrangement = Vec::new();
    for (block, spec) in blocks.iter().zip(&specs) {
        let words = block.words();
        let key = if block.heading.is_some() || words.is_empty() { spec.key() } else { format!("{}#{words}", spec.key()) };
        let mut at = keys.iter().position(|k| *k == key);
        if at.is_none() && block.heading.is_some() && words.is_empty() {
            at = keys.iter().position(|k| k.starts_with(&spec.key()));
        }
        match at {
            None => {
                sections.push(Section { id: new_id(), kind: spec.kind, number: spec.number, name: spec.name.clone(), color: None, lyrics: block.lyrics() });
                keys.push(key);
                contents.push(words);
                arrangement.push(sections[sections.len() - 1].id.clone());
            }
            Some(i) => {
                if contents[i].is_empty() && !words.is_empty() {
                    sections[i].lyrics = block.lyrics();
                    contents[i] = words;
                }
                arrangement.push(sections[i].id.clone());
            }
        }
    }
    (sections, arrangement)
}

pub fn to_sheet(sections: &[Section], arrangement: &[String]) -> String {
    let mut seen: Vec<&str> = Vec::new();
    let order: Vec<&str> = arrangement.iter().map(String::as_str).chain(sections.iter().map(|s| s.id.as_str()).filter(|id| !arrangement.iter().any(|a| a == id))).collect();
    order
        .into_iter()
        .filter_map(|id| {
            let section = sections.iter().find(|s| s.id == id)?;
            let heading = format!("[{}]", crate::label_of(section));
            if seen.contains(&id) {
                return Some(heading);
            }
            seen.push(id);
            Some(format!("{heading}\n{}", section.slides().join("\n\n")))
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(sections: &[Section], order: &[String]) -> Vec<String> {
        order.iter().filter_map(|id| sections.iter().find(|s| s.id == *id)).map(Section::code).collect()
    }

    #[test]
    fn headings_name_the_parts_and_repeat_them() {
        let (sections, order) = parse("[Verse 1]\nOne\ntwo\n\n[Chorus]\nSing\n\n[Verse 2]\nThree\n\n[Chorus]");
        assert_eq!(codes(&sections, &order), ["V1", "C", "V2", "C"]);
        assert_eq!(sections.len(), 3);
    }

    #[test]
    fn unlabelled_paragraphs_are_guessed() {
        let (sections, order) = parse("One\nverse\n\nSing it\nloud\n\nTwo\nverse\n\nSing it\nloud");
        assert_eq!(codes(&sections, &order), ["V1", "C", "V2", "C"]);
    }

    #[test]
    fn blank_lines_inside_a_headed_part_start_new_slides() {
        let (sections, _) = parse("[Verse 1]\nOne\ntwo\n\nThree\nfour");
        assert_eq!(sections[0].slides(), ["One\ntwo", "Three\nfour"]);
    }

    #[test]
    fn a_sheet_survives_a_round_trip() {
        let (sections, order) = parse("[Verse 1]\nOne\n\n[Chorus (Refrain)]\nSing\n\n[Verse 1]");
        let again = parse(&to_sheet(&sections, &order));
        assert_eq!(codes(&again.0, &again.1), codes(&sections, &order));
        assert_eq!(sections[1].name.as_deref(), Some("Refrain"));
    }
}
