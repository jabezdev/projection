use anyhow::Result;
use protocol::model::{credits_caption, EndSlideKind, ItemContent, MediaKind, Service, ServiceItem};
use protocol::{LiveCue, LiveService, LiveSong, LiveSongAudio, SessionItem, SessionItemKind, StepTiming, SHADER_PREFIX};

use super::song_keys::song_keys;
use super::Repository;

impl Repository {
    pub fn resolve_service(&self, service: &Service) -> Result<LiveService> {
        let items = service.items.iter().map(|item| self.resolve_item(item)).collect::<Result<_>>()?;
        Ok(LiveService { service: service.clone(), items })
    }

    fn resolve_bg(&self, bg: Option<&str>) -> Result<Option<String>> {
        match bg {
            Some(shader) if shader.starts_with(SHADER_PREFIX) => Ok(Some(shader.to_string())),
            Some(id) if !id.is_empty() => Ok(self.media_file(id)?.and_then(|m| m.path)),
            _ => Ok(None),
        }
    }

    fn resolve_item(&self, item: &ServiceItem) -> Result<SessionItem> {
        let mut background = None;
        let mut song = None;
        let mut fallback_title = None;
        let kind = match &item.content {
            ItemContent::Song(song_item) => {
                let library = self.song(&song_item.song_id)?;
                let version = match &song_item.version_id {
                    Some(id) => self.song_version(id)?,
                    None => library.as_ref().map(|s| s.current.clone()),
                };
                match version {
                    Some(version) => {
                        let sourced = song_item.resolve_with_sources(&version);
                        let has_title_slide = version.title_slide.as_ref().is_some_and(|t| t.enabled);
                        let has_end_slide = version.end_slide.as_ref().is_some_and(|e| e.enabled);
                        let cues = LiveCue::place_offset(song_item.cues(&version), &sourced, u32::from(has_title_slide));
                        let sections: Vec<_> = sourced.into_iter().map(|(_, section)| section).collect();
                        let (title, credits, notes, languages, library_key, music) = library
                            .map(|s| (s.title, s.credits, s.notes, s.languages, s.key, s.music))
                            .unwrap_or_default();
                        let keys = song_keys(library_key.as_deref(), song_item.key.as_deref(), &sections);
                        let display_title = item.title.clone().filter(|t| !t.trim().is_empty()).unwrap_or_else(|| title.clone());
                        let mut steps = Vec::new();
                        let mut captions = Vec::new();
                        let mut line_languages = Vec::new();
                        let mut step_backgrounds = Vec::new();
                        let mut step_timings = Vec::new();

                        if let Some(ts) = version.title_slide.as_ref().filter(|t| t.enabled) {
                            let text = match ts.subtitle.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                                Some(sub) => format!("{display_title}\n{sub}"),
                                None => display_title.clone(),
                            };
                            let cap = if ts.show_credits { credits_caption(&credits) } else { String::new() };
                            steps.push(text);
                            captions.push(cap);
                            line_languages.push(Vec::new());
                            step_backgrounds.push(None);
                        }

                        for (entry_idx, section) in sections.iter().enumerate() {
                            let sec_bg = self.resolve_bg(section.background.as_deref())?;
                            let slides = section.slides();
                            let langs = section.slide_line_languages();
                            for (slide_idx, slide_text) in slides.into_iter().enumerate() {
                                let step_idx = steps.len() as u32;
                                if let Some(timing) = version
                                    .timings
                                    .iter()
                                    .find(|t| t.entry == entry_idx as u32 && t.slide == slide_idx as u32)
                                {
                                    step_timings.push(StepTiming { step: step_idx, at_ms: timing.at_ms });
                                }
                                steps.push(slide_text);
                                captions.push(String::new());
                                line_languages.push(langs.get(slide_idx).cloned().unwrap_or_default());
                                step_backgrounds.push(sec_bg.clone());
                            }
                        }

                        if let Some(es) = version.end_slide.as_ref().filter(|e| e.enabled) {
                            let (text, cap) = match es.kind {
                                EndSlideKind::Blank => (String::new(), String::new()),
                                EndSlideKind::Marker => (
                                    es.text.as_deref().map(str::trim).filter(|s| !s.is_empty()).unwrap_or("* * *").to_string(),
                                    String::new(),
                                ),
                                EndSlideKind::Title => (display_title.clone(), credits_caption(&credits)),
                            };
                            steps.push(text);
                            captions.push(cap);
                            line_languages.push(Vec::new());
                            step_backgrounds.push(None);
                        }

                        let captions = if captions.iter().all(String::is_empty) { Vec::new() } else { captions };
                        let line_languages = if line_languages.iter().all(Vec::is_empty) { Vec::new() } else { line_languages };
                        let step_backgrounds = if step_backgrounds.iter().all(Option::is_none) { Vec::new() } else { step_backgrounds };
                        let audio = match version.audio.as_ref() {
                            Some(audio) => self.media_file(&audio.media_id)?.and_then(|m| m.path).map(|path| LiveSongAudio {
                                path,
                                autoplay: audio.autoplay,
                                looping: audio.looping,
                                volume: audio.volume,
                                follow_lyrics: audio.follow_lyrics,
                            }),
                            None => None,
                        };
                        background = version.background.clone();
                        song = Some(LiveSong {
                            song_id: song_item.song_id.clone(),
                            version_id: version.id.clone(),
                            sections,
                            title,
                            credits,
                            cues,
                            look: version.look.clone(),
                            notes,
                            languages,
                            key: keys.play,
                            source_key: keys.source,
                            music: music.filter(|m| !m.is_empty()),
                            audio,
                            step_timings,
                            step_backgrounds,
                            has_title_slide,
                            has_end_slide,
                        });
                        SessionItemKind::Text { steps, parallel: Vec::new(), captions, line_languages }
                    }
                    None => SessionItemKind::text(Vec::new()),
                }
            }
            ItemContent::Text { steps } => SessionItemKind::text(steps.clone()),
            ItemContent::Media { media_id, options } => {
                let media = self.media_file(media_id)?;
                let path = media.as_ref().and_then(|m| m.path.clone()).unwrap_or_default();
                match media.map(|m| m.kind) {
                    Some(MediaKind::Video) => SessionItemKind::Video { path, options: options.clone() },
                    Some(MediaKind::Audio) => SessionItemKind::Audio { path, options: options.clone() },
                    _ => SessionItemKind::Image { path, options: options.clone() },
                }
            }
            ItemContent::Presentation { media_id, slides, sections } => {
                let source = match media_id {
                    Some(id) => self.media_file(id)?.and_then(|m| m.path),
                    None => None,
                };
                let path = slides.first().cloned().or(source).unwrap_or_default();
                SessionItemKind::Presentation { path, slides: slides.clone(), sections: sections.clone() }
            }
            ItemContent::Capture { options, source, inputs } => match (inputs.first(), source) {
                (Some(first), _) => SessionItemKind::Capture { source: first.source.clone(), options: first.options.clone(), inputs: inputs.clone() },
                (None, Some(source)) => SessionItemKind::Capture { source: source.clone(), options: options.clone(), inputs: Vec::new() },
                (None, None) => SessionItemKind::text(Vec::new()),
            },
            ItemContent::Scripture { reference, translation, parallel, .. } => {
                let found = bible::passage(&self.bibles, reference, translation, parallel.as_deref());
                fallback_title = Some(match &found.warning {
                    Some(warning) => format!("{} — {warning}", found.title),
                    None => found.title.clone(),
                });
                let (steps, parallel, captions) = found.slides.into_iter().map(|s| (s.text, s.parallel, s.caption)).fold((Vec::new(), Vec::new(), Vec::new()), |mut acc, (t, p, c)| {
                    acc.0.push(t);
                    acc.1.push(p);
                    acc.2.push(c);
                    acc
                });
                let parallel = if parallel.iter().all(String::is_empty) { Vec::new() } else { parallel };
                SessionItemKind::Text { steps, parallel, captions, line_languages: Vec::new() }
            }
            ItemContent::Header => SessionItemKind::Section {},
        };
        background = self.resolve_bg(item.background.as_deref().or(background.as_deref()))?;
        let title = item.title.clone().filter(|t| !t.trim().is_empty()).or(fallback_title).or_else(|| song.as_ref().and_then(|s: &LiveSong| self.song(&s.song_id).ok().flatten().map(|s| s.title)));
        Ok(SessionItem { id: item.id.clone(), title, kind, song, background })
    }
}
