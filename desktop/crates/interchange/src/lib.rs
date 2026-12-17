mod chordpro;
mod chords;
mod detect;
mod draft;
mod easyworship;
mod export;
mod from_text;
mod headings;
mod openlp;
mod opensong;
mod parts;
mod paste;
mod propresenter;
mod protobuf;
mod rtf;
mod sheet;
mod songbeamer;
mod songselect;
mod sqlite_util;
mod text;

use protocol::model::{Section, SectionKind};

pub use detect::{fingerprint, read_named, read_path, Parsed, EXTENSIONS};
pub use draft::Draft;
pub use export::{render, safe_name, unique_name, write_zip, Format};
pub use from_text::plain_text;
pub use paste::{clean, Cleaned};
pub use sheet::{parse as parse_sheet, to_sheet};

pub fn label_of(section: &Section) -> String {
    if section.kind == SectionKind::Other {
        return section.name.clone().unwrap_or_else(|| "Part".into());
    }
    let heading = headings::Heading { kind: section.kind, number: section.number, name: None, repeat: 1 };
    let base = headings::label(&heading);
    match &section.name {
        Some(name) => format!("{base} ({name})"),
        None => base,
    }
}
