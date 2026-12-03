# TopPresenter

TopPresenter is a Bible and worship presentation app for macOS 15.7+, written by Cosmin Calin (GitHub `RobyRew`) in native SwiftUI and SwiftData. It is free under Apache-2.0, with no subscription or cloud account (originally MIT, relicensed April 2026). The latest stable release is 1.0.0 and the latest beta 1.0.1-beta.1, both published 2026-09-20; `main` was last pushed 2026-11-29. It is very young and small: one author, 192 commits, 1 star when checked. Builds are ad-hoc signed, not notarised, so Gatekeeper must be bypassed on install. The UI and project have Romanian roots.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-03-14/17 | — | Initial commit, then the first complete app |
| 2026-04-05 | — | Transparent output, PPT import, drag and drop, CI release workflow |
| 2026-05-03 | 0.0.1 | Alpha prereleases, auto-fit verse font, `AGENTS.md` |
| 2026-06-11/12 | 0.1.0 | Fixed text-box layout editor, themes, media boxes, per-presenter profiles, transitions |
| 2026-06-16/18 | — | Lossless Bible and song formats, red-letter, versioned songs, 70-Bible library |
| 2026-06-19/25 | — | Web song scrapers, interlinear, presentation history, chords and transpose |
| 2026-07-02 | — | Sparkle auto-updates |
| 2026-07-05/14 | — | Media presenting, service sessions, indexed ⌘K palette, system Spotlight |
| 2026-07-21 | — | Dynamic slides with live data tokens |
| 2026-07-29/30 | — | Six-language localisation, countdown/elapsed boxes, theme editor performance work |
| 2026-08-07/16 | 1.0.0-beta.1 | One import sheet, own file extensions, background import, PDF, 21 themes |
| 2026-08-17 to 09-12 | rolling alpha | Much faster imports; fixes after a Sunday where presenting became unusably slow |
| 2026-09-20 | 1.0.0, 1.0.1-beta.1 | Stable/beta update channels, signing/notarisation step gated on secrets |
| 2026-11-29 | main | Library work moved off the main thread, faster verse indexing |

## Features (current version)

**Bible**
- Imports `.tpbible`, OSIS, Zefania, MySword, USFM and Unbound; separate download of 70 translations in 17 languages.
- Keeps headings, footnotes, cross-references, red-letter, Strong's numbers and glosses; multi-verse selection and auto-fill.
- Reference parsing, tabs with independent translation and selection.

**Songs**
- Multiple versions per song, arrangements, inline chords, live transpose and capo, bilingual lines.
- Imports OpenSong, OpenLyrics, ChordPro, plain text, PowerPoint; web scrapers included.
- Repeat markers, verified flag, edit log, filters and configurable search priority.

**Media, slides, sessions**
- Images, video, audio and page-by-page PDF; live fit/fill, zoom and pan.
- Custom slides with data tokens; service sessions (`.tpschedule`) with slide-by-slide runner.

**Look and output**
- Theme editor with draggable fixed boxes, per-box type, shadow, scope, transitions (14 effects) and undo.
- Separate layout profiles for Bible, Songs, Slides and Media; image, GIF or video backgrounds; `.tptheme` packages.
- One transparent borderless output window; black, freeze, clear, panic hide.

**Other**
- ⌘K search and Spotlight, presentation history with CSV/JSON export, six UI languages, Sparkle updates.
- Not present (README roadmap): stage display, phone remote, NDI/Syphon, cloud sync, interlinear/Strong's in the reader.

## Innovative ideas

**Panic hide that is separate from Clear.** Escape clears the output, while ⌘⎋ orders the output window out at once, with no transition or condition, and keeps the live content so Show resumes. It exists because a focused text field or a dialog can swallow Escape (`AGENTS.md`, Escape/Clear behaviour).

**Operator-screen awareness.** The app compares display IDs to detect that the output covers the screen the operator is using, even with two displays attached, and then hides it on clear. On disconnect it can hide first and then ask, so the full-screen overlay cannot bury its own prompt. A newly attached display also prompts instead of silently moving a running output.

**Stale deferred shows are cancelled.** A show to a hidden window is delayed 60 ms so the entry transition renders; a generation counter, bumped by every show and clear, stops an old request landing after a newer one. The same guard covers slow remote tokens in sessions.

