# 3. Content model: songs, slides and services

## 3.1 What a song is

### Option A: plain text with markers, one file per song
- **Who:** SongBeamer (`.sng`, slides by `---`/`--`/`--A`, `@` repeats, `##H` hide from line count, up to 4 languages line by line), OpenSong (XML; lines starting with space = lyrics, `.` = chords, `[V1] [C] [B] [P] [T]`, `||` forced break, `;` comments printed but not shown), SoftProjector (`Verse`/`Chorus`/`Slide` block titles in English and Russian; `&` continues a block over more slides), Worship.net (`<verse>` tag between slides; `[Chorus]` is shown literally), Cantara, Datasoul (`CHORUS_MARK`, `==` slide, `===` section), Church Presenter (`.song`, `2>`/`3>` second and third voice), SDB2 (one global XML; a line ≥50% spaces is a chord line; `[ ]` translation inline), OpenWorship (`.owl` / Open Lyric `.ol.md` with `ol:Verse 1` blocks, `[G]` chords, `ol:Config` with Structure `V1CV2C` and attachments), LyricDisplay (`.txt`/`.lrc` plus `.ldsong`).
- **Why:** portable, diffable, survives app death, easy to share by copying files. SongBeamer and SDB2 users keep songs in Git or any cloud folder.
- **Cost:** markup must be taught; bad markup can crash (SoftProjector help warns); search needs an index.

### Option B: database rows (song + parts/pages)
- **Who:** EasyWorship, MediaShout (SQLite since 7.4, remote/local failover), ProPresenter (presentation files in a library), OpenLP (title, alternate title, typed authors, topics, songbooks, verse order, linked audio, theme), Lyricue (`lyricMain` + `page` rows, each page = one screen), VideoPsalm (songbooks), SongShow Plus, ZionWorx, Crater (FTS5), Holyrics, Quelea, EpicWorship.

### Option C: structured slide document (song = presentation with groups)
- **ProPresenter:** a presentation contains **slide groups** (verse/chorus) and **Arrangements**; any slide can carry any elements.
- **FreeShow:** a "show" = slides that belong to reusable **Groups** (global groups V, C, B, Intro, Outro, Pre-Chorus, Tag, Break, custom, hidden `.`); editing a group updates every instance; several **Arrangements/layouts** reuse the slide pool.
- **G-Presenter, SoftPresenter (`.sppres` JSON with box positions), Proclaim (Song item + arrangements), WorshipTools.**
- Benefit: a song slide can be designed like any slide. Cost: lyrics become entangled with layout; reflow needs extra tools (ProPresenter Reflow Editor Ctrl+R; EasyWorship 8.1 Song Lyric Reflow at 1/2/4 lines or stanza).

### Option D: lyrics separated from slides (slides generated at show time)
- **Who:** Crater (each section one slide, long sections auto-shrink), Proclaim (lines per slide setting, shrink-to-fit or wrap), ZionWorx ("intelligent text layout engine" reflows when font size changes), VideoPsalm (max lines/characters/words per slide, even distribution on last two slides), SongBeamer (best font size up to 100 pt, separate max lines for projection and NDI), ProjectOn (split long segment in half by measuring render), LyricDisplay (line split target 60 chars, min 40, max 80; group short lines up to 2 per group).
- Benefit: one song fits any output (projector, lower third, phone). This is the foundation for per-output line limits (FreeShow output styles, SongBeamer NDI max lines).

### Section labels and keys
- Typical set: Verse n, Chorus, Pre-Chorus, Bridge, Tag, Intro, Outro, Ending, Interlude, plus Refrain, Vamp, Hook, Post-Chorus, Instrumental, Breakdown, Turnaround (G-Presenter, LyricDisplay 28 tags, SongBeamer adds Coda, Solo, Rap, Spoken Words, Descant).
- **Colours per label:** EasyWorship 7, G-Presenter, Quelea, ZionWorx, WorshipTools, SoftPresenter, Proclaim.
- **One-key jumps:**
  - OpenLP: `v`/`c`/`b`/`p`/`i`/`e`/`o` then a number within 350 ms.
  - Quelea: `1`–`9`, `C`, `B`, `P`, `T`, `I`, `O`.
  - PraiseBase: R/C chorus, P pre-chorus, B bridge, 1–4 verses.
  - SoftPresenter: home-row layout A S D F = Verse 1–4, C X Z = Chorus 1–3, B N M = Bridge 1–3, P T I E O; localised labels (Куплет, Припев, Strophe) map to the same keys.
  - LyricDisplay: Shift + letter; WorshipTools and Holyrics per label.
