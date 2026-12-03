# Prompt-Live

Prompt-Live is a free, open-source **stage prompter for live bands**: it shows lyrics with chords above them, colour-coded per singer, on an external stage screen, and mirrors the same view in real time to iPads/phones through a built-in web server. It is a prompter rather than a congregation-projection tool. The README positions it as a "free alternative to ProPresenter, OnSong and SongShow Plus". The developer is `jfpucheu` (GitHub; the author's local path in `CLAUDE.md` suggests the first name "Jeff", French-speaking). Platforms are macOS (Intel and Apple Silicon) and Windows 10/11 x64; the app is written in Python with PyQt6. The licence is **MIT + Commons Clause** (free to use, not to resell). Latest version at time of research is **v1.4.4 (2026-06-21)**, with about 40 commits and 3 stars. Unsigned and un-notarized builds are distributed as zips on GitHub Releases. Website: https://jfpucheu.github.io/prompt-live/ (EN/FR).

## Development history

The project is young: first commit 2026-05-15, eight tagged releases in about five weeks.

| When | Version | What landed |
|---|---|---|
| 2026-05-15 | v1.0.0 | First complete prompter: `.prompt` files, fullscreen display, auto-scroll, singer colours, built-in editor, SSE iPad sync (macOS) |
| 2026-05-17 | v1.1.0 | Bluetooth foot-pedal (HID keyboard) support |
| 2026-05-23 | v1.2.0 | Chords and lyrics split in sync when a line wraps (not tagged; commit only) |
| 2026-05-25 | v1.3.0 | Windows x64 build, PR pre-release CI, optional on-screen clock |
| 2026-06-04 | n/a | GitHub Pages website, sitemap, Google indexing |
| 2026-06-06 | v1.4.0 | Two-tab control window, chord transposition, auto-scroll, full iPad UI with remote control, mDNS `prompt-live.local`, 60fps scroll sync, FR/EN UI |
| 2026-06-19 | v1.4.1 | Pedal-driven auto-scroll mode |
| 2026-06-20 | v1.4.2-1.4.3 | Per-song `Vitesse:` header, speed 1-10, 60fps scroll, global Escape, bilingual README |
| 2026-06-21 | v1.4.4 | Dedicated "Mode" button and improved wake-lock on iPad |

## Features (current version)

- **Setlist**: point at a folder of numbered `.prompt` files (`01_...`, `02_...`); filename prefix defines order. The source docstring also mentions PDF/DOCX import (PyMuPDF, python-docx dependencies).
- **Display**: fullscreen prompter on any external monitor/projector, auto-selects the second screen, multi-screen all kept in sync. Right-click a screen thumbnail to flash an identification overlay on it.
- **Scrolling**: smooth auto-scroll at 60fps, speed levels 1-10, overridable per song; keyboard ↑↓ scroll, ←→ prev/next song.
- **Bluetooth pedal**: any HID-keyboard pedal; global key filter works when the app is unfocused. Scroll down/up, double-press at bottom/top changes song; pedal can also drive auto-scroll. Pedal key set is configurable in source.
- **Chords and lyrics**: chord lines auto-detected, shown above lyrics, aligned in a monospace font (PT Mono embedded). Transposition ±12 semitones. Show/hide chords.
- **Singer colours**: `@Name: colour` declarations; `[Section]@Name` colours a whole section, `Line @Name` a single line; stage notes in `(parentheses)` rendered italic grey.
- **Editor**: built-in WYSIWYG editor of `.prompt` files with live preview, transposition and per-song font sizes/colours.
- **iPad/tablet sync**: no app install, open `http://<ip>:8765` or `prompt-live.local`; tablet follows scroll live, shows setlist and can send commands back; wake-lock to keep the screen on.
- **Extras**: optional clock, FR/EN UI, per-song font and colour headers.

## Innovative ideas

1. **Plain-text `.prompt` format with singer tags as the data model.** A song is a text file with a small header (font sizes, colours, speed, transposition) and inline `@Name` tags that colour lines or whole sections per vocalist; chord lines are detected heuristically from the text rather than marked up. This targets multi-singer bands (who sings which line) rather than "slide per verse", and keeps songs diff-able and editable in any editor. Evidence: [FORMAT.md], README format section, `parsers.py` (`Song`, `Section.singer`, `PromptLine.color`, `is_chord_line`).
2. **Scroll prompter instead of slides.** Output is a continuously scrolling page with per-song auto-scroll speed stored in the file (`Vitesse:`), closer to a teleprompter than a slide deck. Speed can be driven from pedal, keyboard or tablet. This suits musicians who need full-song context and chords at once. Evidence: README, v1.4.2 commits, 60fps scroll commits.
3. **Foot-pedal gesture navigation.** A global key filter turns an ordinary Bluetooth page-turner into a complete controller: down scrolls, two presses at the bottom page advance to the next song, two at the top go back, and a mode makes the pedal trigger auto-scroll. Hands-free operation with no pedal-specific driver. Evidence: README pedal section, `_PedalFilter` in `main.py`, v1.4.1.
4. **Zero-install tablet followers over SSE + mDNS.** A stdlib `BaseHTTPRequestHandler` server serves a self-contained HTML/JS UI, pushes song and scroll state over Server-Sent Events (`/events`), accepts commands on `POST /cmd`, exposes `/setlist` and a PWA `manifest.json`, and announces `prompt-live.local` via zeroconf. Any browser becomes a stage monitor with no app store. Evidence: `web_server.py`, `requirements.txt` (zeroconf).
5. **One renderer, two outputs.** `renderer.render_html()` produces the HTML consumed by both the Qt `QTextBrowser` prompter and the iPad web view, so layout is identical on both. Chord alignment is solved by rendering chord names at chord size but the spaces at lyric size, keeping columns aligned across font sizes, and chords/lyrics are split together when a line wraps. Evidence: `CLAUDE.md` architecture notes, v1.2.0 commit.
6. **iPad keep-awake workaround.** Besides the native Screen Wake Lock API (HTTPS only), the web client plays a hidden muted looping video fed from a canvas `captureStream` and re-kicks it every 25 s to stop iOS Safari sleeping on plain HTTP. A pragmatic hack that matters for stage use. Evidence: `web_server.py` wake-lock code, v1.4.4.
7. **Set up for AI-assisted development.** The repo ships a `CLAUDE.md` architecture guide and a 478-line test suite run in CI, and the author's workflow clearly leans on an AI coding assistant. Evidence: `CLAUDE.md`, `test_suite.py`, `pr-build.yml` badge.

## Tech stack

**Confirmed**
- Python 3.12+, PyQt6 (≥6.4), PyMuPDF, python-docx, zeroconf (`requirements.txt`).
- ~4,450 lines across `main.py` (1368), `editor.py` (1143), `web_server.py` (959), `parsers.py`, `renderer.py`.
- Stdlib HTTP server with SSE on port 8765; mDNS name `prompt-live.local`.
- PyInstaller (`prompt-live.spec`, `build.sh`, `entitlements.plist`); GitHub Actions builds macOS Intel/ARM and Windows x64 on `v*` tags.
- Embedded PT Mono fonts; QTextBrowser for desktop rendering.

**Inferred**
- Single-user/local-only; no cloud, accounts, or telemetry.
- Little or no ProPresenter-style media, Bible or slide-background features (a prompter, not a projection suite).
- Bilingual French/English author base (French identifiers like `Titre:`, `Vitesse:` in the file format).

## Sources

- https://github.com/jfpucheu/prompt-live (README, `CLAUDE.md`, `FORMAT.md`, source tree, commit log, tags)
- https://github.com/jfpucheu/prompt-live/releases
- https://jfpucheu.github.io/prompt-live/
- `research/indie/_candidates.md` row for Prompt-Live