**Data tokens in slides, resolved at present time.** Templates such as `{{scheme:argument#field|option}}` pull Bible passages, song fields, date/time, JSON from a URL or items from RSS/Atom. Remote fetches have a 6 s timeout, a 5-minute cache and stale fallback, so a dead network cannot fail a slide. Wizards with a test button insert the syntax (`Core/SlideTokens/`).

**Per-box scope and transitions.** Any box can show on all, first or last slides, and songs add chorus-only and verse-only. Each box can override in, between and out effects with its own delay and duration, giving staggered animation without a timeline editor.

**One theme, four presenter profiles.** A theme carries separate boxes, styles, backgrounds and transitions for Bible, Songs, Slides and Media, and the output follows whatever is live. Layouts can be copied between profiles.

**Theme hover preview with a live guard.** Resting 350 ms on a theme card applies it temporarily and restores it on leave, without touching undo. It does nothing while content is live, so the projector cannot flicker.

**Chord chart as an ordinary theme box.** Chords have their own font, are positioned by measuring the lyric prefix width, and replace the lyric box to avoid doubled text. Transpose and capo are temporary display state and never change the stored song; recommended keys and capo shapes are offered.

**History measures what the congregation saw.** Verses are logged only after a few seconds on screen, history lives in its own database, and searches are logged too, including abandoned ones. Song popularity from this history feeds search ranking.

**Operator-defined search priority.** Ordered bands over facets (songbook, author, collection, source, website, language) break ties inside relevance buckets. The value picker is fed from the real library, so a rule cannot name a book that does not exist.

**Command palette as the single search.** ⌘K searches references, songs (with typo tolerance), verses, media and sessions, changes section order by current module, and adds a result to a session with ⌥↩ while staying open.

**Import with explainable duplicates.** One sheet takes mixed folders, shows what was found, and reports truncation and skips. Identical files are skipped; for conflicts it states what matched and how they differ, and can merge missing Bible chapters or add a song version. Media imports before sessions so re-linking works.

**Lossless native formats.** Six document types are JSON underneath but have their own extensions, icons and double-click handling. Unknown fields are preserved in `_extensions`, and lossy text/CSV export was deliberately removed.

**Three book-name forms.** The operator sees names in the app's language, the projected reference uses the translation's language, and exports keep the source file's wording. Ambiguous names are left alone rather than guessed.

**Fonts and clocks scale cleanly.** Boxes are normalised to the screen and never move with content; sizes are authored at 1080p and scaled. Clock, countdown and elapsed boxes support per-box time zones, and the output refreshes at 1 s or 60 s only as visible boxes require.

**Dual write path for speed.** Bibles are bulk-written through Core Data using a model derived from the SwiftData schema, with SwiftData as fallback; a test compares both results. The project reports a real Bible going from 7.68 s to 2.47 s into a 500 MB library, and indexes are built from column queries to handle 40,000+ songs.

**Version roll-back in the app.** A versions screen reads the update feed and installs any chosen release through Sparkle, with signature checking. Every release keeps an immutable download URL.

## Tech stack

**Confirmed**
- Swift 6 language mode, SwiftUI with `@Observable`, SwiftData, macOS 15.7+, Xcode project.
- Core Data and SQLite3 for bulk import and column queries; AppKit, AVFoundation/AVKit, PDFKit, Core Spotlight, Compression.
- Sparkle 2.9.3 is the only pinned package; appcast on GitHub Pages, builds via GitHub Actions to DMG and zip.
- App Sandbox with security-scoped bookmarks; Swift Testing plus XCTest UI targets.
- Node and userscript scrapers, Python release/i18n scripts.

**Inferred**
- Output is SwiftUI/AVKit composition in an ordinary window, with no custom Metal renderer (no Metal imports seen).
- Heavily AI-assisted development (detailed `AGENTS.md` and Copilot instructions).
- Tested mainly with one church's large Romanian library (from performance notes).

## Sources

- https://github.com/RobyRew/TopPresenter (README, `AGENTS.md`, `docs/UPDATES.md`, source tree, git log)
- https://github.com/RobyRew/TopPresenter/releases
- https://github.com/RobyRew/TopPresenter/releases/tag/bibles-1
- https://github.com/RobyRew/TopPresenter/releases/tag/themes-1

Claims above come from the repository's own documentation and a partial source read; the app was not built or run.
