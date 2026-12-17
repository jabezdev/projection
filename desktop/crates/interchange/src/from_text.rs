use crate::draft::Draft;
use crate::paste::{clean, Cleaned};
use crate::sheet;

pub fn draft_from_cleaned(cleaned: Cleaned, fallback_title: &str) -> Draft {
    let (sections, arrangement) = sheet::parse(&cleaned.sheet);
    let title = cleaned.title.filter(|t| !t.trim().is_empty()).unwrap_or_else(|| fallback_title.to_string());
    Draft { title, credits: cleaned.credits, key: cleaned.key, sections, arrangement, notes: cleaned.notes }
}

pub fn plain_text(text: &str, fallback_title: &str) -> Draft {
    draft_from_cleaned(clean(text), fallback_title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_text_file_becomes_a_song() {
        let draft = plain_text("Title: Grace\n\nVerse 1\nOne\ntwo\n\nChorus\nSing", "file");
        assert_eq!(draft.title, "Grace");
        assert_eq!(draft.sections.len(), 2);
        assert_eq!(draft.arrangement.len(), 2);
    }

    #[test]
    fn the_file_name_names_an_untitled_song() {
        assert_eq!(plain_text("Just\nwords", "My Song").title, "My Song");
    }
}
