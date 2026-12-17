# Branch `group-12-chords`

Status: done

## Goal

Group 12 (Chords and musicians) on top of the group 5 song model: show chords in the right key, let each musician pick their own key, capo and numbers, print chord sheets, and give the band a metronome, without touching the settled control-window layout.

## Features covered

- **Chords display** ([chords](research/features/chords.md)): built. Group 5 already stored and drew chords on the confidence screen; this branch adds the chord style setting (letters, capo shapes, Nashville numbers) to Settings, Output, Confidence.
- **Chord transpose** ([chord-transpose](research/features/chord-transpose.md)): built. The service key (`SongItem.key`, already in the item editor) transposes; a new key control in the song bar of the Lyrics column steps it by semitones for this service only. The library song is never changed. Songs without a key infer it from the first chord.
- **Per-device transpose** ([per-device-transpose](research/features/per-device-transpose.md)): built. The phone remote has a Chords tab; key, capo, numbers and text size are chosen on that device and saved in its browser.
- **Capo** ([capo](research/features/capo.md)): built. `Song.music.capo` is edited in the song editor (Setup tab) and on the web song page; the confidence screen, phone page and chord sheet can show capo shapes.
- **Nashville numbers** ([nashville-numbers](research/features/nashville-numbers.md)): built on the confidence screen, phone page and chord sheet. Minor keys use the relative major.
- **Chord sheets** ([chord-printing](research/features/chord-printing.md)): built. Desktop: Service actions, Chord sheet… (preview, key style, text size, print). Web: a Chord sheet card on the song page with a key picker.
- **Metronome** ([metronome](research/features/metronome.md)): partial. Tempo and time signature are stored per song and edited on desktop and web. The click and flash run on the musician's phone (Chords tab). No click through the projection computer, and no visual beat on the confidence screen.
- **Multitracks** ([multitracks](research/features/multitracks.md)): skipped. A song can already play one attached backing track on the music layer (group 5). Stems, a mixer and licensed track libraries need a multi-channel decoder and content PALTO does not have.
- **Sheet music** ([sheet-music](research/features/sheet-music.md)): skipped. Needs a notation renderer or per-song score images; neither fits the light, native output rule yet. The chord sheet covers the volunteer band's need.

## What was built

- **Chord maths**: `desktop/crates/protocol/src/model/chord_math.rs` (notes, keys, transpose, Nashville), `chord_plan.rs` (`ChordStyle`, `ChordPlan`), tests in `chord_tests.rs`, all driven by `desktop/fixtures/chord-math.json`.
- **Song model**: optional `Song.music` (`SongMusic { capo, bpm, meter }`) and `SongField::Music` edit op; stored in the `song_meta` table (no schema bump); `LiveSong` gains optional `key`, `source_key`, `music` (`persistence/src/repo/song_keys.rs`, `resolve.rs`).
- **Outputs**: `OutputConfig.confidenceChordStyle`; `app/src/output/scene/confidence.rs` applies the plan per song.
- **Desktop UI**: `song/chordMath.ts`, `song/keyStep.ts`, `song/chordSheet.ts`, `song/sheetHtml.ts`; `columns/lyrics/stream/KeyShift.tsx` (in `SongCard`); `screens/song-editor/setup/MusicSection.tsx`; `modals/chord-sheet/`; Settings confidence tab select; Service actions menu entry.
- **Phone remote**: `network_server/remote/{chords,metronome,musician}.js`, new tab in `index.html`, styles in `remote.css`.
- **Web**: `web/shared/src/{chordMath,chordSheet,sheetHtml}.ts`, Convex `songs.music` (schema, records, sequence, songs.ts), `pages/song/{SongMusic,ChordSheet}.tsx`.
- **Tests**: fixture-driven in Rust, desktop (`chordMath.test.mjs`, `chordSheet.test.mjs`, `remoteChords.test.mjs` which also loads the phone page script), web (`chordMath.test.ts`), persistence and confidence scene tests.

## Decisions and assumptions

