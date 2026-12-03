# Bible Song Pro (and Bible Song Pro Studio)

Bible Song Pro is a free church presentation tool for scripture and song, made by Johnson Olakotan (GitHub `Johnbatey`) and published at https://biblesongpro.app. The site describes it as "the live production console for scripture and song", used inside OBS, vMix and NDI. It ships in two generations. The original **Bible Song Pro** (repo `bible-song-pro`, v2.2.0 on 2026-08-26) is a set of HTML/JS panels loaded as OBS custom docks and browser sources, with an Electron wrapper. **Bible Song Pro Studio** (repo `bible-song-pro-studio`, v3.4.0 on 2026-09-26, created 2026-08-13, 102 stars) is a full Electron desktop console that replaces it and adds a projector window, a stage monitor, NDI output, a phone remote and live speech-to-verse detection. Studio targets Windows (NSIS installer), macOS (arm64 and x64 dmg/zip) and Linux (AppImage, deb). Studio is GPL-3.0-or-later (package.json and LICENSE); the older repo is NOASSERTION on GitHub and `UNLICENSED` in package.json. It is free to download. The repo's latest push was 2026-12-02. The website is a single-page app and its body text was not readable by plain fetch, so site claims here come from its meta description only; the details come from the READMEs, release notes, CHANGELOG, docs and source tree.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-03-12 | 1.0 | First release: OBS custom dock plugin with a unified control panel. |
| 2026-04-05 | 2.0.0 | Packaged desktop builds, vMix integration, song translation, in-app feedback, pinned and recent Bible references. |
| 2026-05-10 | 2.1.0 | AI Helper desktop app, cross-platform packaging. |
| 2026-08-13 | repo created | `bible-song-pro-studio` repo starts. |
| 2026-08-16 | Studio 3.0.0 | Rewrite as a dockable Electron console: live speech and verse detection, Greek/Hebrew word study, slide designer, NDI, remote web console, 227-language Bible engine. |
| 2026-08-17 | Studio 3.1.0 | Release (notes in repo). |
| 2026-08-26 | Studio 3.2.0 / BSP 2.2.0 | Bézier pen tool, spoken verse navigation, multi-accent speech dictionary, multi-tab song translation, detachable dock windows, `/display.html` parity for OBS browser source. BSP 2.2.0 takes the Studio look. |
| 2026-09-05 | Studio 3.3.0 | Bible grid picker (book, chapter, verse), OT/NT colour styling, live scripture auto-sync, app error boundary. |
| 2026-09-26 | Studio 3.4.0 | Theme Studio, drag-scrub number inputs, stage designer, audio DSP, multi-feed NDI, setlist manager, online lyrics search, 61 Vitest tests, CI. |

## Features (current: Studio 3.4.0)

- **Output:** audience window, stage (confidence) window, OBS/browser-source display page, native NDI output (full-screen program feed plus a separate lower-third feed), and OBS integration via `obs-service`. Cut and fade transitions with 60 fps crossfade, blackout, a custom standby cover (image or video loop), media fit/fill/stretch/crop.
- **Scripture:** 227-language Bible engine importing USFX, OSIS and XML translations (250 to 1,000+ supported); localized native book names; grid quick-picker; Strong's numbers and Greek/Hebrew word study; a licensing check script for bundled Bibles.
- **Songs:** section clustering into verse/chorus, OpenLyrics and ChordPro, primary plus translation projection, hymn-number search, online lyrics search and import, text-file import.
- **Service:** setlist manager (save, load, import, export), animated drag-and-drop queue holding Bibles, songs, media, announcements and notes; missing songs or Bibles in an imported setlist are re-fetched online or replaced in one click.
- **Design:** theme studio (typography, glass blur, strokes, radii, shadows, glow, separate Bible and song themes), canvas slide editor with snapping, alignment guides, vector shapes and a Bézier pen tool, stage layout designer with clock, timers, next-slide preview, chord notes and message banners.
- **Workspace:** dockable, stackable, lockable panels (dockview) with saved and exportable layouts; dock panels can pop out to separate windows.
- **Remote:** a web remote for phone/tablet with token auth (`verify-remote-auth`) and a QR code.
- **Audio/AI:** microphone DSP chain with noise suppression, VAD badge, stereo VU meters and headphone monitoring; live transcription with local models or Deepgram cloud.
- **App:** UI translated to English, Spanish, French and Portuguese; in-app update check; factory reset; global hotkeys (`Space`, `Esc`, `F5`, `Ctrl+F`).

## Innovative ideas

