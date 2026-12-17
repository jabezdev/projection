# Branch `group-05-song-model`

## Goal

Add the Group 5 song model foundations as optional fields in `protocol::model` and Convex, wired end to end through SQLite persistence, service resolution, slide fitting, `core_engine`, native wgpu projection and confidence rendering, the desktop Song Editor, the operator Lyrics column, and the web library editor, without breaking released wire formats or altering the settled control-window layout.

## Features covered

- **Chords in lyrics** ([research/features/chords.md](research/features/chords.md)) — **built**: optional `Section.chords` (`ChordMark`), inline ChordPro `[G]` parsing/formatting in desktop and web editors, OpenLyrics `<chord name="..."/>` import, defensive chord stripping on audience projection and OBS feed, and aligned chord rendering above lyrics on the confidence screen (toggled via `OutputConfig.confidenceChords`).
- **Multilingual lyrics (language per line)** ([research/features/multilingual-lyrics.md](research/features/multilingual-lyrics.md)) — **built**: optional `Song.languages` and `Section.lineLanguages`, inline `> text` and `>code: text` markers in editors, stacked primary + secondary (78% size, italic, softened opacity) rendering on projection, primary-only toggle on confidence (`OutputConfig.confidencePrimaryOnly`), and language-preserving splits in the slide fitter.
- **Song and slide notes** ([research/features/song-notes.md](research/features/song-notes.md)) — **built**: optional `Song.notes`, `Section.notes`, and `Section.slideNotes`, inline `// note` parsing/formatting plus Song Notes inputs in desktop and web editors, OpenLyrics `<comment>` import, confidence screen rendering (toggled via `OutputConfig.confidenceNotes`), and muted inline notes in the operator Lyrics column. Never shown on audience projection or OBS.
- **Timed lyrics** ([research/features/timed-lyrics.md](research/features/timed-lyrics.md)) — **built**: optional `SongVersion.timings` (`LyricTiming { entry, slide, atMs }`) resolved to `LiveSong.step_timings` (preserving title-slide offset and slide-fitter splits), LRC `mm:ss.cc` paste/import and live tap-timing UI in the Song Editor Setup tab, and reactive audio-driven slide advance in `core_engine` that respects manual operator jumps.
- **Attached audio** ([research/features/song-audio.md](research/features/song-audio.md)) — **built**: optional `SongVersion.audio` (`SongAudio { mediaId, autoplay, looping, volume, followLyrics }`) resolved to `LiveSong.audio`, audio library picker and options in the Song Editor Setup tab, optional autoplay on the music layer in `core_engine`, one-click "Play track" button in the song's `ItemBar` strip, and library media deletion protection.
- **Per-song and per-section backgrounds** ([research/features/song-backgrounds.md](research/features/song-backgrounds.md)) — **built**: existing `SongVersion.background` extended with optional `Section.background` (and `SectionPatch.background`), resolved into `LiveSong.step_backgrounds`, live per-step background switching with restoration to the song default in `core_engine`, preloading in `media_plan`, media deletion protection, and per-section background picker in the Song Editor.
- **Repeats stored as references and auto-chorus** ([research/features/auto-chorus.md](research/features/auto-chorus.md), [research/decisions/03-content-model.md](research/decisions/03-content-model.md)) — **built**: existing `SongVersion.arrangement` references extended with optional `SongVersion.autoChorus` (non-destructive primary chorus interleaving after verses), optional `SongVersion.arrangements` (`NamedArrangement`), and optional `SongItem.arrangementId`, with controls in `OrderBar`, Setup tab, `SongItemEditor`, and web `SongOrder`.
- **Title and end slides** ([research/features/title-and-end-slides.md](research/features/title-and-end-slides.md)) — **built**: optional `SongVersion.titleSlide` (subtitle and formatted credits caption) and `SongVersion.endSlide` (`blank`, `marker`, or `title`), resolved with accurate step offsets for emphasis cues, timings, OBS feed section names, confidence groups (`TTL` / `END`), slide fitting, and operator `SongCard` rows.
- **Song section labels** ([research/features/song-sections.md](research/features/song-sections.md)) — **built**: multilingual heading recognition (Spanish, German, Russian, Tagalog/Filipino, French, English) in both desktop `sheet.ts` and `web/shared/src/sections.ts`, while preserving the 8 wire `SectionKind` variants for compatibility with released clients and `desktop/fixtures/sections.json`.

## What was built