- **Chords stay stored as written; every view derives its own.** Why: one stored truth, no drift between a transposed copy and the original. Not taken: saving transposed chords into the song.
- **The service key is the transpose control** (existing `SongItem.key`), stepped from the Lyrics column song bar. Why: it syncs, undoes and survives restarts like any other service edit, and needs no new wire field. Not taken: a separate live transpose state in the engine.
- **Capo shapes are a style, not a second setting**: letters, capo shapes or numbers. Why: the three views are mutually exclusive for a musician. Not taken: independent transpose, capo and number toggles on the confidence screen.
- **Per-device transposition is a phone-only, browser-stored offset per song**, relative to the service key. Why: nothing is sent to PALTO, so it can never disturb the service or the outputs. Not taken: a server-side per-device registry.
- **Source key is the library key, else inferred from the first chord** (minor when the first chord is minor). Why: most imported songs have no key. A wrong guess only shifts spelling, not harmony.
- **Flats or sharps follow the target key** (F, Bb, Eb, Ab, Db, Gb majors and their relative minors use flats). German `H` reads as B natural and is written back as B.
- **Metronome on the phone, not the PC.** Why: a click through the house speakers is wrong in almost every church; a phone with headphones is how bands run one. Not taken: a click in the engine's audio mixer.
- **Chord sheet printing through a print preview iframe** (works in WebView2 and the browser, no PDF dependency). Not taken: a PDF writer in Rust.
- **Duplicate chord maths in Rust, desktop TS, web TS and the phone script**, because the phone page has no build step. A shared fixture is the guard.
- **`SongMusic` is one optional struct**, so only one new field crosses Convex and the edit ops.

## Not done and follow-ups

- Visual beat and click-through on the confidence screen or operator PC.
- Multitracks (stems, pads, MIDI cues) and sheet music.
- Chord sets per part, chord diagrams, hide-bass option, German/Latin chord names, Roman numerals.
- Saving a transposed key back to the library from the operator column (use the song editor Key field).
- The browser UI sandbox (`dev:ui`) does not simulate `music` or the chord style.
- Not hand-tested on a phone or a printer; automated checks only.

## How to test by hand on the church PC

1. Song Editor, Setup tab, Key and tempo: set key G, capo 2, 72 BPM, 3/4. Put chords in the lyrics (`[G]`, `[Em]`) and save.
2. Add the song to a service. In the Lyrics column, press the key arrows (‹ ›) in the song bar: the key changes for this service only; the library song stays in G.
3. Settings, Output, Confidence, Chord style: switch between letters, capo shapes and Nashville numbers and check the confidence screen.
4. Service actions menu, Chord sheet…: check the preview in each style, then Print (or a PDF printer).
5. On a phone, pair with the remote, open the Chords tab: step the key, set Capo, toggle the number button, press Metronome with Click on (use headphones). Reload the page: the choices stay.
6. Web library, song page: set tempo and capo, check they appear on the desktop after sync, and print a chord sheet in another key.

## Merge notes

- Base: `group-05-song-model` (`e0e353b`). This branch needs it; merge it first.
- Likely conflicts: `protocol/src/model/{song.rs,song_extras.rs,mod.rs,edit/*}`, `protocol/src/library.rs` (LiveSong), `protocol/src/output_config/mod.rs`, `persistence/src/repo/{songs.rs,resolve.rs}`, `app/src/output/scene/confidence.rs`, `network_server/remote/{index.html,remote.js,remote.css}` (stage and remote groups), `web/backend/convex/{schema.ts,songs.ts,lib/*}`, `web/shared/src/{index.ts,edits/*}`, `ServiceMenu.tsx`/`RundownColumn.tsx`/`useDialogs.ts` (one new prop and entry each).
- Regenerate `protocol.fixtures.ts` after merging: `UPDATE_PROTOCOL_FIXTURES=1 cargo test -p protocol --test typescript`.
- `ARCHITECTURE.md` decision 18 and the `ROADMAP.md` line 12 are append and replace edits.
