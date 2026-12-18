use serde::{Deserialize, Serialize};

use crate::bible::Bible;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Versification {
    #[default]
    English,
    Synodal,
    Vulgate,
    Hebrew,
}

impl Versification {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::English => "english",
            Self::Synodal => "synodal",
            Self::Vulgate => "vulgate",
            Self::Hebrew => "hebrew",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "english" | "kjv" | "nrsv" | "protestant" => Some(Self::English),
            "synodal" | "russian" | "lxx" | "orthodox" => Some(Self::Synodal),
            "vulgate" | "catholic" | "drb" => Some(Self::Vulgate),
            "hebrew" | "masoretic" | "luther" | "german" => Some(Self::Hebrew),
            _ => None,
        }
    }
}

const EXODUS: u8 = 1;
const PSALMS: u8 = 18;
const SONG: u8 = 21;
const ISAIAH: u8 = 22;
const HOSEA: u8 = 27;
const JOEL: u8 = 28;
const JONAH: u8 = 31;
const MALACHI: u8 = 38;
const THIRD_JOHN: u8 = 63;
const REVELATION: u8 = 65;

const PSALM_SUPERSCRIPTIONS: &[(u16, u16)] = &[
    (3, 1), (4, 1), (5, 1), (6, 1), (7, 1), (8, 1), (9, 1),
    (12, 1), (13, 1), (18, 1), (19, 1), (20, 1), (21, 1), (22, 1),
    (30, 1), (31, 1), (34, 1), (36, 1), (38, 1), (39, 1), (40, 1),
    (41, 1), (42, 1), (44, 1), (45, 1), (46, 1), (47, 1), (48, 1),
    (49, 1), (51, 2), (52, 2), (53, 1), (54, 2), (55, 1), (56, 1),
    (57, 1), (58, 1), (59, 1), (60, 2), (61, 1), (62, 1), (63, 1),
    (64, 1), (65, 1), (67, 1), (68, 1), (69, 1), (70, 1), (75, 1),
    (76, 1), (77, 1), (80, 1), (81, 1), (83, 1), (84, 1), (85, 1),
    (88, 1), (89, 1), (92, 1), (102, 1), (108, 1), (140, 1), (142, 1),
];

fn psalm_title_offset(english_psalm: u16) -> u16 {
    PSALM_SUPERSCRIPTIONS.iter().find(|&&(p, _)| p == english_psalm).map_or(0, |&(_, off)| off)
}

pub fn detect_versification(bible: &Bible) -> Versification {
    let ps_len = |c: u16| bible.chapter(PSALMS, c).last().map_or(0, |v| v.verse);
    let ps22 = ps_len(22);
    let ps23 = ps_len(23);
    let ps50 = ps_len(50);
    let ps51 = ps_len(51);
    let ps113 = ps_len(113);
    let ps114 = ps_len(114);
    let ps115 = ps_len(115);

    let lxx_psalms = (ps22 == 6 && ps23 >= 9)
        || (ps113 >= 24 && ps114 == 9 && ps115 == 10)
        || (ps50 == 21 && ps51 <= 12);

    if lxx_psalms {
        let rev12 = bible.chapter(REVELATION, 12).last().map_or(0, |v| v.verse);
        let jn3 = bible.chapter(THIRD_JOHN, 1).last().map_or(0, |v| v.verse);
        let ps3 = ps_len(3);
        if rev12 >= 18 || jn3 >= 15 || ps3 == 9 {
            return Versification::Synodal;
        }
        return Versification::Vulgate;
    }

    let joel_chapters = bible.last_chapter(JOEL);
    let mal_chapters = bible.last_chapter(MALACHI);
    let hebrew_markers = usize::from(joel_chapters == 4)
        + usize::from(mal_chapters == 3)
        + usize::from(ps51 == 21)
        + usize::from(ps_len(3) == 9);
    if hebrew_markers >= 2 {
        return Versification::Hebrew;
    }

    Versification::English
}

pub fn map_verse(from: Versification, to: Versification, book: u8, chapter: u16, verse: u16) -> (u8, u16, u16) {
    if from == to {
        return (book, chapter, verse);
    }
    let (eb, ec, ev) = to_english(from, book, chapter, verse);
    from_english(to, eb, ec, ev)
}

