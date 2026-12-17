use super::{parse_inline_chords, strip_chords, ChordMark, Section, SectionKind};

impl Section {
    pub fn slides(&self) -> Vec<String> {
        split_slides(&strip_chords(&self.lyrics))
    }

    pub fn effective_chords(&self) -> Vec<ChordMark> {
        if !self.chords.is_empty() {
            return self.chords.clone();
        }
        parse_inline_chords(&self.lyrics).1
    }

    pub fn slide_chords(&self, slide: usize) -> Vec<ChordMark> {
        self.effective_chords().into_iter().filter(|c| c.slide as usize == slide).collect()
    }

    pub fn slide_line_languages(&self) -> Vec<Vec<String>> {
        let slides = self.slides();
        if self.line_languages.is_empty() {
            return vec![Vec::new(); slides.len()];
        }
        let mut cursor = 0usize;
        slides
            .iter()
            .map(|slide| {
                let count = slide.lines().count();
                let langs: Vec<String> = (0..count)
                    .map(|i| self.line_languages.get(cursor + i).cloned().unwrap_or_default())
                    .collect();
                cursor += count;
                if langs.iter().all(|l| l.is_empty()) { Vec::new() } else { langs }
            })
            .collect()
    }

    pub fn note_for_slide(&self, slide: usize) -> Option<&str> {
        self.slide_notes
            .get(slide)
            .map(String::as_str)
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .or_else(|| if slide == 0 { self.notes.as_deref().map(str::trim).filter(|n| !n.is_empty()) } else { None })
    }

    pub fn code(&self) -> String {
        let prefix = match self.kind {
            SectionKind::Verse => "V".to_string(),
            SectionKind::PreChorus => "PC".to_string(),
            SectionKind::Chorus => "C".to_string(),
            SectionKind::Bridge => "BR".to_string(),
            SectionKind::Intro => "I".to_string(),
            SectionKind::Outro => "O".to_string(),
            SectionKind::Tag => "T".to_string(),
            SectionKind::Other => self.name.as_deref().and_then(|n| n.trim().chars().next()).map(|c| c.to_uppercase().collect()).unwrap_or_else(|| "P".into()),
        };
        format!("{prefix}{}", self.number.map(|n| n.to_string()).unwrap_or_default())
    }

    pub fn color(&self) -> &str {
        if let Some(color) = self.color.as_deref().filter(|c| !c.is_empty()) {
            return color;
        }
        match self.kind {
            SectionKind::Verse => "#4f91e8",
            SectionKind::Chorus => "#e76774",
            SectionKind::PreChorus => "#efa34a",
            SectionKind::Bridge => "#aa84df",
            SectionKind::Intro => "#50c6d6",
            SectionKind::Outro => "#ddbd53",
            SectionKind::Tag => "#79c56b",
            SectionKind::Other => "#a3a8b2",
        }
    }
}

pub fn split_slides(lyrics: &str) -> Vec<String> {
    let text = lyrics.replace("\r\n", "\n").replace('\r', "\n");
    let mut slides = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in text.split('\n') {
        if line.trim().is_empty() {
            if !current.is_empty() {
                slides.push(current.join("\n"));
                current.clear();
            }
        } else {
            current.push(line.trim());
        }
    }
    if !current.is_empty() {
        slides.push(current.join("\n"));
    }
    slides
}
