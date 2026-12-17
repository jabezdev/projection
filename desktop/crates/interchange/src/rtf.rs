use crate::text::windows_1252;

const SKIPPED: [&str; 9] = ["fonttbl", "colortbl", "stylesheet", "info", "pict", "generator", "expandedcolortbl", "listtable", "listoverridetable"];

pub fn to_text(rtf: &str) -> String {
    let mut out = String::new();
    let mut stack: Vec<(bool, usize)> = Vec::new();
    let mut skip = false;
    let mut unicode_skip = 1usize;
    let mut pending_skip = 0usize;
    let mut chars = rtf.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' => stack.push((skip, unicode_skip)),
            '}' => {
                if let Some((was_skipping, was_unicode)) = stack.pop() {
                    skip = was_skipping;
                    unicode_skip = was_unicode;
                }
            }
            '\\' => {
                let Some(next) = chars.next() else { break };
                match next {
                    '\\' | '{' | '}' => emit(&mut out, next, skip, &mut pending_skip),
                    '\'' => {
                        let hex: String = [chars.next(), chars.next()].into_iter().flatten().collect();
                        if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                            emit(&mut out, windows_1252(byte), skip, &mut pending_skip);
                        }
                    }
                    '*' => skip = true,
                    '~' => emit(&mut out, ' ', skip, &mut pending_skip),
                    '-' | '_' => emit(&mut out, '-', skip, &mut pending_skip),
                    '\n' | '\r' => emit(&mut out, '\n', skip, &mut pending_skip),
                    letter if letter.is_ascii_alphabetic() => {
                        let mut word = String::from(letter);
                        while let Some(&n) = chars.peek() {
                            if n.is_ascii_alphabetic() { word.push(n); chars.next(); } else { break; }
                        }
                        let mut number = String::new();
                        if chars.peek() == Some(&'-') { number.push('-'); chars.next(); }
                        while let Some(&n) = chars.peek() {
                            if n.is_ascii_digit() { number.push(n); chars.next(); } else { break; }
                        }
                        if chars.peek() == Some(&' ') { chars.next(); }
                        if SKIPPED.contains(&word.as_str()) { skip = true; }
                        match word.as_str() {
                            "par" | "line" | "sect" | "page" => emit(&mut out, '\n', skip, &mut pending_skip),
                            "tab" => emit(&mut out, ' ', skip, &mut pending_skip),
                            "emdash" => emit(&mut out, '\u{2014}', skip, &mut pending_skip),
                            "endash" => emit(&mut out, '\u{2013}', skip, &mut pending_skip),
                            "lquote" => emit(&mut out, '\u{2018}', skip, &mut pending_skip),
                            "rquote" => emit(&mut out, '\u{2019}', skip, &mut pending_skip),
                            "ldblquote" => emit(&mut out, '\u{201c}', skip, &mut pending_skip),
                            "rdblquote" => emit(&mut out, '\u{201d}', skip, &mut pending_skip),
                            "uc" => unicode_skip = number.parse().unwrap_or(1),
                            "u" => {
                                let value: i32 = number.parse().unwrap_or(63);
                                let code = if value < 0 { (value + 65536) as u32 } else { value as u32 };
                                emit(&mut out, char::from_u32(code).unwrap_or('?'), skip, &mut pending_skip);
                                pending_skip = unicode_skip;
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            '\r' | '\n' => {}
            other => emit(&mut out, other, skip, &mut pending_skip),
        }
    }
    out
}

fn emit(out: &mut String, c: char, skip: bool, pending_skip: &mut usize) {
    if *pending_skip > 0 && c != '\n' {
        *pending_skip -= 1;
        return;
    }
    if !skip {
        out.push(c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paragraphs_and_escapes_become_plain_text() {
        let rtf = r"{\rtf1\ansi\deff0{\fonttbl{\f0 Arial;}}{\colortbl;\red0\green0\blue0;}\pard\f0\fs60 Amazing grace\par How sweet the sound\par\par It\'92s \u8212? done\line end}";
        assert_eq!(to_text(rtf), "Amazing grace\nHow sweet the sound\n\nIt\u{2019}s \u{2014} done\nend");
    }

    #[test]
    fn presenter_style_rtf_keeps_its_lines() {
        let rtf = "{\\rtf1\\ansi\\ansicpg1252\\cocoartf1038\\cocoasubrtf360\n{\\fonttbl\\f0\\fnil\\fcharset0 ArialMT;}\n{\\colortbl;\\red255\\green255\\blue255;}\n{\\*\\listtable}\n\\pard\\tx560\\pardirnatural\\qc\n\n\\f0\\fs160 \\cf1 Amazing grace\\\nHow sweet the sound}";
        assert_eq!(to_text(rtf), "Amazing grace\nHow sweet the sound");
    }

    #[test]
    fn destinations_are_skipped() {
        assert_eq!(to_text(r"{\rtf1{\*\generator Foo;}{\info{\title X}}Hello}"), "Hello");
    }
}