- **Hands-free scripture on screen from the pulpit audio.** Studio listens to the sermon (local Whisper via ONNX or MLX, or Deepgram cloud), parses spoken references and puts the verse on air or into the Bible panel. The parser (`live-scripture-parser.cjs`, `verse-detection-service.cjs`, `verse-index-service.cjs`) goes past "John 3:16": it handles spoken navigation ("next verse", jump to verse, chapter traversal), sound-alike book names and multi-accent phonetic dictionaries, spoken translation requests, KJV archaic-word lemmatization and "verbatim and semantic" matching, which also lets a speaker quote a verse without naming it. Evidence: 3.2.0 release notes, README, `scripts/test-live-scripture-parser.cjs`. Most worship tools need an operator to type each reference.
- **One state object, many outputs, no frame channel.** `docs/display-pipeline.md` states the design plainly: the operator renderer's store authors what is on air; the main process only retains the last snapshot (so a window opened mid-service catches up) and fans it out to the audience window, stage window, OBS browser display and NDI. Each display renders and animates locally from whole-state snapshots. The same flattening feeds the operator's own Program pane, so preview and projector agree without a round trip. A clean, testable model for multi-output sync.
- **Born in OBS.** The first product was a custom dock and browser source, so the lower-third and the stream are the primary output, not a side feature. Studio keeps that with separate NDI feeds for lower-third isolation and full-screen program, and an OBS/browser page with parity to the slide editor.
- **Greek/Hebrew study tied to the live sermon.** Strong's numbers, transliteration and definitions surface for words in the passage being spoken. Unusual for a presentation app (a Bible-study feature in the output path).
- **Studio-grade audio chain in a presentation tool.** Adaptive noise suppression, VAD, post-DSP headphone monitoring, mic hot-swap, de-zippered gain. It exists to feed the speech recogniser clean audio and doubles as a broadcast monitor.
- **Design-tool ergonomics.** Drag-to-scrub on numeric labels (hold Shift for 5x), alignment guides, a Bézier pen with graphic-design shortcuts (V, T, P, B, R). This borrows from Figma/Illustrator instead of the usual form-field theme editors.
- **Self-healing setlists.** Imported services with missing songs or Bibles trigger an online lookup or a replacement offer rather than failing; a 3.4.0 fix specifically stopped these load crashes.
- **Testing and verification culture for an Electron app.** More than 30 `verify:*` scripts (display parity, audience close, shutdown, port fallback, remote auth, NDI bundling, fonts render, Bible licensing) plus Vitest and CI. Many of them launch Electron to check real windows. Rare for a one-developer church tool.

## Tech stack

Confirmed (Studio package.json and source tree):
- Electron 33, electron-builder 25, Node 22 or newer; main process in CommonJS (`src/electron/*.cjs`), IPC split into `bible-ipc`, `display-ipc`, `media-ipc`, `window-ipc` with a registry wrapper.
- React 19, TypeScript 5.7, Vite 6, Zustand 5 (with hydration fallbacks), dockview for docking, `ws` for WebSocket, `sql.js` (SQLite in WASM), `sharp`, `jszip`, `qrcode-generator`.
- NDI through `koffi` FFI to the bundled NDI runtime (per-platform `@koromix/koffi-*` packages); OBS control via `obs-service.cjs`.
- Speech: `@huggingface/transformers` and a Whisper ONNX service, an MLX Whisper service (Apple Silicon), `@deepgram/sdk`.
- Tests: Vitest 5, happy-dom, Testing Library, GitHub Actions CI.
- Original BSP: plain HTML/JS/CSS panels, Electron wrapper, a Node feedback backend (`server/feedback-backend.js`), a `feedback-worker` folder, `bibles/` built by `scripts/build-bibles.js`, a `helper-app` for the AI helper.

Inferred: display transports are local HTTP/WebSocket endpoints served by the main process (the docs mention `/api/display/*` routes and `/display.html`); the website is a JS single-page app. Linux builds are x64 only (sharp and koffi packages list only x64 for Linux), and Windows is x64 only.

## Sources

- https://biblesongpro.app
- https://github.com/Johnbatey/bible-song-pro
- https://github.com/Johnbatey/bible-song-pro/releases
- https://github.com/Johnbatey/bible-song-pro-studio
- https://github.com/Johnbatey/bible-song-pro-studio/releases
- https://github.com/Johnbatey/bible-song-pro-studio/blob/main/CHANGELOG.md
- https://github.com/Johnbatey/bible-song-pro-studio/blob/main/docs/display-pipeline.md
- https://github.com/Johnbatey/bible-song-pro-studio/blob/main/package.json
- https://github.com/Johnbatey/bible-song-pro-studio/blob/main/RELEASE_NOTES_v3.2.0.md
