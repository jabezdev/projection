use std::path::Path;

use roxmltree::Node;

use crate::package::Package;
use crate::xml::{attribute, child, descendants, parse};
use crate::Imported;

struct Line {
    text: String,
    heading: bool,
    page_break: bool,
}

pub fn read_docx(path: &Path) -> anyhow::Result<Imported> {
    let mut package = Package::open(path)?;
    let text = package.required("word/document.xml")?;
    let document = parse(&text)?;
    let lines: Vec<Line> = descendants(document.root_element(), "p").filter(|p| !p.ancestors().any(|a| a.tag_name().name() == "Fallback")).map(line).collect();
    let slides = group(lines);
    anyhow::ensure!(!slides.is_empty(), "This document has no text");
    Ok(Imported { slides, notes: String::new(), left_out: 0 })
}

fn collect(node: Node, out: &mut String, page_break: &mut bool) {
    for part in node.children().filter(|c| c.is_element()) {
        match part.tag_name().name() {
            "t" => out.push_str(part.text().unwrap_or_default()),
            "tab" => out.push(' '),
            "br" | "cr" => {
                if attribute(part, "type") == Some("page") {
                    *page_break = true;
                } else {
                    out.push('\n');
                }
            }
            "p" | "pPr" | "rPr" | "instrText" | "delText" | "Fallback" => {}
            _ => collect(part, out, page_break),
        }
    }
}

fn line(paragraph: Node) -> Line {
    let properties = child(paragraph, "pPr");
    let style = properties.and_then(|p| child(p, "pStyle")).and_then(|s| attribute(s, "val")).unwrap_or_default().to_ascii_lowercase();
    let mut text = String::new();
    let mut page_break = properties.is_some_and(|p| child(p, "pageBreakBefore").is_some());
    collect(paragraph, &mut text, &mut page_break);
    let heading = style.starts_with("heading") || style == "title" || style == "subtitle";
    Line { text: text.trim().to_string(), heading, page_break }
}

fn group(lines: Vec<Line>) -> Vec<String> {
    let mut slides = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut flush = |current: &mut Vec<String>| {
        if !current.is_empty() {
            slides.push(current.join("\n"));
            current.clear();
        }
    };
    for line in lines {
        if line.page_break || line.heading || line.text.is_empty() {
            flush(&mut current);
        }
        if !line.text.is_empty() {
            current.push(line.text);
        }
    }
    flush(&mut current);
    slides
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_blank_lines_and_page_breaks_start_new_slides() {
        let imported = read_docx(&crate::fixtures::document("order.docx")).unwrap();
        assert_eq!(imported.slides, vec!["Call to worship\nLeader: The Lord be with you\nPeople: And also with you".to_string(), "Let us pray".to_string(), "After the break".to_string()]);
    }

    #[test]
    fn a_document_without_words_is_refused() {
        let path = crate::fixtures::zip("blank.docx", &[("word/document.xml", "<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body/></w:document>".into())]);
        assert!(read_docx(&path).unwrap_err().to_string().contains("no text"));
    }
}