- **Protocol & shared edit engine**:
  - `desktop/crates/protocol/src/model/chords.rs`, `song_extras.rs`, `song.rs`, `section.rs`, `service.rs`
  - `desktop/crates/protocol/src/model/edit/{mod.rs,song.rs,service.rs,label.rs}`
  - `desktop/crates/protocol/src/{library.rs,program.rs,feed.rs,output_config/mod.rs}`
  - `desktop/crates/protocol/tests/typescript.rs` and `desktop/crates/app/frontend/src/api/protocol.fixtures.ts`
- **Web shared & Convex backend**:
  - `web/shared/src/{chords.ts,chords.test.ts,sections.ts,songText.ts}` and `web/shared/src/edits/{types.ts,song.ts,service.ts,label.ts}`
  - `web/backend/convex/{schema.ts,songs.ts,lib/records.ts,lib/sequence.ts,sync.test.ts}`
- **Persistence, resolution & OpenLyrics**:
  - `desktop/crates/persistence/src/repo/{songs.rs,remote.rs,resolve.rs,tests.rs}` (`song_meta` table for optional song-level `notes`/`languages`, JSON `VersionBody` for version additions)
  - `desktop/crates/core_engine/src/openlyrics.rs` (`<chord>` and `<comment>` import)
  - `desktop/crates/app/src/commands/media.rs` (`media_in_use` checks song audio and section backgrounds)
- **Engine playback, fitting & rendering**:
  - `desktop/crates/core_engine/src/engine/{mod.rs,selection.rs,background.rs,music.rs,commands.rs,tests/song_features.rs}`
  - `desktop/crates/app/src/library/fit.rs`
  - `desktop/crates/app/src/output/scene/{projection.rs,confidence.rs,style.rs,media_plan.rs,tests.rs}`
  - `desktop/crates/render_engine/src/main_scene/{fit.rs,renderer.rs,tests.rs}`
  - `desktop/crates/render_engine/src/confidence/{layout.rs,lyrics.rs,palette.rs,tests.rs}`
- **Desktop & web editors**:
  - Desktop: `desktop/crates/app/frontend/src/song/{chords.ts,song.ts,sheet.ts,cues.ts,SlidePreview.tsx}`, `screens/song-editor/{SongEditor.tsx,useSongState.ts,words/OrderBar.tsx,words/WordsPage.tsx,setup/SetupPage.tsx,setup/TimingSection.tsx,setup/setup.css}`, `screens/settings/output/ConfidenceTab.tsx`, `screens/item-editor/kinds/SongItemEditor.tsx`, `columns/lyrics/stream/{SongCard.tsx,lines.css}`
  - Web: `web/app/src/pages/song/{SongPage.tsx,SongOrder.tsx,SongExtras.tsx,Parts.tsx,SongText.tsx}`

## Decisions and assumptions

- **Clean `Section.lyrics` + companion fields (`chords`, `lineLanguages`, `notes`, `slideNotes`)**
  - *Why*: Keeps existing search indexing, OBS feed, and older released desktop clients free of `[G]`, `>`, or `//` markup, while giving Group 12 structured chord tokens for transposition, capo, and Nashville numbers.
  - *Alternative not taken*: Storing raw ChordPro/markers directly in `Section.lyrics`, which would leak chord brackets onto older projectors and pollute Convex full-text search.
- **`song_meta` SQLite table (matching `media_meta`) instead of bumping `SCHEMA_VERSION`**
  - *Why*: Existing SQLite installs create `song_meta` lazily with zero risk of losing user data or needing `ALTER TABLE` migration logic; all `SongVersion` additions live in `song_version.body` JSON.
  - *Alternative not taken*: Adding columns to `song` with manual migration branches.
- **Keeping `SectionKind` to its 8 existing wire variants**
  - *Why*: Released clients deserialize `SectionKind` without `#[serde(other)]` and `desktop/fixtures/sections.json` pins `other` with `name: "interlude"`. Custom section names work via `Other` + `name`, and multilingual paste aliases map into the standard kinds.
  - *Alternative not taken*: Adding new enum variants to `SectionKind`, which would fail deserialization on older binaries syncing from Convex.
- **Per-occurrence `LyricTiming { entry, slide, atMs }` on `SongVersion`**
  - *Why*: Repeated sections (like Chorus 1 vs Chorus 2) happen at different timestamps in a backing track; indexing by `(entry, slide)` handles repeats cleanly without duplicating section text.
  - *Alternative not taken*: Putting timings on `Section`, which cannot distinguish repeated choruses.
