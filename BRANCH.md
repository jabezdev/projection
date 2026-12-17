# Group 10: song library and editing

Status: done (not run on the church PC; everything below is covered by unit and integration tests, not by launching the app).

## Goal

Make a library of hundreds of songs quick to search, tidy and fix, from the operator's keyboard, without touching the layout of the control window or the network during a service.

## Features covered

| Feature | Research | State |
| --- | --- | --- |
| Typo-tolerant search that lands on a line | [song-search](research/features/song-search.md) | built |
| Tags | [song-tags](research/features/song-tags.md) | built (editor field, Collections, search) |
| Song numbers and songbooks | [song-numbers](research/features/song-numbers.md) | built |
| Metadata fields | [song-metadata](research/features/song-metadata.md) | built (songbook, number, tempo, also known as; key, copyright, CCLI, publisher, year already existed) |
| Bulk metadata editor | [bulk-metadata-editor](research/features/bulk-metadata-editor.md) | built |
| Duplicate finder and checks | [library-maintenance](research/features/library-maintenance.md) | built (duplicates with merge, missing details) |
| Text song editor | [text-song-editor](research/features/text-song-editor.md) | built (already existed; added Ctrl+Enter, capitalise) |
| Structured song editor | [structured-song-editor](research/features/structured-song-editor.md) | built (Text/Cards switch); no per-line roles, no tree |
| Edit while live | [live-edit](research/features/live-edit.md) | built (right-click a slide) |
| Spell check | [spell-check](research/features/spell-check.md) | partial (the web view's own checker; see decisions) |
| Auto-capitalise | [auto-capitalize](research/features/auto-capitalize.md) | built |
| Section jump keys | [section-jump-keys](research/features/section-jump-keys.md) | built |
| Bundled songs | [bundled-songs](research/features/bundled-songs.md) | built (26 public-domain hymns, on request) |
| Online lyrics search | [online-lyrics-search](research/features/online-lyrics-search.md) | built (lrclib.net) |
| The library as a whole | [song-library](research/features/song-library.md) | covered by the above |

## What was built

- Model: `Credits` gains optional `songbook`, `number` (text, so `012a` works), `tempo`, `alternateTitle` (`protocol/src/model/credits.rs`, `api/models.ts`, `web/backend/convex/schema.ts`). Stored in the existing credits JSON column, so no database migration.
- Search: `library/find/` (fold, bounded edit distance, vocabulary index, query scoring) behind the unchanged `searchLibrary` in `library/search.ts`. Results carry an optional `hit` (part, slide, line). Quick search shows the line; the Library highlights the slide and the editor opens with the caret on that line (`song/landing.ts`, `words/useLanding.ts`).
- Library: Songbooks list in the sidebar, number next to the song type on each tile, new Tools menu (Edit song details, Check the library), Add menu entries for public-domain hymns and online lyrics. Modals in `modals/library-tools/`: `BulkEditor`, `LibraryCheck`, `OnlineLyrics`. Pure logic in `library/tidy/` (fields, duplicates, quality).
- Song editor: Details popover (was Credits) has songbook, number, also known as, tags, tempo. Words page has Capitalise (+ options, undo, on paste), Ctrl+Enter for a new slide, Text/Cards switch (`words/PartCards.tsx` reuses `LyricPart`). `song/capitalize.ts`.
- Live: `columns/lyrics/stream/QuickEdit.tsx` (right-click a slide), `song/quickEdit.ts`, `columns/lyrics/sourceContext.ts`. Section keys: `song/jump.ts`, `app/useSectionKeys.ts`, listed in Settings, Controls.
- Backend: `update_songs` (one transaction, one undo step per song), `add_bundled_hymns` (`persistence/src/repo/bundled.rs`, `desktop/fixtures/hymns.json`), `search_online_lyrics` (`app/src/library/online_lyrics.rs`).

## Decisions and assumptions

- Song numbers live in `Credits`, not in new `Song` fields or columns. The database migration drops tables when the schema version changes, and Convex needs only optional fields in an existing object. Alternative: top-level `Song.number`; rejected for the migration risk.
- Number is text and normalised by dropping leading zeros, so `12` finds `012` and `soc204` (initials of the songbook plus the number) or `songsofcomfort204` find the song. Alternative: integers only; rejected for `001a` style numbers.
- Search is an in-memory vocabulary index rebuilt when the catalogue array changes. A query word matches exactly, as a prefix, or within 1 edit (4 to 7 letters) or 2 edits (8 or more); words under 4 letters stay exact. Every word must match; title beats alternate title, author, tag and songbook, which beat lyrics. Alternative: SQLite FTS5 trigram (Crater); rejected because it needs a schema change and the library is small enough to index in memory.
- A hit is a slide, shown as its best line. The search lands on it in the Library and the editor; it does not cue it, because adding to a service never moves the live output.
- Section jump keys use digits (verse n) and Shift plus a letter, with a digit within 1.2 s to pick a number, because bare `b`, `c`, `l`, `p` are already bound to Black, Clear, Logo and Play. Keys the operator bound themselves win; keys in fields and dialogs are ignored (same rule as the other input keys). They cue the next matching part after the current slide and wrap. They run in the frontend like the existing keyboard input; moving them onto the action list is group 6's job.
- Live edit is right-click on a slide (no new button in the dense stream). Two buttons: this service only (becomes a variation of that part in the service item, undone by restoring the original words) and the library (disabled when this part is already changed for the service). The engine re-resolves as it does for any other edit.
- Spell check uses the web view's own checker (`spellCheck` on lyrics, title and quick edit fields). WebView2 checks with the system dictionaries for the Windows language. No dictionaries are bundled to keep the installer small. This is partial because it was not tried on Windows.
- Capitalise is a button, not live rewriting while typing (that fights the caret). Optional: capitalise as pasted. Default divine-name list is editable (Jesus, Christ, God, Lord, Savior, Saviour, Redeemer, Messiah, Almighty, Emmanuel, Immanuel, Jehovah, Yahweh, Holy Spirit, Holy Ghost); pronouns are left alone. Settings are kept in the browser storage of the control window (`palto.tidy`).
- Duplicates: same title with half the words in common, or the same opening six words with three quarters in common, found by blocking so it stays fast. "Keep this one" copies missing details and tags into the keeper and archives the others (the same as Delete in the Library), so services that used a copy keep working.
- Bundled songs are 26 hymns from before 1929, installed on request into the songbook "Public domain hymns" with stable ids (`hymn-<title>`), so adding twice adds nothing and a deleted hymn does not return. Not seeded on a fresh install, to keep new libraries clean. Alternative: a downloadable catalogue; rejected for offline first.
- Online lyrics use lrclib.net (no key, documented API). It runs only when the operator presses Search, with a 5 s connect and 10 s total timeout, no retries and a plain-language error. Added songs get the tag `online`, no CCLI number, and a notice about the licence. Genius, Ultimate Guitar and scraping were not taken: no key-free API and terms of service.
- Bulk editor shows 150 rows at a time with a search box, so it stays light with thousands of songs. Nothing is saved until Save changes; changed rows are outlined.

## Not done and follow-ups

- Per-line roles, translations and a tree editor in the structured editor (groups 4 and 5 own the slide and song model).
- Songbook, number, tempo and tags are not editable on the web library yet (the fields sync and are kept; `web/app/src/pages/song/Credits.tsx` is the place).
- Spell check dictionaries by language, a spell-check count in Check the library, and a CCLI import of numbers.
- Search ignores Korean initials, pinyin and similar; the fold handles accents and case only.
- Typed songbook list (a songbook name per song is free text, so spelling must match to group).
- Online search: a second source for hymns (Hymnary has no public API).

## How to test by hand on the church PC

1. Library: type `amzing` and a half-remembered lyric line (`lost but now`). The list narrows, the slide is outlined in the right panel, and double-clicking opens the editor on that line. In quick search (Ctrl+K) the line shows under the title.
2. Tools, Edit song details: tick a few songs, set a songbook, number them from 1, change some cells, Save changes, then undo one song from its editor. Search `<songbook initials><number>`.
3. Tools, Check the library: create a copy of a song with a different spelling and find it under Duplicates; Keep this one; open a service that used the copy.
4. Add, Add public-domain hymns, twice (the second says they are already there). Search `204`-style numbers.
5. Song editor: Details (tags, number), paste lowercase lyrics, Capitalise, Undo; Options, paste with capitalising; Ctrl+Enter; switch to Cards and back; type a wrong word and check the red underline.
6. Live: put a song on air, press `2`, `Shift+C`, `Shift+C` then `2`; right-click a slide, fix a typo for this service, see the projection change; fix one in the library.
7. Add, Search lyrics online with the internet on and off (the error should name what to do); Add and review.

## Checks run

`bun run check:ui` (types, lint with zero warnings, build, all UI tests), `bun run check:web`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` all pass. `cargo xwin check` could not run here: the Windows standard library is not installed for the Arch Rust toolchain, so the Windows target fails on `core` before reaching this code. Nothing in this branch is Windows-only; the one new network call reuses the `reqwest` and `rustls` setup the sync client already uses. `bun run check:mockup` was not run (no mockup files changed).

## Merge notes

Base: `main`. Files other groups are likely to touch: `protocol/src/model/credits.rs`, `web/backend/convex/schema.ts` (credits object), `screens/library/LibraryScreen.tsx` (menus and tool dialogs), `screens/song-editor/words/WordsPage.tsx`, `screens/song-editor/CreditsPopover.tsx`, `columns/lyrics/stream/SongCard.tsx` and `Lines.tsx`, `app/App.tsx` (one hook and one context provider), `commands/mod.rs` (three new commands), `styles/index.css` (two imports), `desktop/crates/app/frontend/package.json` (test list). Group 5 (song model) and group 11 (copyright) also change `Credits`; the new fields are optional and independent.
