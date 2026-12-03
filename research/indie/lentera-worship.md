# Lentera Worship

Lentera Worship is a free, open-source presenter for song lyrics, Bible verses and worship slides, built by Kornelius Jonathan Manik (GitHub `Kornelius1`, Indonesia). It ships for **Windows only** (NSIS `-setup.exe` and `.msi`). The licence is **MIT OR Apache-2.0**, at the user's choice; the name and logo are reserved by a separate trademark notice. The current release is **v0.1.4 (2026-11-20)**. Installers are unsigned; the author says an application to SignPath Foundation is pending. It is very young (repo created 2026-10-18, no stars, a few dozen asset downloads at most per release). Checked 2026-12-03 from the source; the app was not run.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-10-18 to 10-22 | pre-release | First commit (folder then named `presentcraft-core`), slide groups, tags, slide editor, properties and background panels |
| 2026-11-09 to 11-14 | pre-release | Camera backgrounds, announcement messages, text box resizing, transitions, audio mixer removed, library moved into Rust |
| 2026-11-15 to 11-16 | pre-release | Text song import, Bible, custom protobuf schema for the `.pro` parser, menu bar |
| 2026-11-17 | v0.1.1 | Rename to Lentera Worship, GitHub Actions release, English/Indonesian release notes (earliest GitHub release listed) |
| 2026-11-18 | v0.1.2 | NDI runtime bundled in the installer; camera preview stutter fix |
| 2026-11-19 | v0.1.3 | `.lentera` session export/import with scope choice, `.probundle` import (per release notes), output resolution and fullscreen, UI refresh |
| 2026-11-20 | v0.1.4 | New app icon; dual licence and trademark files |

Open GitHub items on 2026-12-03 are mostly Dependabot updates.

## Features (current version)

**Library and slides**
- Groups holding songs, media, blank slides, live inputs and Bible slides; find (Ctrl+F), sort, move/copy, recent sessions.
- Slide grid with zoom, coloured section tags, optional background in thumbnails.
- Slide editor: layers, on-canvas text editing, inspector with px/pt/cm/in/% units, undo/redo, filmstrip.

**Songs**
- Paste lyrics with `[Section]` headers; import OpenLyrics XML, OpenSong and plain text.
- Import ProPresenter `.pro` files and `.probundle` archives.

**Bible**
- Downloads TSI, BFA (Indonesian), BSB and WEB from eBible.org; imports USFM zips. The loader can also read a bundled SQLite Bible in a separate build config.
- Reference entry with Indonesian and English book names and abbreviations, type-ahead, word search, drag/Shift selection.

**Output**
- Audience window that goes fullscreen on a second monitor, or opens as a 960×540 window on a single screen.
- Resolution presets and custom size; blank (B); separate foreground and background transitions (150 to 800 ms).
- Persistent background layer (video, image, colour, camera, NDI) with fit/fill, opacity, loop and mute; video transport in the preview.
- Announcement overlay in five styles: ticker, banner, lower third, corner card, full screen.

**Inputs and sessions**
- Webcams and **NDI sources as inputs**. The README and release notes say "NDI output", but the source at HEAD contains only NDI discovery and receiving; no sender was found.
- `.lentera` session files, 30-second autosave, multiple independent windows, light/dark theme variable (dark by default).

**Not present:** no remote control or phone app, no stage display, no cloud sync, no AI. A Musixmatch lyrics client exists in `lyrics.rs` but is commented out.

## Innovative ideas

Most of the app is conventional. These are the parts worth noting.

**1. Native ProPresenter import through a hand-written protobuf schema.** The app carries its own `schema.proto` for `rv.data.Presentation`, compiles it to a descriptor set at build time and decodes files by reflection with `prost-reflect`. It follows the selected arrangement, keeps group names and colours, converts RTF to text and turns each cue into positioned video, image, colour and text layers. Problems are returned as warnings rather than failing the whole bundle.

