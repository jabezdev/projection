# SolideoWorship

SolideoWorship is a free, open-source worship presentation app for song lyrics, Bible passages and imported media, written in Rust with the `iced` 0.14 GUI toolkit. It is developed by one GitHub user, MikeNoppo (repo `MikeNoppo/solideoworship-app`, created 2026-08-18; 2 stars at research time); the UI is English and Indonesian, Bible book names and lookup examples are Indonesian (`Yoh 3:16-18`, `Mzm 23`), and the companion site solideoworship.com is an Indonesian-language Christian lyrics database whose `/app` page is titled "SolideoWorship Desktop — Proyektor Ibadah Cepat & Open Source". The stated goal is "a familiar EasyWorship-style workflow" with runtime speed and low memory use as the top priority for church media laptops. Licence: GPL-3.0-only, no price. Current public release: **0.1.0-beta.3 (2026-11-14)**; `Cargo.toml` on `main` already says 0.1.0-beta.4 and the last push was 2026-12-01, but beta.4 is not yet published. Platforms: Windows 10+ x64 and macOS 15+ (Intel and Apple Silicon) are the "equal targets"; the README now also lists Linux x86_64 packages (AppImage, `.deb`, Arch `.pkg.tar.zst`). Status per the README: beta, "not yet tested extensively in live services".

Researched 2026-12-03 from the README, `AGENTS.md`, `PRIVACY.md`, source tree (about 57k lines of Rust including a vendored ffmpeg binding), the three GitHub release notes, and the website.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-08-18 | repo created | Start of the project. A shallow clone shows no history, so the earlier timeline is unknown. |
| 2026-11-12 | 0.1.0-beta.1 | First beta: operator control window plus fullscreen projector window from one shared state; songs and Bible. |
| 2026-11-13 | 0.1.0-beta.2 | Bottom library panel with resizable splitter; single-click preview, double-click append, drag songs into the schedule, context menu with duplicate; Bible browser by book/chapter/verse; UI zoom shortcuts; full Settings dialog (General, Output, Song, Scripture, Song labels, Transitions) with live preview and safe-area guides; Logo output mode; text shadow, scrim and top-reference options; Cut and Fade transitions; custom song-label rules and section-jump shortcuts. |
| 2026-11-14 | 0.1.0-beta.3 | Local crash capture (`pending_crash.json`) with review-then-send on next launch; in-app "Report an issue"; optional anonymous daily usage ping; bilingual privacy and licence agreement in installers. |
| unreleased (main) | 0.1.0-beta.4 | Packaging moved to `cargo-packager` (NSIS, MSI, DMG, AppImage, deb, pacman) with a signed in-app updater; imported images, video and audio; slide editor with free-positioned text boxes and per-slide formatting; background media; `recovery.sdw`. These are in the source and README but not in any published release notes. |

## Features (current version)

**Output and operation**
- `iced::daemon` with two windows (control and fullscreen projector) rendering from one state; display picker built on `display-info`; Show / Black / Clear / Logo output modes; Cut or Fade transitions set separately for slides, Black and Clear.
- Control window with Schedule, Preview, Live and bottom Song/Bible/Media library panes, resizable splitter, persistent UI scale, section-jump shortcuts, a safe-area guide in settings preview and text-overflow warnings.

**Songs**
- SQLite library with FTS5 full-text search; lyrics as plain text with `[Verse 1]` / `[Chorus]` headings and blank-line slide breaks; custom label rules with colours and shortcuts.
- Slide editor: inline text editor, canvas stage with draggable text and copyright boxes, a format panel (about 2.4k lines), undo history and reflow.

**Bible**
- Import of user-supplied UTF-8 Zefania XML (nothing bundled for copyright); manage multiple Bibles; reference lookup (`Yoh 3:16-18`) and navigator by book, chapter, verse; passages are split into slides without cutting a verse; reference position and translation display options; footnotes dropped.

**Media**
- Images, video and audio as schedule items or as slide backgrounds; background resolution order: slide media, item background, theme "Song bg" / "Bible bg". FFmpeg-based playback with a wgpu video shader, looping, seek, and image decode caps with a 128 MiB byte-capped cache.

**Schedule and data**
- Portable `.sdw` schedule files (format version 3) with songs and verses embedded; dirty schedules mirrored to `recovery.sdw` and restored after a crash or macOS `Cmd+Q`.
- Themes: fonts (system fonts plus bundled Inter), colours, margins, alignment, slide limits, song heading/copyright/licence lines, text shadow and scrim.

**Distribution**
- Signed auto-updater (Ed25519) for NSIS, MSI, AppImage and macOS bundles; unsigned Windows and ad hoc signed, un-notarised macOS builds; env overrides `SDW_LANG` and `SDW_DATA_DIR`.

## Innovative ideas