- **Multilingual label detection** on paste: G-Presenter ("Куплет 1"), Sermon (English, Russian, Ukrainian; "0." = chorus songbook convention), SongBeamer (German, Russian, Ukrainian).

### Arrangements / play order
| Approach | Products |
|---|---|
| Code string | OpenSong `V1 C V2 C B C`, SongPro `1C2C3C4CBCE`, OpenWorship `V1CV2C x2`, ProjectOn "v1 c1 v2", SongBeamer verse order + STOP marker |
| Drag-and-drop named arrangements | ProPresenter, FreeShow layouts, G-Presenter (switchable from remote, live slide stays), ZionWorx (default made on import), Proclaim (different order, lyrics and key per arrangement), MediaShout Arrange mode, WorshipTools (named order per service item) |
| Automatic chorus after each verse | SoftProjector (default), Holyrics "Hymnal order" per group, SoftPresenter "Chorus After Each Verse", Church Presenter per-song chorus repeat, Sermon (unlabelled paragraphs → verses with chorus between) |
| Reusable markers | LyricDisplay: write `[Chorus]` once, bare marker later repeats it; `[Chorus 2]` falls back if bare |
| Display of repeats | SoftPresenter merges a group sung twice in a row into one ×2 pill, later slides tagged AGAIN, up to 20 repeats |

### Multiple languages in a song
| Approach | Products |
|---|---|
| Two text regions | EasiSlides (top/bottom or interlaced; "As Region 2" style), PraiseBase (translation line, smaller italic, swap button), SoftPresenter (`--` line separates main and translation; own size and colour) |
| Line-by-line languages | SongBeamer (up to 4, hotkeys per language, stage "first language only"), OpenSong (`(L)` sections alternate style), Quelea (interleaved secondary translation; congregants pick a language on Mobile Lyrics; Microsoft Translator) |
| Separate lyric per language | Praisenter (a song holds several "lyrics"), Church Presenter (3–4 languages side by side, stacked or grid; per-output language order), Holyrics (original on one screen, translation on another) |
| Translation markers | LyricDisplay (`> text` lines; also auto-groups lines in brackets), FreeShow (`[#3:en]`), SDB2 (`[ ]`) |
| Machine translation | FreeShow (240+ languages, one click), Quelea (Microsoft Translator), Holyrics [Plan], OpenWorship (AI), Cloud of Worship (detects bracketed English glosses in Yoruba/Igbo/Hausa lyrics) |

### Song metadata
- Common: title, alternate title, author/words/music (typed authors in OpenLP and PraiseBase), copyright, CCLI number, publisher, year, key, capo, tempo/BPM, time signature, songbook + number, topics/tags/categories, notes.
- Unusual fields: PraiseBase quality flags (missing translation, missing images, bad segmentation); SongBeamer "Publisher OK" flag and warning for missing CCLI number; SDB2 drum notes and chord sequence; OpenSong three renameable user fields and "aka"; Holyrics streaming links and linked audio file; VideoPsalm icon per song from 120; Church Presenter alias shown instead of number.
- **Song numbers / hymnals** are first class in many non-US apps: SoftProjector (next number suggested), VideoPsalm ("soc204" finds songbook+number), Church Presenter (digits-only input searches numbers), Big Screen Song Reference field, SoftPresenter 15 downloadable songbooks (Russian, Ukrainian, Czech, Slovak, German, English).

### Bundled songs
- Large libraries: MediaShout 2,300+, SongPro 3,000+, EasiSlides 2,000–3,000 (v4), Worship Him 700+ public-domain hymns, EpicWorship 345 Nigerian songs (`naija.epc`), Show Slid ships Harpa Cristã, LyricDisplay 337 Open Hymnal hymns, G-Presenter 16 hymns with chords.
- Deliberately none: Praisenter, PraiseBase (4 songs) citing copyright.

## 3.2 Song entry and editing