pub fn to_english(scheme: Versification, book: u8, chapter: u16, verse: u16) -> (u8, u16, u16) {
    match scheme {
        Versification::English => (book, chapter, verse),
        Versification::Synodal => synodal_to_english(book, chapter, verse),
        Versification::Vulgate => vulgate_to_english(book, chapter, verse),
        Versification::Hebrew => hebrew_to_english(book, chapter, verse),
    }
}

pub fn from_english(scheme: Versification, book: u8, chapter: u16, verse: u16) -> (u8, u16, u16) {
    match scheme {
        Versification::English => (book, chapter, verse),
        Versification::Synodal => english_to_synodal(book, chapter, verse),
        Versification::Vulgate => english_to_vulgate(book, chapter, verse),
        Versification::Hebrew => english_to_hebrew(book, chapter, verse),
    }
}

fn lxx_psalm_to_english(chapter: u16, verse: u16, has_titles: bool) -> (u16, u16) {
    let (eng_c, raw_v) = match chapter {
        1..=8 => (chapter, verse),
        9 => {
            if verse <= 21 {
                (9, verse)
            } else {
                (10, verse - 21)
            }
        }
        10..=112 => (chapter + 1, verse),
        113 => {
            if verse <= 8 {
                (114, verse)
            } else {
                (115, verse - 8)
            }
        }
        114 => (116, verse),
        115 => (116, verse + 9),
        116..=145 => (chapter + 1, verse),
        146 => (147, verse),
        147 => (147, verse + 11),
        _ => (chapter, verse),
    };
    let eng_v = if has_titles && eng_c != 10 && eng_c != 114 && eng_c != 115 && eng_c != 116 && eng_c != 147 {
        let off = psalm_title_offset(eng_c);
        raw_v.saturating_sub(off).max(1)
    } else {
        raw_v
    };
    (eng_c, eng_v)
}

fn english_psalm_to_lxx(chapter: u16, verse: u16, has_titles: bool) -> (u16, u16) {
    let shifted_v = if has_titles && chapter != 10 && chapter != 114 && chapter != 115 && chapter != 116 && chapter != 147 {
        verse + psalm_title_offset(chapter)
    } else {
        verse
    };
    match chapter {
        1..=8 => (chapter, shifted_v),
        9 => (9, shifted_v),
        10 => (9, verse + 21),
        11..=113 => (chapter - 1, shifted_v),
        114 => (113, verse),
        115 => (113, verse + 8),
        116 => {
            if verse <= 9 {
                (114, verse)
            } else {
                (115, verse - 9)
            }
        }
        117..=146 => (chapter - 1, shifted_v),
        147 => {
            if verse <= 11 {
                (146, verse)
            } else {
                (147, verse - 11)
            }
        }
        _ => (chapter, shifted_v),
    }
}

fn synodal_to_english(book: u8, chapter: u16, verse: u16) -> (u8, u16, u16) {
    match book {
        PSALMS => {
            let (c, v) = lxx_psalm_to_english(chapter, verse, true);
            (book, c, v)
        }
        EXODUS => match (chapter, verse) {
            (21, 37) => (book, 22, 1),
            (22, v) => (book, 22, v + 1),
            _ => (book, chapter, verse),
        },
        JONAH => match (chapter, verse) {
            (2, 1) => (book, 1, 17),
            (2, v) if v > 1 => (book, 2, v - 1),
            _ => (book, chapter, verse),
        },
        SONG => match (chapter, verse) {
            (7, 1) => (book, 6, 13),
            (7, v) if v > 1 => (book, 7, v - 1),
            _ => (book, chapter, verse),
        },
        THIRD_JOHN => match (chapter, verse) {
            (1, 15) => (book, 1, 14),
            _ => (book, chapter, verse),
        },
        REVELATION => match (chapter, verse) {
            (12, 18) => (book, 13, 1),
            _ => (book, chapter, verse),
        },
        _ => (book, chapter, verse),
    }
}

