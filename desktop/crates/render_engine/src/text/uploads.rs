use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use cosmic_text::fontdb::{Database, Source, ID};

use super::*;

static UPLOAD_DIR: OnceLock<PathBuf> = OnceLock::new();

pub const FONT_EXTENSIONS: [&str; 4] = ["ttf", "otf", "ttc", "otc"];

pub fn set_upload_dir(dir: PathBuf) {
    let _ = UPLOAD_DIR.set(dir);
}

pub fn is_font_file(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| FONT_EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

pub fn font_families(bytes: &[u8]) -> Vec<String> {
    let mut db = Database::new();
    let ids = db.load_font_source(Source::Binary(Arc::new(bytes.to_vec())));
    let mut names = family_names(&db, &ids);
    names.sort();
    names.dedup();
    names
}

fn family_names(db: &Database, ids: &[ID]) -> Vec<String> {
    ids.iter().filter_map(|id| db.face(*id)).filter_map(|face| face.families.first().map(|(name, _)| name.clone())).collect()
}

pub(super) fn load_uploads(system: &mut cosmic_text::FontSystem) {
    let Some(dir) = UPLOAD_DIR.get() else { return };
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| is_font_file(p)).collect();
    files.sort();
    for file in files {
        if let Ok(bytes) = std::fs::read(&file) {
            system.db_mut().load_font_data(bytes);
        }
    }
}

impl Fonts {
    pub fn add_font(&self, bytes: Vec<u8>) -> Vec<String> {
        let names = self.with(|system| {
            let ids = system.db_mut().load_font_source(Source::Binary(Arc::new(bytes)));
            family_names(system.db(), &ids)
        });
        self.forget_substitutes();
        names
    }

    pub fn remove_family(&self, family: &str) {
        self.with(|system| {
            let ids: Vec<ID> = system.db().faces().filter(|f| f.families.iter().any(|(n, _)| n.eq_ignore_ascii_case(family))).map(|f| f.id).collect();
            for id in ids {
                system.db_mut().remove_face(id);
            }
        });
        self.forget_substitutes();
    }

    pub fn families(&self) -> Vec<String> {
        let mut names: Vec<String> = self.with(|system| {
            system.db().faces().filter_map(|f| f.families.first().map(|(n, _)| n.clone())).filter(|n| n != ICON_FAMILY).collect()
        });
        names.sort_by_key(|n| n.to_lowercase());
        names.dedup();
        names
    }

    fn forget_substitutes(&self) {
        self.substitutes.lock().expect("font substitutes poisoned").clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ICONS: &[u8] = include_bytes!("../../assets/lucide/lucide.ttf");

    #[test]
    fn a_font_file_names_its_family_and_junk_names_nothing() {
        assert_eq!(font_families(ICONS), ["lucide"]);
        assert!(font_families(b"not a font at all").is_empty());
    }

    #[test]
    fn only_font_extensions_count() {
        assert!(is_font_file(Path::new("/a/Fancy.OTF")) && is_font_file(Path::new("x.ttf")));
        assert!(!is_font_file(Path::new("x.woff")) && !is_font_file(Path::new("x")));
    }

    #[test]
    fn an_added_font_can_be_chosen_and_removed_again() {
        let fonts = Fonts::load();
        assert!(fonts.families().iter().all(|n| n != "lucide"), "the icon font stays out of the picker");
        let names = fonts.add_font(ICONS.to_vec());
        assert_eq!(names, ["lucide"]);
        fonts.remove_family("lucide");
        assert!(!fonts.has_family("lucide"));
    }
}
