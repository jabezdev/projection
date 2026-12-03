# OpenWorship (Jay Cho)

OpenWorship is a free, MIT-licensed desktop worship presentation app for churches, written by Jay Cho (GitHub `jaycho1214`, Seoul, South Korea). It runs on macOS (`.dmg`), Windows (`.exe`) and Linux (`.AppImage`). It is a solo project built mostly with AI-assisted coding (the repo ships a `CLAUDE.md`). It is distinct from `OpenWorshipApp` and from inno8's "Open Worship". It is donation-funded through GitHub Sponsors and Buy Me a Coffee. The latest release is **v1.7.0 (2026-03-16)**, and `package.json` on the default branch reads 1.6.0. The repo is small (about 44 commits, a couple of stars at last check). The UI is in English and Korean, and the docs are in both languages. The app targets Korean-language services first.

## Development history

First commit 2026-01-11. Tags v0.9.0–v0.9.3 exist, then v1.0.0 onwards. The dates below come from the git log.

| When | Version | What landed |
|---|---|---|
| 2026-01-11 | v1.0.0–1.0.2 | Initial full app: songs, sessions, Bible, projection window, licence and README fixes |
| 2026-01-22 | (post 1.0.2) | Video playback synced between preview and projection; shortcut badges |
| 2026-02-15 | v1.0.3 / v1.1.0 | Per-content-type text settings, settings panel overhaul, slide transition fix; CI version sync from git tag |
| 2026-02-21 | v1.2.x | PDF support for OCR lyrics import |
| 2026-02-27/28 | (patches) | Windows video fix, 4K font-size range, single-monitor projection safety |
| 2026-03-09 | v1.3.0 | Better song search, projection sync, announcement UX, video hover preview |
| 2026-03-10 | v1.4.0 | Note overlay and image announcements; robust DB migration system |
| 2026-03-12 | v1.5.0 | Pixel-perfect live preview, unified song editor |
| 2026-03-14/15 | v1.5.1 / v1.6.0 | Setlist bug fixes, legacy `session_songs` removal, cross-platform cleanup |
| 2026-03-16 | v1.7.0 | Undo/redo rework, large unit/component/integration and Playwright E2E suites, Linux CI pinned to ubuntu-22.04 |

## Features (current version)

- **Sessions and setlists**
  - A *session* is one service's setlist and auto-saves.
  - Items are a unified `SetlistItem` (song, Bible, announcement), reorderable by drag-and-drop (dnd-kit).
  - Undo/redo covers setlist edits.
- **Songs**
  - Permanent SQLite library with search and a left-edge sidebar; songs drag into sessions.
  - Lyrics are plain text where blank lines split slides and `[Verse]`/`[Chorus]`/`[Bridge]` markers create sections.
  - A unified song editor.
- **Bible**
  - Translations (KJV, ASV, BBE and others) are downloadable.
  - Search by book, chapter and verse.
  - Display one verse per slide or the whole range on one slide.
  - Reference text has its own styling.
- **Notes and announcements**
  - Full-slide text, or an overlay banner at the top or bottom.
  - Image announcements.
  - Text or image **advertisements** as full slides or banners, with auto-rotation.
- **Import**
  - **AI OCR import**: drop images or PDFs and an OpenAI vision model extracts structured lyrics for review. The user supplies their own OpenAI key.
  - `.oworship` import and export of songs, sessions or the whole library, with skip / overwrite / copy conflict resolution.
- **Output and look**
  - A dual-window system: a control window plus a fullscreen projection window, with a live preview.
  - Video and image backgrounds (`.mp4/.webm/.mov`, `.png/.jpg/.gif/.webp`) with adjustable dimming.
  - Custom fonts (`.ttf/.otf/.woff/.woff2`).
  - Per-content-type size, colour, shadow, outline, alignment, padding and line gap.
  - Custom frames: 9-slice image borders or CSS borders, assignable per content type.
  - Slide transitions: none, fade, slide up, slide left.
  - Light, dark or system UI theme.
- **Control**
  - Full keyboard map: Space/→ next slide, ↑/↓ item, Tab section, 1–9 jump to a section or slide, B / `.` / Esc blank, V verse indicator, Cmd/Ctrl+Z undo.
  - Projection safety on a single monitor.

## Innovative ideas

