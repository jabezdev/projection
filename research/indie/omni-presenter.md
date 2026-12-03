# Omni Presenter

Omni Presenter is a desktop workspace for live lyrics, Bible, media and visual designs, with browser tools for the team. It is published by the GitHub organisation OmniFaith, and the main human committer is `lewisHeart`. It is written in Rust, runs on Windows, macOS and Linux (x86-64 and ARM64), and is free under the MIT licence with a Ko-fi donation link. The interface is in English, Brazilian Portuguese and Spanish. The latest published release is **v0.8.4-alpha (16 November 2026)**; `main` was at 0.8.5-alpha (unreleased) on 19 November 2026, with about 152 commits, 9 stars and 2 forks.

Everything below comes from the repository's docs, release notes and source excerpts. The app was not run.

## Development history

| When (2026) | Version | What landed |
|---|---|---|
| 1 Nov | initial commit | Repository starts with an already substantial app |
| 2 Nov | 0.7.0 / 0.7.1-alpha | Release automation; lyrics, Scripture, media, designs, browser control, team chat; language-based default Bible |
| 8 Nov | 0.8.0-alpha | Setup wizard, shader themes, short slide commands, media conversion, operator profile picker, event recurrence |
| 10 Nov | 0.8.1-alpha | Hardware video decode, video audio, multi-item playlist projection, web stage next-stanza |
| 11 Nov | 0.8.2-alpha | Visual theme picker, Bible projection settings, Tab-based pane focus |
| 15 Nov | 0.8.3-alpha | Multi-slide designs with layer timeline, ZIP backup, document lyrics import, Web Hub, section separators |
| 16 Nov | 0.8.4-alpha | File associations, share-and-import over chat, missing-font resolver, flat ranked search |
| 15–19 Nov | 0.8.5-alpha (unreleased) | Design clipboard and image drop, OS wallpaper preview, vector text on web screens |

The pace is very fast: six published releases in about two weeks. The short public history suggests earlier development happened elsewhere (inference).

## Features (current version)

**Library and planning**
- Songs (folders, tags, linked versions), Bible, saved verses, images, video, audio, custom texts, designs.
- Events with recurrence rules and per-event default theme and wallpaper.
- Playlists with colour section separators, played marks and multi-selection; a quick bar of pinned items.
- Online lyrics search (LRCLIB) and web video via `yt-dlp`.

**Presenting**
- Separate preview and live state; a presentation dock with slide cards, jump-to-stanza and a timer module.
- Physical monitors and browser "virtual screens" (`/screen/<id>`), including transparent OBS and lower-third options.
- Transitions (cut, fade, slide, zoom, blur) with easing; video fit modes contain, cover and stretch.

**Themes and design**
- Static and animated shader themes; theme editor.
- Design studio with layers, multiple slides, entrance and exit animations and a track timeline.

**Team**
- Browser control at `/control` with operator-profile login; mDNS, direct IP and QR codes.
- LAN chat with channels, direct messages, files, voice messages, reactions and Bible or lyrics sharing.

**Data**
- SQLite workspace file, full ZIP backup and restore, per-item export.
- Import from TXT, MD, LRC, SRT, VTT, PPTX, DOCX, ODT and ODP (text only).
- Rebindable shortcuts, global search palette, interface themes, plugins.

Not found in the docs or tree examined: NDI, SDI, CCLI reporting, Planning Center, MIDI, cloud sync or AI features.

## Innovative ideas

**Aspect-conditional line breaks.** A lyric line can carry `|` or `[br]` (break only on 4:3) or `[16:9]`, `[9:16]`, `[21:9]`, and otherwise the marker collapses to a space. One song text therefore fits a projector, a portrait screen and an ultrawide wall without duplicate arrangements or extra slides. Evidence: `src/core/breaks.rs` and `docs/lyrics-import-example.txt`.

**Plain-text presentation markup.** Stanza-level `//` commands (font, colour, size, shadow, alignment, spacing, reference position), inline span tags, `#*chorus` labels and comments all live in the lyric text. Command names are accepted in English, Portuguese and Spanish, with one-letter shorthands. The same file carries `//title:`, `//artist:`, `//tags:` and `//folder:` metadata, so it round-trips as an importable format (`src/core/markup.rs`, the import example).

**Team chat as a content pipeline.** The app hosts a LAN chat that phones and browsers join. Operators drop songs, themes, designs or playlists into it and recipients get a card with one-click Import; shared messages can also be projected, pinned or added to the playlist (0.8.2 and 0.8.4 notes). It supports voice messages, with browser recording over HTTPS using a local certificate (`locales/en/chat.ftl`).

**Ad-hoc medley from a playlist selection.** Shift or Ctrl select several playlist items and project them as one continuous deck. Next flows across item boundaries, and video or audio starts when its slide is reached and pauses when you step back to text (0.8.1 notes, `SlideDeck::load_custom_slides_with_media`).