**2. Forgiving media relinking.** Paths inside a `.pro` file belong to the author's machine. `MediaResolver` tries the exact relative path, then a case-insensitive filename lookup up to four folders deep, using an index built lazily once and shared across the bundle. Absolute and `..` paths are rejected.

**3. Re-adding a Bible passage replaces it.** Each generated slide carries an `origin` key such as `bible:{translation}:{reference}`, and adding the same passage again removes the old slides first (`replace_slides`). Changing verses-per-slide or other options therefore does not leave duplicates. A Rust test checks that tags survive the replacement.

**4. One input box for reference and word search.** Typing `yoh 3:16-18` opens the chapter with the verses preselected, `yoh` suggests books, and anything else becomes a highlighted text search. Unrecognised references go to the backend parser before falling back to search. A request token discards stale results.

**5. Verse slides split by length.** "Auto" mode starts a new slide when the text would pass about 200 characters, instead of a fixed verse count (also offered). Verse numbers become superscript runs, and the translation attribution is placed only on the last slide, which helps with CC BY-SA terms.

**6. Section names understood in two languages.** Pasted headers such as `bait`, `reff`, `jembatan` or `penutup` map to Verse, Chorus, Bridge and Outro, with matching preset tag colours. Bare verses are numbered in order, and unknown names get a stable colour hashed from the name.

**7. Announcements as an independent overlay with canned messages.** The message layer sits apart from the slides, so a notice can run without losing the current lyric. It has saved quick messages (seeded with "car blocking the exit" and lost-key notices; double-click shows immediately), a live preview over the preview pane and an auto-hide timer.

**8. Cameras served as a local MJPEG stream.** Rust captures with `nokhwa` and serves frames from an `axum` server on `127.0.0.1` with a random port, passing MJPEG webcams through without re-encoding. All windows can share one capture; it reconnects after unplugging and stops only 3 seconds after release, so quick slide changes do not reopen the device. NDI frames are similarly shared per source and size, sent as JPEG over a Tauri channel.

**9. Portable session packages.** A `.lentera` file is a zip with a versioned manifest and copies of every referenced media file; absolute paths are rewritten to `media/...` and back on import. Media is stored uncompressed, JSON and `.pro` deflated, with limits on entry count, total size and unsafe paths. Export can include the workspace, the backgrounds or both.

**10. Isolated extra windows.** "New window", or opening a `.lentera` file, starts a separate process with its own temporary data folder that is deleted on exit. An operator can prepare or inspect another service without touching the main library.

## Tech stack

**Confirmed**
- Tauri 2.12, Rust edition 2024 (1.90+), about 4,100 lines of Rust.
- Plain HTML, CSS and ES modules with no framework or bundler; Font Awesome.
- `prost-build`/`prost-reflect`, `zip`, `rusqlite` (bundled), `reqwest` (rustls), `nokhwa`, `axum`, `jpeg-encoder`; `grafton-ndi` behind the `ndi` feature.
- Data as JSON files in the app data folder; some preferences in `localStorage`.
- Custom undecorated main window, restrictive CSP, backend-pinned download URLs.
- GitHub Actions release on tags; the NDI SDK is fetched encrypted from a private repository.

**Inferred**
- Rendering is WebView2 (DOM and `<video>`), the Tauri default on Windows.
- Mac and Linux are not targets in practice: icons exist and bundle targets are `all`, but CI builds only Windows and NDI paths are Windows-specific.
- Internal docs and comments are in Indonesian, which suggests the author's main audience is Indonesian churches, although the UI is mostly English.

## Sources

- https://github.com/Kornelius1/lentera-worship
- https://github.com/Kornelius1/lentera-worship/releases
- https://github.com/Kornelius1/lentera-worship/blob/main/README.md
- https://github.com/Kornelius1/lentera-worship/tree/main/lentera-worship/src-tauri/src
- https://github.com/Kornelius1/lentera-worship/tree/main/lentera-worship/frontend
- https://github.com/Kornelius1/lentera-worship/blob/main/.github/workflows/release.yml