| Pattern | Products |
|---|---|
| Paste text, blank line = new slide | EpicWorship, Crater raw view, OpenWorship-inno8 (~3 lines per slide auto-split), Worship.net "Generate from Line Breaks", G-Presenter Lyrics Flow, SoftPresenter New Song |
| Smart paste | LyricDisplay (detects stanza numbers, `[Refrain]` calls, strips chord lines, moves SongSelect footer into metadata, undo banner), Holyrics "Corrector" (strips punctuation), theopenpresenter AI Format ("never changes a word") |
| Whole song as text, with labels | FreeShow Text Editor, G-Presenter Edit All, ProjectOn Edit All Lyrics, SoftPresenter Edit Words (Ctrl+R), Crater raw/structured toggle Ctrl+M |
| Structured section cards | Crater, LyricDisplay `.ldsong` (role chip per line: Lyric, Translation, Stage only; Song check flags overflow), PraiseBase tree of parts and slides |
| Word-processor editor | VideoPsalm, Holyrics advanced editor, ProjectOn |
| Tree editor | Praisenter (drag nodes between songs) |
| Live edit while projecting | SongBeamer, VideoPsalm (editor and displayed verse synced), Lyricue quick-edit ("Save Copy" changes only this playlist), Quelea Quick Edit (Shift+Click), ProPresenter Quick Edit, OpenWorship-inno8 edit-verse modal |
| Bulk metadata grid | PraiseBase Metadata Editor (F9), Church Presenter Library Manager (with Compare translations) |
| Auto-capitalise sacred words | LyricDisplay (16 terms: Jesus, God, Lord, Holy Spirit…), Lyricue "Honourize", EasyWorship automatic capitalisation, FreeShow global capitaliser |
| Spell check | Quelea (7 locales), Worship Him (EN/ES/DE), SongPro, SongShow, Holyrics, Lyricue, FreeShow autocorrect |
| Library hygiene | duplicate finders (OpenLP, Holyrics merge history, FreeShow duplicate/empty remover), SoftPresenter `sp library tidy`, SoftPresenter notices files changed outside the app and never overwrites without asking |

## 3.3 Search

- **Ranking title first** is universal (G-Presenter, Crater, OpenWorship-inno8 weights 3/2/1, SDB2 double weight).
- **Engines:** SQLite FTS5 trigram (Crater: phrases, `-word`, OR, typo fallback, snippets), Lucene n-gram 1–25 (SDB2), Lucene (Praisenter), ICU locale sort (OpenSong).
- **Insensitive to punctuation/diacritics:** VideoPsalm (10 methods), ZionWorx, Quelea, WorshipTools.
- **Global search palettes:** Quelea Ctrl+K (2027 beta), FreeShow Ctrl+G, ProPresenter Ctrl+F across libraries.
- **Incremental "one result → load it":** PraiseBase F2.

## 3.4 What a service is

### Option A: flat ordered list ("schedule", "playlist", "order of service")
- Most apps. Item types usually: song, scripture, image/slideshow, video, audio, presentation (PPT/PDF), web page, countdown/timer, blank, custom text.
- Worship.net keeps it in memory only (no save). SDB2 doesn't save between sessions.