- **Reactive `PlaybackReport`-driven timed lyrics that never fight manual navigation**
  - *Why*: Tracks `last_timed_ms` so slides only auto-advance when a new timestamp threshold is crossed (and re-arms on backward seek); if the volunteer operator clicks ahead manually, playback does not snap them backward. Zero extra threads or timers.
  - *Alternative not taken*: Continuous position-to-slide locking, which fights live operators when a band or track drifts.
- **UI placement (minimal additions inside settled layout)**
  - *Why*: Control-window layout stayed untouched; added only a "Play track" button in the song `ItemBar` strip (when audio is attached) and subtle italic slide notes inside `part-lines`. Added a 4th `Setup` tab inside the existing `SongEditor` tab bar for Title/End slides, Named arrangements, Attached audio, and Timed lyrics, plus 3 checkboxes in Settings -> Output -> Confidence.
  - *Alternative not taken*: Adding a new toolbar strip or panel in the main operator window.

## Not done and follow-ups

- Transposition, capo, Nashville numbers, chord sheets, and per-device musician views belong to **Group 12 (Chords and musicians)** and build directly on `Section.chords`.
- Per-output language selection (e.g., Spanish on projector, English on livestream) belongs to **Group 1 (Output model)** and builds directly on `Section.lineLanguages` and `Song.languages`.
- Inline audio waveform scrubbing / live playback inside the Song Editor Setup tab can build on `SongVersion.timings` once media preview transport is shared with dialogs.
- Demo browser sandbox (`desktop/crates/app/frontend/src/demo/`) was kept lightweight and does not simulate timed audio playback.

## How to test by hand on the church PC

1. Open a song in the Song Editor (`Words` tab):
   - Type inline chords like `Amazing [G]grace how [C]sweet`, a translation line `>es: Sublime [D]gracia`, and a stage note `// Acoustic only` under `[Verse 1]`.
   - Pick a section background for Verse 1 different from the song background, add Song notes, and toggle **Auto chorus** in the Order bar.
2. Switch to the `Setup` tab:
   - Enable the opening **Title slide** (with credits) and closing **End slide** (Blank or Marker).
   - Save a **Named arrangement** (e.g. "Short") and attach an imported MP3 under **Attached audio** with **Autoplay** and **Advance timed lyrics** checked; use **Tap timing** or **Paste LRC** to enter timestamps for slides 1–3.
   - Save the song and add it to a service.
3. Verify live outputs on the 1080p projector and 720p confidence screen:
   - Projector shows clean lyrics with NO chords and NO notes, renders secondary translation lines smaller/italicized beneath primary lines, shows the Title slide with credits caption and End slide cleanly, and smoothly switches backgrounds when entering/leaving Verse 1.
   - Confidence screen shows `TTL`, section codes, `END`, gold chords aligned above lyrics, cyan stage notes, and responds live to the three toggles in Settings -> Output -> Confidence (`Chords above lyrics`, `Stage notes`, `Primary language only`).
   - Attached audio autoplays on the music layer when the song goes live (or starts from "Play track" in the song's header bar), and timed lyrics step forward automatically while still allowing manual click-ahead.
4. Pair with the web library and confirm the song syncs with all fields intact to the web `SongPage` and back without conflicts.

## Merge notes

- **Base branch**: `main` (`874aa06`).
- **Files likely to conflict with other groups**:
  - `desktop/crates/protocol/src/model/{song.rs,section.rs,service.rs,edit/*}` and `desktop/crates/protocol/src/{library.rs,program.rs,output_config/mod.rs}` (Group 1 Output model, Group 4 Slide model, Group 6 Actions)
  - `desktop/crates/app/frontend/src/api/{models.ts,protocol.fixtures.ts}` (regenerate `protocol.fixtures.ts` after merging with `UPDATE_PROTOCOL_FIXTURES=1 cargo test -p protocol --test typescript`)
  - `desktop/crates/persistence/src/repo/resolve.rs` and `desktop/crates/app/src/library/fit.rs` (Group 1 per-output fitting, Group 4 slide elements)
  - `desktop/crates/render_engine/src/confidence/{layout.rs,lyrics.rs}` and `desktop/crates/app/src/output/scene/confidence.rs` (Group 13 Stage screen)
  - `web/backend/convex/{schema.ts,lib/records.ts,lib/sequence.ts}`
  - `ROADMAP.md` and `ARCHITECTURE.md` (append-only lines)
