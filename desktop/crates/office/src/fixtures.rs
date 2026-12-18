use std::io::Write;
use std::path::PathBuf;

pub fn zip(name: &str, files: &[(&str, String)]) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("palto-office-tests-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join(name);
    let mut writer = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    for (entry, text) in files {
        writer.start_file(*entry, zip::write::SimpleFileOptions::default()).unwrap();
        writer.write_all(text.as_bytes()).unwrap();
    }
    writer.finish().unwrap();
    path
}

const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

fn shape(kind: Option<&str>, lines: &[&str]) -> String {
    let placeholder = kind.map(|k| format!("<p:ph type=\"{k}\"/>")).unwrap_or_default();
    let paragraphs: String = lines.iter().map(|l| format!("<a:p><a:r><a:t>{l}</a:t></a:r></a:p>")).collect();
    format!("<p:sp><p:nvSpPr><p:cNvPr id=\"1\" name=\"s\"/><p:cNvSpPr/><p:nvPr>{placeholder}</p:nvPr></p:nvSpPr><p:txBody>{paragraphs}</p:txBody></p:sp>")
}

fn slide(hidden: bool, shapes: &[String]) -> String {
    let show = if hidden { " show=\"0\"" } else { "" };
    format!("<p:sld xmlns:a=\"{A}\" xmlns:p=\"{P}\"{show}><p:cSld><p:spTree>{}</p:spTree></p:cSld></p:sld>", shapes.concat())
}

fn notes(text: &str) -> String {
    format!("<p:notes xmlns:a=\"{A}\" xmlns:p=\"{P}\"><p:cSld><p:spTree>{}{}</p:spTree></p:cSld></p:notes>", shape(Some("sldImg"), &["picture"]), shape(Some("body"), &[text]))
}

fn relations(items: &[(&str, &str, &str)]) -> String {
    let rows: String = items.iter().map(|(id, kind, target)| format!("<Relationship Id=\"{id}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/{kind}\" Target=\"{target}\"/>")).collect();
    format!("<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{rows}</Relationships>")
}

pub fn deck(name: &str) -> PathBuf {
    let presentation = format!("<p:presentation xmlns:p=\"{P}\" xmlns:r=\"{R}\"><p:sldIdLst><p:sldId id=\"256\" r:id=\"rId2\"/><p:sldId id=\"257\" r:id=\"rId1\"/><p:sldId id=\"258\" r:id=\"rId3\"/><p:sldId id=\"259\" r:id=\"rId4\"/></p:sldIdLst></p:presentation>");
    zip(name, &[
        ("ppt/presentation.xml", presentation),
        ("ppt/_rels/presentation.xml.rels", relations(&[("rId1", "slide", "slides/slide1.xml"), ("rId2", "slide", "slides/slide2.xml"), ("rId3", "slide", "slides/slide3.xml"), ("rId4", "slide", "/ppt/slides/slide4.xml")])),
        ("ppt/slides/slide1.xml", slide(false, &[shape(None, &["Second in order", "Two lines"]), shape(Some("title"), &["Title wins"]), shape(Some("sldNum"), &["7"])])),
        ("ppt/slides/slide2.xml", slide(false, &[shape(Some("ctrTitle"), &["Opening"])])),
        ("ppt/slides/slide3.xml", slide(true, &[shape(None, &["Hidden"])])),
        ("ppt/slides/slide4.xml", slide(false, &[])),
        ("ppt/slides/_rels/slide1.xml.rels", relations(&[("rId1", "notesSlide", "../notesSlides/notesSlide1.xml")])),
        ("ppt/notesSlides/notesSlide1.xml", notes("Remember to pray")),
    ])
}

fn paragraph(style: Option<&str>, break_page: bool, text: &str) -> String {
    let properties = style.map(|s| format!("<w:pPr><w:pStyle w:val=\"{s}\"/></w:pPr>")).unwrap_or_default();
    let page = if break_page { "<w:r><w:br w:type=\"page\"/></w:r>" } else { "" };
    let run = if text.is_empty() { String::new() } else { format!("<w:r><w:t>{text}</w:t></w:r>") };
    format!("<w:p>{properties}{page}{run}</w:p>")
}

pub fn document(name: &str) -> PathBuf {
    let body = [
        paragraph(Some("Heading1"), false, "Call to worship"),
        paragraph(None, false, "Leader: The Lord be with you"),
        paragraph(None, false, "People: And also with you"),
        paragraph(None, false, ""),
        paragraph(None, false, "Let us pray"),
        paragraph(None, true, ""),
        paragraph(None, false, "After the break"),
    ]
    .concat();
    zip(name, &[("word/document.xml", format!("<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>{body}</w:body></w:document>"))])
}