1. **Performance as a written rule set, with measurements.** `AGENTS.md` lists "deliberate, not incidental" rules: never load the whole library (song lists hold `(id, title)`, lyrics load on selection; Bible verses are queried per range), share decks as `Arc`, render with borrowed text so `view` allocates nothing, bound result lists, and no per-frame subscriptions. It also records measured numbers (about 56 ms CPU per slide change with Psalm 119's 176 slides versus 52 ms for 5 slides, on release build under software rendering) and that `lazy` and `responsive` were rejected after observing 86 % idle CPU. Few worship apps publish this kind of budget.

2. **Everything compiles to one `SlideDeck`.** Songs, Scripture and media each have a compiler that produces `Slide`s; the live engine and renderer never know the source. A schedule entry keeps the source item beside the compiled deck so decks are recompiled when slide limits change. This is a clean answer to "add a content type without touching live output".

3. **Preview, Live and projector share one state and one renderer.** Because both windows draw from the same `App`, the projector cannot drift from the operator preview. The Settings dialog previews fonts, safe-area guides and overflow warnings and even plays the transition in place, and the live theme is snapshotted at Go Live so later edits do not change what the congregation sees.

4. **Interruptible fade transitions with tests.** `render/transition.rs` fades a slide out then in over an interpolated background, rebases on interruption without reversing progress, ignores duplicate target commands, and releases outgoing decks on completion. The unit tests name these cases, which suggests the author hit and fixed live-use glitches.

5. **Content-addressed media store.** Media is stored by hash (`MediaHash`, `cas_file_path`, `store_file_in_cas`) with thumbnails, so duplicate imports collapse and schedules refer to media by hash and extension. Dragging media onto a schedule row sets a per-item background that lives in the `.sdw` file, not in the song library.

6. **Crash handling aimed at volunteer operators.** Main-thread panics are written to `pending_crash.json`; on next launch a non-blocking banner lets the operator add a note and send or discard the report. Windows release builds have no console, so `report.rs` shows a native message box for fatal errors and startup warnings. Combined with `recovery.sdw`, a crash mid-service costs little.

7. **A hardened, signed self-updater for a one-person project.** Ed25519-signed `SHA256SUMS.txt`, per-package-format asset selection, a preflight probe of the new executable before replacement, rollback for AppImage and macOS bundles, prompts to save an edited schedule and reopen it after the update, and installer smoke tests on CI. System packages (deb, pacman) are deliberately left to the package manager.

8. **Language chosen once, no switcher.** UI strings live in `en.json` / `id.json`; `build.rs` turns them into typed `&'static str` structs, failing the build on unknown keys, mismatched placeholders or stray whitespace. The language comes from `SDW_LANG`, a `language` file (written by the NSIS installer next to the exe so all-users installs work), or the OS locale. Indonesian is a first-class locale, not an afterthought.

9. **Bible import by streaming transaction.** Zefania XML is parsed with `quick-xml` inside one SQLite transaction, so a broken file leaves nothing behind; verses sit in a `WITHOUT ROWID` table keyed `(bible, book, chapter, verse)`, making a passage lookup a single range scan.

10. **Platform pitfalls written down.** Notes on setting fullscreen at window creation on macOS (1 failure in 3 versus 3 of 3), differing `display-info` units on Windows, un-interceptable `Cmd+Q` and iced's lack of text outlines record real cross-platform findings.

## Tech stack

**Confirmed** (README, `Cargo.toml`, `AGENTS.md`): Rust edition 2024 with a pinned toolchain and MSRV; workspace crates `sdw-core` (pure domain, no GUI or SQL), `sdw-library` (`rusqlite` with bundled SQLite and FTS5, migrations via `PRAGMA user_version`), `sdw-media`, `sdw-app`; `iced` 0.14 (wgpu, daemon mode, `advanced`, smol executor), `wgpu` 27; vendored `ac-ffmpeg` over FFmpeg; `quick-xml`; `display-info`; `rfd`; `serde`/`serde_json`; `ureq` + `rustls` + `ring` for updates and reports; `cargo-packager` 0.11.8 driven by `packaging/package.py`; GitHub Actions for CI (clippy `-D warnings`, tests on three OSes, `cargo deny`) and tag-driven draft releases; Inter, JetBrains Mono and a Lucide subset embedded as fonts; static MSVC runtime on Windows.

**Inferred:** audio output is via a Rust audio crate (the media crate has `audio.rs` and the packaging lists ALSA); no remote control, NDI, or stage display appears in the tree; the Windows installer uses NSIS/WiX templates.

## Sources

- https://github.com/MikeNoppo/solideoworship-app
- https://github.com/MikeNoppo/solideoworship-app/releases
- https://github.com/MikeNoppo/solideoworship-app/blob/main/README.md
- https://github.com/MikeNoppo/solideoworship-app/blob/main/AGENTS.md
- https://github.com/MikeNoppo/solideoworship-app/blob/main/PRIVACY.md
- https://github.com/MikeNoppo/solideoworship-app/blob/main/Cargo.toml
- https://solideoworship.com/app
- https://solideoworship.com/privacy
