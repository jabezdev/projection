mod bible;
mod books;
mod catalogue;
mod import;
mod passage;
mod red_letter;
mod reference;
mod search;
mod step;
mod store;
mod versification;

pub use bible::{Bible, BibleInfo, Verse};
pub use books::{book, books, Book};
pub use catalogue::{catalogue, catalogue_entry, CatalogueEntry};
pub use import::{import_bytes, import_file};
pub use passage::{passage, Passage, Slide};
pub use reference::{format_reference, parse_reference, Span};
pub use search::{search_bibles, SearchHit, SearchResults, SearchScope};
pub use step::{step_reference, SteppedPassage, VersePlace, VerseStep};
pub use store::Bibles;
pub use versification::{detect_versification, from_english, map_verse, to_english, Versification};

#[cfg(test)]
mod tests;