fn english_to_synodal(book: u8, chapter: u16, verse: u16) -> (u8, u16, u16) {
    match book {
        PSALMS => {
            let (c, v) = english_psalm_to_lxx(chapter, verse, true);
            (book, c, v)
        }
        EXODUS => match (chapter, verse) {
            (22, 1) => (book, 21, 37),
            (22, v) if v > 1 => (book, 22, v - 1),
            _ => (book, chapter, verse),
        },
        JONAH => match (chapter, verse) {
            (1, 17) => (book, 2, 1),
            (2, v) => (book, 2, v + 1),
            _ => (book, chapter, verse),
        },
        SONG => match (chapter, verse) {
            (6, 13) => (book, 7, 1),
            (7, v) => (book, 7, v + 1),
            _ => (book, chapter, verse),
        },
        _ => (book, chapter, verse),
    }
}

fn vulgate_to_english(book: u8, chapter: u16, verse: u16) -> (u8, u16, u16) {
    match book {
        PSALMS => {
            let (c, v) = lxx_psalm_to_english(chapter, verse, false);
            (book, c, v)
        }
        _ => (book, chapter, verse),
    }
}

fn english_to_vulgate(book: u8, chapter: u16, verse: u16) -> (u8, u16, u16) {
    match book {
        PSALMS => {
            let (c, v) = english_psalm_to_lxx(chapter, verse, false);
            (book, c, v)
        }
        _ => (book, chapter, verse),
    }
}

fn hebrew_to_english(book: u8, chapter: u16, verse: u16) -> (u8, u16, u16) {
    match book {
        PSALMS => {
            let off = psalm_title_offset(chapter);
            (book, chapter, verse.saturating_sub(off).max(1))
        }
        EXODUS => match (chapter, verse) {
            (21, 37) => (book, 22, 1),
            (22, v) => (book, 22, v + 1),
            _ => (book, chapter, verse),
        },
        ISAIAH => match (chapter, verse) {
            (8, 23) => (book, 9, 1),
            (9, v) => (book, 9, v + 1),
            _ => (book, chapter, verse),
        },
        HOSEA => match (chapter, verse) {
            (2, 1) => (book, 1, 10),
            (2, 2) => (book, 1, 11),
            (2, v) if v > 2 => (book, 2, v - 2),
            _ => (book, chapter, verse),
        },
        JOEL => match (chapter, verse) {
            (3, v) => (book, 2, v + 27),
            (4, v) => (book, 3, v),
            _ => (book, chapter, verse),
        },
        JONAH => match (chapter, verse) {
            (2, 1) => (book, 1, 17),
            (2, v) if v > 1 => (book, 2, v - 1),
            _ => (book, chapter, verse),
        },
        MALACHI => match (chapter, verse) {
            (3, v) if v >= 19 => (book, 4, v - 18),
            _ => (book, chapter, verse),
        },
        SONG => match (chapter, verse) {
            (7, 1) => (book, 6, 13),
            (7, v) if v > 1 => (book, 7, v - 1),
            _ => (book, chapter, verse),
        },
        _ => (book, chapter, verse),
    }
}

fn english_to_hebrew(book: u8, chapter: u16, verse: u16) -> (u8, u16, u16) {
    match book {
        PSALMS => {
            let off = psalm_title_offset(chapter);
            (book, chapter, verse + off)
        }
        EXODUS => match (chapter, verse) {
            (22, 1) => (book, 21, 37),
            (22, v) if v > 1 => (book, 22, v - 1),
            _ => (book, chapter, verse),
        },
        ISAIAH => match (chapter, verse) {
            (9, 1) => (book, 8, 23),
            (9, v) if v > 1 => (book, 9, v - 1),
            _ => (book, chapter, verse),
        },
        HOSEA => match (chapter, verse) {
            (1, 10) => (book, 2, 1),
            (1, 11) => (book, 2, 2),
            (2, v) => (book, 2, v + 2),
            _ => (book, chapter, verse),
        },
        JOEL => match (chapter, verse) {
            (2, v) if v >= 28 => (book, 3, v - 27),
            (3, v) => (book, 4, v),
            _ => (book, chapter, verse),
        },
        JONAH => match (chapter, verse) {
            (1, 17) => (book, 2, 1),
            (2, v) => (book, 2, v + 1),
            _ => (book, chapter, verse),
        },
        MALACHI => match (chapter, verse) {
            (4, v) => (book, 3, v + 18),
            _ => (book, chapter, verse),
        },
        SONG => match (chapter, verse) {
            (6, 13) => (book, 7, 1),
            (7, v) => (book, 7, v + 1),
            _ => (book, chapter, verse),
        },
        _ => (book, chapter, verse),
    }
}
