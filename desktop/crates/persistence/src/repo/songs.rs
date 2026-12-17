use anyhow::{anyhow, Context, Result};
use protocol::model::{
    new_id, EmphasisCue, EndSlide, LyricTiming, NamedArrangement, Section, Song, SongAudio, SongLook, SongMusic, SongVersion, TitleSlide,
};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use protocol::sync::RecordKind as Kind;

use super::Repository;

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VersionBody {
    sections: Vec<Section>,
    arrangement: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    background: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    cues: Vec<EmphasisCue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    look: Option<SongLook>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    audio: Option<SongAudio>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    timings: Vec<LyricTiming>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    arrangements: Vec<NamedArrangement>,
    #[serde(default, skip_serializing_if = "is_false")]
    auto_chorus: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    title_slide: Option<TitleSlide>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    end_slide: Option<EndSlide>,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct SongMeta {
    #[serde(skip_serializing_if = "Option::is_none")]
    notes: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    languages: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    music: Option<SongMusic>,
}

impl Repository {
    pub(super) fn song_meta_table(&self) -> Result<()> {
        self.conn
            .execute("CREATE TABLE IF NOT EXISTS song_meta (song_id TEXT PRIMARY KEY, body TEXT NOT NULL)", [])
            .context("create song_meta")?;
        Ok(())
    }

    pub(super) fn write_song_meta(&self, song: &Song) -> Result<()> {
        self.song_meta_table()?;
        if song.notes.is_none() && song.languages.is_empty() && song.music.is_none() {
            self.conn.execute("DELETE FROM song_meta WHERE song_id = ?1", params![song.id])?;
            return Ok(());
        }
        let body = serde_json::to_string(&SongMeta { notes: song.notes.clone(), languages: song.languages.clone(), music: song.music.clone() })?;
        self.conn
            .execute(
                "INSERT INTO song_meta(song_id, body) VALUES (?1, ?2) ON CONFLICT(song_id) DO UPDATE SET body = ?2",
                params![song.id, body],
            )
            .context("save song meta")?;
        Ok(())
    }

    fn read_song_meta(&self, song_id: &str) -> Result<SongMeta> {
        self.song_meta_table()?;
        let body: Option<String> = self
            .conn
            .query_row("SELECT body FROM song_meta WHERE song_id = ?1", params![song_id], |row| row.get(0))
            .optional()
            .context("get song meta")?;
        match body {
            Some(raw) => Ok(serde_json::from_str(&raw).unwrap_or_default()),
            None => Ok(SongMeta::default()),
        }
    }

    pub fn insert_song(&self, song: &Song, now_ms: i64) -> Result<()> {
        self.insert_version(&song.id, &song.current)?;
        self.conn
            .execute(
                "INSERT INTO song(id, title, archived, credits, key, tags, current_version, updated_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    song.id,
                    song.title,
                    song.archived,
                    serde_json::to_string(&song.credits)?,
                    song.key,
                    serde_json::to_string(&song.tags)?,
                    song.current.id,
                    now_ms
                ],
            )
            .context("insert song")?;
        self.write_song_meta(song)?;
        self.mark_dirty(Kind::Song, &song.id)
    }

    pub fn save_song(&self, song: &Song, now_ms: i64) -> Result<Song> {
        self.atomic(|| {
            let before = self.song(&song.id)?.ok_or_else(|| anyhow!("song {} not found", song.id))?;
            let saved = self.write_song(song, now_ms)?;
            self.record_song_edit(&before, &saved, now_ms)?;
            Ok(saved)
        })
    }

    pub(super) fn write_song(&self, song: &Song, now_ms: i64) -> Result<Song> {
        self.update_song_details(song, now_ms)?;
        let current = self.edit_song_content(&song.id, song.current.clone(), now_ms)?;
        Ok(Song { current, ..song.clone() })
    }

    pub fn update_song_details(&self, song: &Song, now_ms: i64) -> Result<()> {
        let affected = self
            .conn
            .execute(
                "UPDATE song SET title = ?2, archived = ?3, credits = ?4, key = ?5, tags = ?6, updated_at_ms = ?7 WHERE id = ?1",
                params![song.id, song.title, song.archived, serde_json::to_string(&song.credits)?, song.key, serde_json::to_string(&song.tags)?, now_ms],
            )
            .context("update song")?;
        if affected == 0 {
            return Err(anyhow!("song {} not found", song.id));
        }
        self.write_song_meta(song)?;
        self.mark_dirty(Kind::Song, &song.id)
    }

    pub fn edit_song_content(&self, song_id: &str, content: SongVersion, now_ms: i64) -> Result<SongVersion> {
        let current = self.song(song_id)?.ok_or_else(|| anyhow!("song {song_id} not found"))?.current;
        let mut version = SongVersion { id: current.id.clone(), number: current.number, ..content };
        if version.same_content(&current) {
            return Ok(current);
        }
        if self.version_is_pinned(&current.id)? {
            version.id = new_id();
            version.number = self.last_version_number(song_id)? + 1;
            self.insert_version(song_id, &version)?;
            self.conn.execute("UPDATE song SET current_version = ?2 WHERE id = ?1", params![song_id, version.id])?;
        } else {
            self.conn.execute("UPDATE song_version SET body = ?2 WHERE id = ?1", params![version.id, body_json(&version)?])?;
        }
        self.conn.execute("UPDATE song SET updated_at_ms = ?2 WHERE id = ?1", params![song_id, now_ms])?;
        self.mark_dirty(Kind::Song, song_id)?;
        Ok(version)
    }

    pub fn song(&self, id: &str) -> Result<Option<Song>> {
        let row = self
            .conn
            .query_row(
                "SELECT id, title, archived, credits, key, tags, current_version FROM song WHERE id = ?1",
                params![id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, bool>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, Option<String>>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, String>(6)?,
                    ))
                },
            )
            .optional()
            .context("get song")?;
        let Some((id, title, archived, credits, key, tags, current)) = row else { return Ok(None) };
        let current = self.song_version(&current)?.ok_or_else(|| anyhow!("song {id} has no current version"))?;
        let meta = self.read_song_meta(&id)?;
        Ok(Some(Song {
            id,
            title,
            archived,
            credits: serde_json::from_str(&credits)?,
            key,
            tags: serde_json::from_str(&tags)?,
            notes: meta.notes,
            languages: meta.languages,
            music: meta.music,
            current,
        }))
    }

    pub fn list_library(&self, include_archived: bool) -> Result<Vec<Song>> {
        let mut statement = self.conn.prepare("SELECT id FROM song WHERE archived = 0 OR ?1 ORDER BY title COLLATE NOCASE, id")?;
        let ids = statement.query_map(params![include_archived], |row| row.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        ids.iter().filter_map(|id| self.song(id).transpose()).collect()
    }

    pub fn song_version(&self, id: &str) -> Result<Option<SongVersion>> {
        let row = self
            .conn
            .query_row("SELECT id, number, body FROM song_version WHERE id = ?1", params![id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, u32>(1)?, row.get::<_, String>(2)?))
            })
            .optional()
            .context("get song version")?;
        let Some((id, number, body)) = row else { return Ok(None) };
        let body: VersionBody = serde_json::from_str(&body).context("decode song version")?;
        Ok(Some(SongVersion {
            id,
            number,
            sections: body.sections,
            arrangement: body.arrangement,
            background: body.background,
            cues: body.cues,
            look: body.look,
            audio: body.audio,
            timings: body.timings,
            arrangements: body.arrangements,
            auto_chorus: body.auto_chorus,
            title_slide: body.title_slide,
            end_slide: body.end_slide,
        }))
    }

    pub(super) fn insert_version(&self, song_id: &str, version: &SongVersion) -> Result<()> {
        self.conn
            .execute(
                "INSERT INTO song_version(id, song_id, number, body) VALUES (?1, ?2, ?3, ?4)",
                params![version.id, song_id, version.number, body_json(version)?],
            )
            .context("insert song version")?;
        Ok(())
    }

    fn last_version_number(&self, song_id: &str) -> Result<u32> {
        Ok(self.conn.query_row("SELECT COALESCE(MAX(number), 0) FROM song_version WHERE song_id = ?1", params![song_id], |row| row.get(0))?)
    }

    pub(super) fn version_is_pinned(&self, version_id: &str) -> Result<bool> {
        Ok(self.conn.query_row("SELECT EXISTS(SELECT 1 FROM service_item WHERE version_id = ?1)", params![version_id], |row| row.get(0))?)
    }
}

pub(super) fn body_json(version: &SongVersion) -> Result<String> {
    let body = VersionBody {
        sections: version.sections.clone(),
        arrangement: version.arrangement.clone(),
        background: version.background.clone(),
        cues: version.cues.clone(),
        look: version.look.clone(),
        audio: version.audio.clone(),
        timings: version.timings.clone(),
        arrangements: version.arrangements.clone(),
        auto_chorus: version.auto_chorus,
        title_slide: version.title_slide.clone(),
        end_slide: version.end_slide.clone(),
    };
    Ok(serde_json::to_string(&body)?)
}
