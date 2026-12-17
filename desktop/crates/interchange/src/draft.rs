use protocol::model::{new_id, Credits, Section, Song, SongVersion};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Draft {
    pub title: String,
    pub credits: Credits,
    pub key: Option<String>,
    pub sections: Vec<Section>,
    pub arrangement: Vec<String>,
    pub notes: Vec<String>,
}

impl Draft {
    pub fn has_lyrics(&self) -> bool {
        self.sections.iter().any(|s| !s.lyrics.trim().is_empty())
    }

    pub fn into_song(self) -> anyhow::Result<Song> {
        anyhow::ensure!(self.has_lyrics(), "the song has no lyrics");
        let title = Some(self.title.trim().to_string()).filter(|t| !t.is_empty()).unwrap_or_else(|| "Untitled".into());
        let current = SongVersion { id: new_id(), number: 1, sections: self.sections, arrangement: self.arrangement, background: None, cues: Vec::new(), look: None };
        Ok(Song { id: new_id(), title, archived: false, credits: self.credits, key: self.key, tags: Vec::new(), current })
    }
}

pub fn non_empty(text: &str) -> Option<String> {
    Some(text.trim().to_string()).filter(|t| !t.is_empty())
}

pub fn year_in(text: &str) -> Option<u16> {
    let digits: Vec<char> = text.chars().collect();
    digits.windows(4).find_map(|w| {
        let word: String = w.iter().collect();
        let year: u16 = word.parse().ok()?;
        ((1500..=2100).contains(&year) && w.iter().all(char::is_ascii_digit)).then_some(year)
    })
}