1. **AI lyric import from photos and PDFs (OCR to structured slides).** Many small churches have lyrics only as scanned song sheets or PDFs. OpenWorship sends the image or PDF to a vision model (`gpt-5.2` through the OpenAI Responses API with structured outputs, `parseLyricsFromImage` in `src/main/services/openaiService.ts`). The model returns a parsed song (title, sections, slides) that goes to a review-and-edit step before saving. The system prompts (`ocr-lyrics.md`, `ocr-lyrics-pdf.md`) are kept as editable Markdown files in `src/main/prompts/`. Treating the model as a "typing-in" step, with human review and a bring-your-own-key model, is a workflow shortcut that classic presenters lack.

2. **Prompted "slide matcher" for sung audio (prototype).** `src/main/prompts/realtime-transcription.md` specifies a "Worship Slide Matcher" prompt. It listens to sung lyrics and outputs only `SONG-SLIDE` (for example `2-3`), or `0-0` for "stay". The rules are conservative: stay unless clearly different lyrics are heard, prefer the next slide, then the previous, then other slides, then other songs, and ignore congregation noise. It is tuned for Korean. I found no code in `src` that loads it, so it appears to be a design or experiment rather than a shipped feature. Even so, "model returns a slide index, with a hysteresis rule set" is an unusual take on automatic lyric following.

3. **Unified setlist item model with typed overlays.** Songs, Bible passages, notes and ads are all `SetlistItem`s with type guards, and the same session can show them as full slides or overlay banners. The database holds `songs`, `sessions`, `setlist_items`, `bible_*`, `frames` and `advertisements`. An older `session_songs` table was removed in v1.5.1. This is a clean data model, with announcements and ads as first-class setlist content rather than a separate module.

4. **Scheduled advertisements as slides or banners.** Churches commonly run rotating announcement loops. Here "advertisements" is a dedicated entity with its own service (`AdvertisementService.ts`) and provider, rotating automatically, and rendered by a separate `AdvertisementOverlay` layer in the projection renderer. The overlay layers (lyrics, note, ad, blank, video background) are separate components composed in `ProjectionRenderer`.

5. **Frames: 9-slice or CSS decoration per content type.** Slides can have decorative borders as either 9-slice images or CSS-defined (radius, shadow, colour), assigned per content type (song, Bible, note). This brings game-UI/web decoration ideas into a presenter and avoids a full theme/template designer.

6. **Single-source rendering for preview and output, with synced video.** v1.5.0 advertised "pixel-perfect live preview". Early commits fixed video playback sync between the preview pane and projection. The projection window uses the same React components as the preview, and state travels over Electron IPC through a preload bridge. Rendering the control-window preview with the real output component means the preview cannot drift from the output.

7. **Self-healing data migrations.** v1.4.0 was a "robust migration system to prevent data loss" for the local SQLite database (`~/.config/OpenWorship/songs.db`). For a solo-dev app updating weekly, schema versioning is a notable reliability measure, and it comes with an E2E test suite (Playwright) covering export/import and projection live preview.

8. **Korean-first and agent-assisted development.** UI i18n (react-i18next), Korean OCR/matching prompts and a 4K font-size range reflect a design for Korean church screens. Development is also steered by `CLAUDE.md` with architecture rules, which explains the rapid weekly cadence.

## Tech stack

**Confirmed** (README, `CLAUDE.md`, `package.json`)
- Electron 35, React 19, TypeScript 5.8 (strict), Webpack 5 (Electron React Boilerplate)
- Tailwind CSS 4 with shadcn/ui and Radix UI, dnd-kit, Sonner, react-router-dom 7, zod 4
- better-sqlite3 (songs, sessions, setlist items, Bible, frames, ads), electron-store (settings)
- OpenAI SDK 6 (`gpt-5.2` for OCR), react-i18next
- Jest and Testing Library for unit/component/integration tests; Playwright for E2E
- electron-builder with notarisation; GitHub Actions CI/publish, versioned from the git tag
- Control and projection renderers are separate windows (`src/renderer/control`, `src/renderer/projection`). The control side uses a layered context provider stack: Session → Setlist → Presentation → Media → Projection.

**Inferred**
- The projection window is a plain Electron `BrowserWindow` placed on a secondary display; it appears to use HTML5 `<video>` for backgrounds.
- There is no network or remote-control feature, no NDI or other video output, and no multi-user sync. It is a local-only single-operator app.
- The Bible text is stored in SQLite as per-verse rows downloaded per translation.

## Sources

- https://github.com/jaycho1214/openworship (README.md, README.ko.md, CLAUDE.md, package.json, `src/main/services/openaiService.ts`, `src/main/prompts/*.md`, git log and tags; cloned and read 2026-12-03)
- https://github.com/jaycho1214/openworship/releases
- https://github.com/sponsors/jaycho1214
- Local starting context: `research/indie/_candidates.md`
