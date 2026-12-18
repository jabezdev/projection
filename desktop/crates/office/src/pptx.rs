use std::collections::HashMap;
use std::path::Path;

use roxmltree::Node;

use crate::package::Package;
use crate::xml::{attribute, child, clean, descendants, named, parse};
use crate::Imported;

const SKIPPED: [&str; 5] = ["sldNum", "dt", "ftr", "hdr", "sldImg"];

pub fn read_pptx(path: &Path) -> anyhow::Result<Imported> {
    let mut package = Package::open(path)?;
    let order = slide_order(&mut package)?;
    let mut imported = Imported::default();
    let mut notes = Vec::new();
    let mut position = 0;
    for slide in order {
        let text = package.required(&slide)?;
        let document = parse(&text)?;
        if attribute(document.root_element(), "show") == Some("0") {
            continue;
        }
        position += 1;
        let words = slide_text(document.root_element());
        if words.is_empty() {
            imported.left_out += 1;
        } else {
            imported.slides.push(words);
        }
        if let Some(note) = notes_of(&mut package, &slide)? {
            notes.push(format!("Slide {position}: {note}"));
        }
    }
    imported.notes = notes.join("\n\n");
    Ok(imported)
}

fn relations(package: &mut Package, name: &str) -> anyhow::Result<Vec<(String, String, String)>> {
    let (folder, file) = name.rsplit_once('/').unwrap_or(("", name));
    let Some(text) = package.text(&format!("{folder}/_rels/{file}.rels"))? else { return Ok(Vec::new()) };
    let document = parse(&text)?;
    Ok(descendants(document.root_element(), "Relationship")
        .filter_map(|r| Some((attribute(r, "Id")?.to_string(), attribute(r, "Type")?.to_string(), resolve(folder, attribute(r, "Target")?))))
        .collect())
}

fn resolve(folder: &str, target: &str) -> String {
    if let Some(absolute) = target.strip_prefix('/') {
        return absolute.to_string();
    }
    let mut parts: Vec<&str> = folder.split('/').filter(|p| !p.is_empty()).collect();
    for piece in target.split('/') {
        match piece {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn slide_order(package: &mut Package) -> anyhow::Result<Vec<String>> {
    let targets: HashMap<String, String> = relations(package, "ppt/presentation.xml")?.into_iter().map(|(id, _, target)| (id, target)).collect();
    let text = package.required("ppt/presentation.xml")?;
    let document = parse(&text)?;
    let order: Vec<String> = descendants(document.root_element(), "sldId")
        .filter_map(|slide| slide.attributes().find(|a| a.name() == "id" && a.namespace().is_some_and(|n| n.ends_with("/relationships"))))
        .filter_map(|id| targets.get(id.value()).cloned())
        .collect();
    anyhow::ensure!(!order.is_empty(), "This presentation has no slides");
    Ok(order)
}

fn notes_of(package: &mut Package, slide: &str) -> anyhow::Result<Option<String>> {
    let Some((.., target)) = relations(package, slide)?.into_iter().find(|(_, kind, _)| kind.ends_with("/notesSlide")) else { return Ok(None) };
    let Some(text) = package.text(&target)? else { return Ok(None) };
    let document = parse(&text)?;
    let words = shapes_text(document.root_element(), |kind| kind == Some("body"));
    Ok(Some(words).filter(|w| !w.is_empty()))
}

fn placeholder<'a>(shape: Node<'a, '_>) -> Option<&'a str> {
    let ph = descendants(shape, "nvPr").flat_map(|nv| named(nv, "ph")).next()?;
    Some(attribute(ph, "type").unwrap_or("body"))
}

fn paragraph(node: Node) -> String {
    let mut text = String::new();
    for part in node.children().filter(|c| c.is_element()) {
        match part.tag_name().name() {
            "r" | "fld" => text.extend(named(part, "t").filter_map(|t| t.text())),
            "br" => text.push('\n'),
            _ => {}
        }
    }
    text
}

fn lines_of(shape: Node) -> Vec<String> {
    descendants(shape, "p").map(paragraph).filter(|line| !line.trim().is_empty()).collect()
}

fn shapes_text(root: Node, keep: impl Fn(Option<&str>) -> bool) -> String {
    let Some(tree) = descendants(root, "spTree").next() else { return String::new() };
    let mut titles = Vec::new();
    let mut others = Vec::new();
    collect(tree, &keep, &mut titles, &mut others);
    clean(&titles.into_iter().chain(others).collect::<Vec<_>>().join("\n"))
}

fn collect(group: Node, keep: &impl Fn(Option<&str>) -> bool, titles: &mut Vec<String>, others: &mut Vec<String>) {
    for shape in group.children().filter(|c| c.is_element()) {
        match shape.tag_name().name() {
            "grpSp" => collect(shape, keep, titles, others),
            "sp" | "graphicFrame" => {
                let kind = placeholder(shape);
                if kind.is_some_and(|k| SKIPPED.contains(&k)) || !keep(kind) {
                    continue;
                }
                let lines = lines_of(shape);
                if matches!(kind, Some("title" | "ctrTitle")) {
                    titles.extend(lines);
                } else {
                    others.extend(lines);
                }
            }
            _ => {}
        }
    }
}

fn slide_text(root: Node) -> String {
    let body = child(root, "cSld").unwrap_or(root);
    shapes_text(body, |_| true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slides_come_in_deck_order_with_titles_first_and_without_hidden_or_footer_text() {
        let imported = read_pptx(&crate::fixtures::deck("order.pptx")).unwrap();
        assert_eq!(imported.slides, vec!["Opening".to_string(), "Title wins\nSecond in order\nTwo lines".to_string()]);
        assert_eq!(imported.left_out, 1, "the slide with no words is counted, the hidden one is not");
    }

    #[test]
    fn speaker_notes_are_numbered_by_visible_slide() {
        let imported = read_pptx(&crate::fixtures::deck("notes.pptx")).unwrap();
        assert_eq!(imported.notes, "Slide 2: Remember to pray");
    }

    #[test]
    fn a_file_that_is_not_a_deck_is_refused_with_a_reason() {
        let path = crate::fixtures::zip("empty.pptx", &[("hello.txt", "hi".into())]);
        assert!(read_pptx(&path).unwrap_err().to_string().contains("ppt/presentation.xml"));
    }

    #[test]
    fn targets_resolve_against_the_part_folder() {
        assert_eq!(resolve("ppt/slides", "../notesSlides/n.xml"), "ppt/notesSlides/n.xml");
        assert_eq!(resolve("ppt", "slides/s.xml"), "ppt/slides/s.xml");
        assert_eq!(resolve("ppt", "/ppt/slides/s.xml"), "ppt/slides/s.xml");
    }
}
