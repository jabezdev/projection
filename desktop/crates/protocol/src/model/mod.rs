mod chords;
mod credits;
mod cue;
mod edit;
mod id;
mod look;
mod media;
mod section;
mod service;
mod song;
mod song_extras;
mod template;
mod theme;

pub use chords::{format_inline_chords, is_chord, parse_inline_chords, strip_chords, ChordMark};
pub use credits::{Author, AuthorRole, Credits};
pub use cue::{CueEffect, CueEffects, CueTiming, CueUnit, EmphasisCue};
pub use edit::{diff_service, diff_song, section_label, Change, EditStep, ItemField, ServiceField, ServiceOp, SongField, SongOp};
pub use id::new_id;
pub use look::{preset_looks, Look, LookChanges, SongLook, LOOK_KEYS, STANDARD_LOOK};
pub use media::{MediaFile, MediaKind};
pub use section::split_slides;
pub use service::{Entry, ItemContent, Service, ServiceItem, SongItem};
pub use song::{Section, SectionKind, SectionPatch, Song, SongVersion};
pub use song_extras::{credits_caption, expand_auto_chorus, format_lrc_time, parse_lrc_time, EndSlide, EndSlideKind, LyricTiming, NamedArrangement, SongAudio, TitleSlide};
pub use theme::Theme;
pub use template::{ServiceTemplate, TemplatePart, DEFAULT_TEMPLATE_ID};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod template_tests;