### Option B: list with headers/groups
- Collapsible titles/sections: Holyrics (dragging a collapsed title moves its children), G-Presenter named groups, ProPresenter headers, Lyricue sub-lists, SongBeamer sub-headings, FreeShow **Sections** (with notes and automatic section actions), WorshipTools F3 headers (not counted in Free's 15-item cap), MediaShout Comment cues, Proclaim groups.

### Option C: fixed phases
- **Proclaim:** Pre-service loop, Warm-Up, Service, Post-service loop; pre/post auto-advance by default.

### Option D: cues inside a script (theatre model)
- **MediaShout:** a script holds **cues** (song, Bible, text, media, Sermon Builder, Comment), cues hold **pages**, pages hold **objects**. Script Control plug-in: "after this cue play cue X", daily schedules, time triggers. Quick Cues on F4–F6. `.SC7` (references) vs `.SC7X` (self-contained).
- **Worship Him:** cue lists in tabs; one runs announcements while another is edited.

### Option E: flow with actions (programmable running order)
- **OpenWorship (indie) Presenting Flows:** lines can clear/show screens, "Next: Timeout", loops, "Jump to", keyboard events, trigger other lines, media control, send to one screen.
- **ProPresenter Timeline:** Slide, Media, Audio, Actions tracks, record clicks against audio, SMPTE follow.
- **FreeShow Timeline & Timecode** (LTC/MTC).

### Copy vs reference of library items
| Behaviour | Products |
|---|---|
| Schedule row is a copy, edit locally, "Reset to source" or "Save to Library" | Crater, Quelea option "copy song to schedule by default" |
| Edit asks: schedule copy or library | EasyWorship |
| Shared reference (editing changes all) | EpicWorship (deleting a song removes it everywhere), G-Presenter (duplicate presentation shares songs) |
| Linked copies that sync | Proclaim linked items (formerly clones) |
| Agenda edits may flow back to library | VideoPsalm (option protects songs) |

### Service files and portability
- **Self-contained packages:** OpenLP `.osz` (zip, JSON + media) vs `.oszl` lite; MediaShout `.SC7X`; ZionWorx `.zwp`; Crater `.craterschedule` (songs, themes, fonts; merge on open); EasiSlides schedule zip; Quelea `.qsch` (media embedded by default); SongBeamer export with `Songs` subfolder preferred over the global library; SoftPresenter `.sppack` (asks Replace/Keep both/Skip, treated as untrusted).
- **Missing items on open:** OpenLP imports missing songs from the service file; MediaShout Missing Media dialog; ProPresenter search paths for relinking.
- **Autosave and crash recovery:** Crater (autosave after a few seconds, last 10 versions, clean quit empties the working schedule, crash keeps it), SoftPresenter (no save button; failed saves retry and go to a "Not saved" folder), SongBeamer (backup after abnormal exit), Church Presenter, LyricDisplay (`.bak` per setlist).

### Templates and recurrence
- Playlist templates with placeholders: ProPresenter 7.10, FreeShow (placeholders auto-duplicate), Holyrics saved lists, SongPro read-only plan as template.
- Recurring services: Holyrics (rules like "every Sunday 19h", skip weeks, history kept), theopenpresenter categories with schedule and template project, WorshipTools Service Types (Free 1, Pro 5), Proclaim multiple service times.

### Timing in the service
- Target start times: Proclaim (red when conflicting, green/red on-track dot, estimated durations marked `~`), Holyrics (timeline of estimated starts), LyricDisplay `.ldsch` (planned start, ideal end, Start Reconciliation Wizard), Church Presenter Calendar Manager (run of show, cues relative to service start).
- Auto start at a time: EasiSlides Auto Start (up to 200 per schedule), ProPresenter Calendar, Holyrics scheduled tasks (1-minute warning with cancel), FreeShow scheduled actions.

### Live progress marking
- Church Presenter: red LIVE badge, "Left off" bar, shown rows greyed, Reset progress.
- Sermon: three marks: on screen, shown before, where you left a song; each song resumes at its last slide.
- FreeShow Focus Mode marks played items.

### Printing and export of the order
- Print order of service: OpenLP (with notes, play lengths), Quelea (with lyrics and chords, PDF), ProjectOn, SongPro, SoftProjector, OpenSong (lead sheets, capo chords), WorshipTools (2026), Lyricue PDF, LyricDisplay A4 PDF, Datasoul PDF/RTF.
- Copy as text: VideoPsalm "Copy agenda" (with CCLI numbers) for email.

## 3.5 Live insertion and one-offs
- OpenSong: `Q` adds a song, `S` a scripture after the current item during presentation.
- Quick text without a song: EpicWorship Quik-Text, SongBeamer Spontantext, ProjectOn "Send to Live".
- Session schedules: OpenWorship-inno8 adds on-the-fly songs to the schedule; PraiseBase History tab.
- Top layer over a running item: SongBeamer (timer, song, image over a running PowerPoint).

## Decision summary

| Decision | Options | Market leaning |
|---|---|---|
| Song storage | text file per song · DB rows · slide document · lyrics + generated slides | Commercial: DB/slide docs; indie & EU: text files; trend toward lyrics separate from layout so outputs can reflow |
| Arrangement | code string · named drag arrangements · auto chorus | Named arrangements, switchable live |
| Languages | regions · line-by-line · separate lyric per language | Per-output language choice growing |
| Service model | flat list · headers · fixed phases · cue script · programmable flow | Flat list with headers; pros add timelines |
| Item copy semantics | copy · reference · linked | Copy with explicit "save back" is safest |
| Portability | reference files · self-contained package | Self-contained package with media |
