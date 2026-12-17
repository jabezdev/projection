use base64::Engine;
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

use protocol::model::{Author, SectionKind};

use crate::draft::{non_empty, Draft};
use crate::headings;
use crate::parts::{build, Part};
use crate::protobuf;
use crate::rtf;

pub struct Group {
    pub id: String,
    pub name: String,
    pub slides: Vec<String>,
}

pub fn from_groups(title: String, groups: Vec<Group>, order: &[String], authors: &str, copyright_year: Option<u16>, mut draft: Draft) -> Draft {
    let parts: Vec<Part> = groups
        .into_iter()
        .map(|group| {
            let slides: Vec<String> = group.slides.iter().map(|s| s.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")).filter(|s| !s.is_empty()).collect();
            let (kind, number, name) = match headings::parse(&group.name, true) {
                Some(h) if h.kind != SectionKind::Other => (h.kind, h.number, None),
                Some(h) => (SectionKind::Other, None, h.name),
                None => (SectionKind::Other, None, non_empty(&group.name)),
            };
            Part { code: group.id.to_lowercase(), kind, number, name, lyrics: slides.join("\n\n") }
        })
        .collect();
    let order: Vec<String> = order.iter().map(|o| o.to_lowercase()).collect();
    let (sections, arrangement) = build(parts, &order);
    draft.title = title;
    draft.sections = sections;
    draft.arrangement = arrangement;
    if !authors.trim().is_empty() {
        draft.credits.authors = authors.split([',', '|']).filter_map(non_empty).map(|name| Author { name, role: None }).collect();
    }
    draft.credits.year = copyright_year.filter(|y| *y > 0).or(draft.credits.year);
    draft
}

fn attr(element: &BytesStart, name: &str) -> Option<String> {
    let value = element.try_get_attribute(name).ok().flatten()?;
    value.normalized_value(quick_xml::XmlVersion::Implicit1_0).ok().map(|v| v.into_owned())
}

fn decode_rtf(encoded: &str) -> String {
    let compact: String = encoded.split_whitespace().collect();
    let bytes = base64::engine::general_purpose::STANDARD.decode(compact).unwrap_or_default();
    rtf::to_text(&crate::text::decode(&bytes))
}

pub fn parse_pro6(xml: &str, fallback_title: &str) -> anyhow::Result<Draft> {
    let mut reader = Reader::from_str(xml);
    let mut draft = Draft::default();
    let mut title = None;
    let mut groups: Vec<Group> = Vec::new();
    let mut arrangements: Vec<(Vec<String>, bool)> = Vec::new();
    let mut in_arrangement = false;
    let mut slide_texts: Vec<String> = Vec::new();
    let mut rtf_open = false;
    let mut id_open = false;
    let mut buffer = String::new();
    let (mut authors, mut year) = (String::new(), None);
    let mut seen_root = false;
    loop {
        match reader.read_event()? {
            Event::Start(e) | Event::Empty(e) => {
                let name = e.local_name().as_ref().to_string();
                match name.as_str() {
                    "RVPresentationDocument" => {
                        seen_root = true;
                        title = attr(&e, "CCLISongTitle").and_then(|t| non_empty(&t));
                        authors = attr(&e, "CCLIAuthor").unwrap_or_default();
                        year = attr(&e, "CCLICopyrightYear").and_then(|y| y.trim().parse().ok());
                        draft.credits.publisher = attr(&e, "CCLIPublisher").and_then(|p| non_empty(&p));
                        draft.credits.ccli = attr(&e, "CCLISongNumber").and_then(|n| non_empty(&n)).filter(|n| n != "0");
                    }
                    "RVSlideGrouping" => groups.push(Group { id: attr(&e, "uuid").unwrap_or_default(), name: attr(&e, "name").unwrap_or_default(), slides: Vec::new() }),
                    "RVDisplaySlide" => slide_texts.clear(),
                    "RVSongArrangement" => {
                        arrangements.push((Vec::new(), false));
                        in_arrangement = true;
                    }
                    "NSString" => {
                        let ivar = attr(&e, "rvXMLIvarName").unwrap_or_default();
                        rtf_open = ivar == "RTFData";
                        id_open = in_arrangement && ivar.is_empty();
                        buffer.clear();
                    }
                    _ => {}
                }
            }
            Event::Text(t) => buffer.push_str(&t.xml10_content()),
            Event::CData(t) => buffer.push_str(&t.xml10_content()),
            Event::End(e) => match e.local_name().as_ref() {
                "NSString" => {
                    if rtf_open {
                        let text = decode_rtf(&buffer);
                        if !text.trim().is_empty() {
                            slide_texts.push(text);
                        }
                    } else if id_open {
                        if let Some(last) = arrangements.last_mut() {
                            last.0.push(buffer.trim().to_string());
                        }
                    }
                    rtf_open = false;
                    id_open = false;
                }
                "RVDisplaySlide" => {
                    if let (Some(group), Some(text)) = (groups.last_mut(), slide_texts.first()) {
                        group.slides.push(text.clone());
                    }
                }
                "RVSongArrangement" => in_arrangement = false,
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }
    anyhow::ensure!(seen_root, "not a ProPresenter 6 file (no RVPresentationDocument)");
    let order = arrangements.into_iter().next().map(|a| a.0).unwrap_or_default();
    let title = title.unwrap_or_else(|| fallback_title.to_string());
    Ok(from_groups(title, groups, &order, &authors, year, draft))
}

fn uuid_of(bytes: &[u8], field: u32) -> String {
    protobuf::first(bytes, field).and_then(|u| protobuf::string(u, 1)).unwrap_or_default()
}

fn slide_text(cue: &[u8]) -> Option<String> {
    for action in protobuf::all(cue, 10) {
        let slide = protobuf::first(action, 23).and_then(|s| protobuf::first(s, 2)).and_then(|p| protobuf::first(p, 1));
        for element in slide.map(|s| protobuf::all(s, 1)).unwrap_or_default() {
            let text = protobuf::first(element, 1).and_then(|g| protobuf::first(g, 13)).and_then(|t| protobuf::first(t, 5));
            if let Some(text) = text.map(|b| rtf::to_text(&crate::text::decode(b))).filter(|t| !t.trim().is_empty()) {
                return Some(text);
            }
        }
    }
    None
}

pub fn parse_pro7(bytes: &[u8], fallback_title: &str) -> anyhow::Result<Draft> {
    let name = protobuf::string(bytes, 3);
    anyhow::ensure!(name.is_some() || protobuf::first(bytes, 13).is_some(), "not a ProPresenter 7 file");
    let cues: Vec<(String, Option<String>)> = protobuf::all(bytes, 13).into_iter().map(|c| (uuid_of(c, 1), slide_text(c))).collect();
    let groups: Vec<Group> = protobuf::all(bytes, 12)
        .into_iter()
        .map(|g| {
            let group = protobuf::first(g, 1).unwrap_or_default();
            let slides = protobuf::all(g, 2).into_iter().filter_map(|u| protobuf::string(u, 1)).filter_map(|id| cues.iter().find(|(cue, _)| *cue == id).and_then(|(_, text)| text.clone())).collect();
            Group { id: uuid_of(group, 1), name: protobuf::string(group, 2).unwrap_or_default(), slides }
        })
        .collect();
    let selected = uuid_of(bytes, 10);
    let arrangements = protobuf::all(bytes, 11);
    let chosen = arrangements.iter().find(|a| uuid_of(a, 1) == selected).or(arrangements.first());
    let order: Vec<String> = chosen.map(|a| protobuf::all(a, 3).into_iter().filter_map(|u| protobuf::string(u, 1)).collect()).unwrap_or_default();
    let mut draft = Draft::default();
    let ccli = protobuf::first(bytes, 14);
    let ccli_title = ccli.and_then(|c| protobuf::string(c, 3));
    let authors = ccli.and_then(|c| protobuf::string(c, 1)).unwrap_or_default();
    draft.credits.publisher = ccli.and_then(|c| protobuf::string(c, 4));
    draft.credits.ccli = ccli.and_then(|c| protobuf::number(c, 6)).filter(|n| *n > 0).map(|n| n.to_string());
    let year = ccli.and_then(|c| protobuf::number(c, 5)).and_then(|y| u16::try_from(y).ok());
    let title = name.or(ccli_title).unwrap_or_else(|| fallback_title.to_string());
    Ok(from_groups(title, groups, &order, &authors, year, draft))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protobuf::put;

    fn uuid(id: &str) -> Vec<u8> {
        let mut out = Vec::new();
        put(&mut out, 1, id.as_bytes());
        out
    }

    fn cue(id: &str, text: &str) -> Vec<u8> {
        let rtf = format!("{{\\rtf1\\ansi {text}}}");
        let mut text_msg = Vec::new();
        put(&mut text_msg, 5, rtf.as_bytes());
        let mut graphic = Vec::new();
        put(&mut graphic, 13, &text_msg);
        let mut element = Vec::new();
        put(&mut element, 1, &graphic);
        let mut slide = Vec::new();
        put(&mut slide, 1, &element);
        let mut presentation = Vec::new();
        put(&mut presentation, 1, &slide);
        let mut slide_type = Vec::new();
        put(&mut slide_type, 2, &presentation);
        let mut action = Vec::new();
        put(&mut action, 23, &slide_type);
        let mut out = Vec::new();
        put(&mut out, 1, &uuid(id));
        put(&mut out, 10, &action);
        out
    }

    fn group(id: &str, name: &str, cues: &[&str]) -> Vec<u8> {
        let mut g = Vec::new();
        put(&mut g, 1, &uuid(id));
        put(&mut g, 2, name.as_bytes());
        let mut out = Vec::new();
        put(&mut out, 1, &g);
        for c in cues {
            put(&mut out, 2, &uuid(c));
        }
        out
    }

    #[test]
    fn a_pro7_presentation_gives_groups_and_the_selected_arrangement() {
        let mut file = Vec::new();
        put(&mut file, 3, b"How Great");
        put(&mut file, 13, &cue("c1", "The splendor\\par of a King"));
        put(&mut file, 13, &cue("c2", "How great is our God"));
        put(&mut file, 12, &group("g1", "Verse 1", &["c1"]));
        put(&mut file, 12, &group("g2", "Chorus", &["c2"]));
        let mut arrangement = Vec::new();
        put(&mut arrangement, 1, &uuid("a1"));
        put(&mut arrangement, 2, b"Default");
        for g in ["g1", "g2", "g2"] {
            put(&mut arrangement, 3, &uuid(g));
        }
        put(&mut file, 11, &arrangement);
        put(&mut file, 10, &uuid("a1"));
        let mut ccli = Vec::new();
        put(&mut ccli, 1, b"Chris Tomlin, Ed Cash");
        ccli.extend_from_slice(&[0x30, 0xC7, 0x84, 0x1A]);
        put(&mut file, 14, &ccli);
        let draft = parse_pro7(&file, "x").unwrap();
        assert_eq!(draft.title, "How Great");
        assert_eq!(draft.sections.iter().map(|s| s.code()).collect::<Vec<_>>(), ["V1", "C1"]);
        assert_eq!(draft.sections[0].lyrics, "The splendor\nof a King");
        assert_eq!(draft.arrangement.len(), 3);
        assert_eq!(draft.credits.authors.len(), 2);
        assert!(draft.credits.ccli.is_some());
    }

    #[test]
    fn garbage_is_not_a_presentation() {
        assert!(parse_pro7(&[0xFF, 0xFF], "x").is_err());
        assert!(parse_pro7(b"", "x").is_err());
    }

    #[test]
    fn a_pro6_document_gives_groups_and_arrangement() {
        let rtf = base64::engine::general_purpose::STANDARD.encode(r"{\rtf1\ansi Amazing grace\par How sweet}");
        let xml = format!(
            r#"<RVPresentationDocument CCLISongTitle="Amazing Grace" CCLIAuthor="John Newton" CCLICopyrightYear="1779" CCLISongNumber="22025"><array rvXMLIvarName="groups"><RVSlideGrouping name="Verse 1" uuid="U1"><array rvXMLIvarName="slides"><RVDisplaySlide><array rvXMLIvarName="displayElements"><RVTextElement><NSString rvXMLIvarName="RTFData">{rtf}</NSString></RVTextElement></array></RVDisplaySlide></array></RVSlideGrouping></array><array rvXMLIvarName="arrangements"><RVSongArrangement name="A"><array rvXMLIvarName="groupIDs"><NSString>U1</NSString><NSString>U1</NSString></array></RVSongArrangement></array></RVPresentationDocument>"#
        );
        let draft = parse_pro6(&xml, "x").unwrap();
        assert_eq!((draft.title.as_str(), draft.credits.ccli.as_deref(), draft.credits.year), ("Amazing Grace", Some("22025"), Some(1779)));
        assert_eq!(draft.sections[0].lyrics, "Amazing grace\nHow sweet");
        assert_eq!(draft.arrangement.len(), 2);
        assert!(parse_pro6("<html/>", "x").is_err());
    }
}
