mod archive;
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
mod location;
mod parts;
mod package;
mod paste;
mod propresenter;
mod protobuf;
mod relocate;
mod restore;
mod rtf;
mod sheet;
mod songbeamer;
mod songselect;
mod sqlite_util;
mod text;
mod theme_file;

use protocol::model::{Section, SectionKind};

pub use location::{check_target, move_data, resolve as resolve_location, write_pointer, Location, Moved, Source as LocationSource, PORTABLE_FOLDER, PORTABLE_MARKER};
pub use restore::{apply_pending as apply_restore, cancel as cancel_restore, is_staged as restore_staged, stage as stage_restore, Applied as AppliedRestore, Staged as StagedRestore, SETTINGS_FILES};
pub use relocate::rewrite_folder;
pub use archive::{hex, sha256_file};
pub use detect::{fingerprint, read_named, read_path, Parsed, EXTENSIONS};
pub use draft::Draft;
pub use export::{render, safe_name, unique_name, write_zip, Format};
pub use from_text::plain_text;
pub use package::{media_ids, open as open_package, theme_ids, write as write_package, Manifest, Opened, PackedMedia, Source as PackageSource, Summary as PackageSummary};
pub use paste::{clean, Cleaned};
pub use theme_file::{fonts_of, read as read_theme_file, write as write_theme_file, Imported as ImportedTheme};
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