**Plugins that are data plus small sandboxed scripts.** A JSON package can add design components, operator tools, WGSL/GLSL backgrounds, interface themes and design templates. Component logic and drawing are Rhai scripts returning primitives, with hard limits on operations, depth and sizes; shaders are validated with `naga`; the manifest also allows JavaScript components and a web panel. The bundled "Stage Tools" pack has a scoreboard, goal progress bar, stopwatch, rotating notices and a plasma background, each with live buttons (`assets/plugins/stage-tools.json`, `src/core/plugins/`).

**Linked song versions.** A song can link to other arrangements, translations or recordings, shown in a side panel in the editor (`src/ui/modals/editor_versions.rs`). The links are included in backups.

**Profiles per operator and per event.** Startup asks who is operating, and shortcuts, dock height, card layout and Bible translation pins follow that operator. Each event separately remembers its last previewed theme, without changing what is live (`docs/system.md`, 0.8.2 and 0.8.3 notes). Browser control logs in with the same profiles.

**Quick bar that also scopes search.** Items can be dragged to a top shortcut bar. Global Bible search scans only the translations pinned there, falling back to all installed ones, which speeds search and removes noise (0.8.4 notes). Once a book name is typed, quick search blocks further letters so only reference characters can be entered.

**Preview over the real desktop wallpaper.** Transparent slides in preview and live monitors are drawn over the configured background or the host's detected OS wallpaper, so the operator sees what the physical screen will show (0.8.5 notes, `src/services/desktop_wallpaper.rs`).

**Missing-font resolution at import.** When an imported theme or presentation names an absent font, a dialog asks for the `.ttf`/`.otf` or a fallback and loads it without a restart (0.8.4 notes).

**Defensive restore.** Restoring a backup first writes a mandatory recovery ZIP and aborts if that fails, replaces the database in one transaction, never runs imported SQL, and closes without saving stale in-memory state (`docs/import-export.md`). Startup likewise refuses to fall back to an in-memory database when the workspace cannot open.

**Smaller touches.** Cards in the lyrics view use projection-accurate formatting and wrapping. The web stage view shows the next stanza dimmed under the current one, limited to two lines. Bible text can be split at natural speech pauses with continuation ellipses. Video ends the projection automatically when it finishes.

## Tech stack

**Confirmed** (`Cargo.toml`, docs, workflows)
- Rust 2024 edition; `eframe`/egui 0.37 and `winit`; WGSL shaders, GLSL for the web equivalents.
- SQLite via bundled `rusqlite`.
- `ffmpeg`/`ffprobe` as external processes for decode (optional hardware acceleration) and conversion; `rodio`/`cpal` for audio; `yt-dlp` for web video.
- `fontdue`, `fontdb`, `resvg`, `image` for rendering assets.
- `tiny_http` with TLS (rustls, or vendored OpenSSL on Windows), `rcgen`, `mdns-sd`, `argon2`.
- `rhai` and `rquickjs` for plugins; `naga` for shader validation.
- Fluent for localisation; web clients in TypeScript built with Bun and embedded at build time.
- Packages: NSIS installer and zip (Windows), tar.gz (macOS), AppImage, Flatpak and tar.gz (Linux). Windows and macOS builds are unsigned.
- Architecture: browser commands go into a bounded queue applied on the app thread; native and web outputs use separate rendering paths, with no pixel-identity guarantee.
- A single-instance loopback TCP listener with a token file hands double-clicked files to the running app (`src/services/ipc.rs`).

**Inferred**
- AI coding assistants are probably involved (`AGENTS.md`, very dense release notes, rapid output).
- The author is probably Brazilian: Portuguese plugin defaults and comments, pt-BR examples.

**Caveats**
- Alpha software, essentially one developer.
- The default database lives in the process working directory, so launching from elsewhere opens a different workspace.
- Some web assets and paths named in release notes may have moved since.

## Sources

- https://github.com/OmniFaith/omni-presenter
- https://github.com/OmniFaith/omni-presenter/releases
- https://github.com/OmniFaith/omni-presenter/tree/main/release-notes
- https://github.com/OmniFaith/omni-presenter/blob/main/docs/system.md
- https://github.com/OmniFaith/omni-presenter/blob/main/docs/operations.md
- https://github.com/OmniFaith/omni-presenter/blob/main/docs/import-export.md
- https://github.com/OmniFaith/omni-presenter/blob/main/docs/releases.md
- https://github.com/OmniFaith/omni-presenter/blob/main/docs/lyrics-import-example.txt
- https://github.com/OmniFaith/omni-presenter/tree/main/src
- https://github.com/OmniFaith/omni-presenter/blob/main/assets/plugins/stage-tools.json
