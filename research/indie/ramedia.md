# RAMEDIA

RAMEDIA (packaged as **RAMedia**, and developed internally under the earlier working name `rumedia`) is a free, open-source church and live-event multimedia presentation desktop application built by solo developer **Michael Yuswandi** (GitHub `michaelyuswandi`, Indonesia). It ships under the **GNU General Public License v3.0 (GPL-3.0)** at no cost. Releases target **Windows** (x64 NSIS and portable `.exe`), **macOS** (Apple Silicon `arm64` and Intel `x64` `.dmg`/`.zip`), and **Linux** (`arm64` `.AppImage` and `.deb` in `v0.1.0`, though omitted from the automated `v0.1.1` CI workflow), plus a browser-only development mode. The repository launched on 2026-07-24 with an already substantial ~50,800-line TypeScript/React codebase; the current version is **v0.1.1 (2026-07-27)**, with no public commits since that date (0 GitHub stars and single-digit installer downloads as of 2026-12-03). Checked from source and release metadata on 2026-12-03; binaries were not executed.

## Development history

| When | Version | What landed |
|---|---|---|
| Pre-2026-07-24 | internal (`rumedia`) | Private development of the ~50.8k-LOC app; legacy `rumedia.db` migration and backup compatibility retained in source |
| 2026-07-24 | v0.1.0 | Initial public GPL-3.0 commit, removal of internal design docs, GitHub Pages landing site (`docs/index.html`), and builds for macOS (`arm64`/`x64`), Windows (`x64`), and Linux (`arm64` `.AppImage`/`.deb`) |
| 2026-07-24 | post-v0.1.0 | Direct delete buttons on schedule rundown items and library table rows (songs, media, PDFs); cleanup of stray `refrensi` gitlink |
| 2026-07-26 | pre-v0.1.1 | Startup fatal-error dialog (`bootstrap.ts`) and initial GitHub Actions build workflow |
| 2026-07-27 | v0.1.1 | Controller fix switching song/media loaders to paginated queries (`loadSongPage`/`loadMediaPage`); automated GitHub Actions release publishing for Windows (`x64`) and macOS (`arm64`/`x64`) |

## Features (current version)

**Songs, templates, and library**
- Song library with SQLite pagination, title/author/lyrics filtering, tags, favorites, CCLI/key/tempo metadata, and an Easy Mode raw-lyrics parser (`[Verse]`, `[Chorus]`, `[Bridge]`, `[Intro]`, `[Outro]`).
- Five-layer slide and template composer (`base`, `background`, `media`, `overlay`, `text`) with interactive canvas positioning, typography, rotation, shadows, and per-layer opacity.
- EasyWorship 6/7 folder scanner and importer (`Songs.db` + `SongWords.db` RTF decoding, duplicate detection, selective import, and one-click rollback of all imported EasyWorship songs).
- Keyword-based Indonesian liturgical auto-tagger (`#Pujian`, `#Penyembahan`, `#Natal`, `#Paskah`, `#PerjamuanKudus`, `#AnakAnak`, `#Firman`) and heuristic lyric cleanup/line-splitting tool.

**Bible presentation**
- Bundled offline Indonesian *Alkitab Terjemahan Baru* (`TB`, `public/data/bible.xml.gz`), local `.xml`/`.xml.gz` import with MD5 checksum verification, and cloud translation browsing/downloading via the BibleBrain v4 API (`4.dbt.io`) by country and language.
- Instant book/chapter/verse lookup with live preview, fullscreen or lower-third presentation modes, optional verse numbers/version badges, and Scripture content themes.

**Media, PDFs, audio, and live capture**
- Managed local asset vault (`assets_media`, `assets_documents`, `assets_audio`, `thumbnails`) with automatic thumbnail generation, orphan-file cleanup, and single-click queue preview vs. double-click go-live behavior.
- Non-destructive Media Inspector for video clips: in/out trim points, end behavior (`loop`, `stop` with fade, or `hold` on final frame), `cover`/`contain` scaling, and per-asset volume.
- YouTube slide items resolved via oEmbed metadata, client-side PDF-to-JPEG multi-slide import, desktop screen/window capture via Chromium `desktopCapturer`, and an integrated BGM audio deck with per-track start/end bounds and fade-in/fade-out envelopes.

**Multi-output, stage, and remote**
- Arbitrary output channels targeting local Electron displays, paired LAN browser/OBS URLs, or NDI streams (720p/1080p, 30/60 fps, optional BGRA alpha key, and dedicated `broadcast-lyrics` lower-third mode).
- Four output roles (`audience`, `singer`, `worship-leader`, `confidence`) and seven built-in widget-based Screen Layout presets (`slideCanvas`, `currentLyrics`, `nextLyrics`, `previousLyrics`, `notes`, `sectionLabel`, `clock`, `timer`, `videoCountdown`, `showName`, `progress`, `logo`, `alert`) with custom transitions (`blend`, `cover`, `cube`, `drop`, `iris`, `page-flip`, `push`, `reveal`).
- Live presentation tools: freehand slide annotations (`pen`, `highlighter`, `line`, `text`), normalized virtual laser pointer, logo screen override, and slide-note or manual targeted alert banners.
- Built-in HTTP/SSE smartphone and tablet web remote (`/remote`), full ZIP backup/restore of database + media with automatic app relaunch, and bilingual Indonesian/English UI (`id` default).

## Innovative ideas

**1. Decoupled Content Themes and Screen Layouts with `follow` / `fallback` / `force` rules.** RAMEDIA separates *Content Themes* (5-layer visual templates whose text layers bind to semantic roles such as `lyrics-main`, `song-title`, `section-label`, or `scripture-reference`) from *Screen Layout Presets* (13 positionable stage/broadcast widgets). Each output channel defines a per-content-type (`song`, `scripture`, `presentation`, `media`) policy—`follow` the item's own styling, `fallback` only when unthemed, or `force` an output-specific template—and `songService.resolveSlideForOutput()` synthesizes tailored layer stacks per output ID on every slide change. Songs created in Easy Mode intentionally store zero physical `slide_layers` rows so one lyric item can simultaneously render as a full-bleed motion slide for the congregation, a 2-line transparent NDI overlay for OBS, and a high-contrast foldback grid on stage.

**2. Four-role PIN and master-code web remote modeled on church service teams.** Rather than guarding its `/remote` web controller with a single shared PIN, `main.ts` and `src/core/remote/types.ts` implement four distinct roles—`operator`, `presenter`, `worship-leader`, and `viewer`—each with separate credentials and a server-enforced permission matrix. Operators require a 6-character cryptographic master code for full control; presenters use a dedicated PIN granting slide navigation and black/clear/logo toggles without library access; worship leaders get their own PIN allowing them to search the song database and insert songs (`after-current` or `end`) into the live rundown without touching screen blanking; and viewers receive read-only monitoring. Every remote action carries a `commandId` that the server deduplicates over a 10-minute window and awaits main-window IPC acknowledgement on before returning success.

**3. Hybrid SSE DOM rendering + HTTP-signaled LAN WebRTC for browser outputs.** Paired browser/OBS receivers (`/browser-output/:pairingCode` in `BrowserOutputView.tsx`) combine two transports on a single page so both text sharpness and live capture stay optimal. Normal slide state, layouts, annotations, laser-pointer coordinates, and alerts stream as lightweight JSON over Server-Sent Events (`/events`) and render locally in DOM via `RoleOutputSurface` with HTTP byte-range media streaming. When desktop/window capture goes live, a hidden `WebrtcHostView` Electron window captures the source at 30 fps and negotiates a peer-to-peer `RTCPeerConnection` (`iceServers: []` for zero-internet LAN use) over simple HTTP polling endpoints (`/api/webrtc/.../offer|answer|ice`), fading in a `<video>` layer only while capture is active.

**4. Offscreen Chromium paint-hook NDI sender over a stdin C++ helper.** Instead of compiling a Node native addon against Electron's changing ABI, RAMEDIA ships a 136-line C++17 binary (`native/ndi-helper/ndi-helper.cpp`) that reads raw `BGRX` or `BGRA` bitmaps from `stdin` and transmits them via `NDIlib_send_send_video_v2`. For each NDI output channel, `main.ts` creates a hidden `offscreen: true` `BrowserWindow` (`transparent: true` when alpha keying is enabled), hooks `webContents.on('paint')`, resizes frames if needed, and pipes raw bitmaps to the child process while honoring `stdin` `drain` backpressure (`ndiRuntimeService.ts`). *(In `v0.1.1`, pre-built `ndi-helper` and `libndi.dylib` binaries are committed only for `darwin-arm64`, leaving Windows and Linux NDI marked unavailable out of the box.)*

**5. Dual-source output alerts: automatic slide-note cues plus output-targeted tonal banners.** `RoleOutputSurface.tsx` layers two non-destructive alert channels above live slides. First, any output can enable `source: 'slide-notes'`, which automatically pops up a timed banner (`durationMs`) displaying the current slide's attached note whenever that slide goes live—turning ordinary slide notes into hands-free stage cues. Second, operators can trigger manual `OutputAlertMessage` banners addressed to an explicit array of `targetOutputIds` (for example, nursery callouts on the audience screen or timing warnings solely on the worship leader's monitor) with localized severity badges (`INFO`, `PENTING`, `DARURAT`, `PESAN`).

**6. Detached workspace and preset editor windows with main-process dirty guards.** Opening Settings, Bible Settings, the Song Editor, or the Preset/Layout Editor (`workspaceWindows` and `presetEditorWindows` in `main.ts`) launches an independent native `BrowserWindow` rather than covering the live controller surface with a blocking modal. Each detached editor syncs its `dirty` flag to the Electron main process, which intercepts both individual window closes and full application quit (`Cmd/Ctrl+Q`) with native discard confirmations, and emits `saved` IPC events so the live controller hot-reloads updated songs or screen presets without interrupting projection.

**7. Indonesian worship shorthand & typo lyric formatter (paired with an unhooked GGUF downloader).** `aiService.ts` includes a background downloader for `Qwen2.5-0.5B-Instruct-GGUF` (~398 MB from Hugging Face) into `userData/ai-models/`, but `v0.1.1` bundles no LLM runtime and never invokes the model. Instead, `formatLyric()` runs an instant deterministic formatter tuned for lyrics pasted from Indonesian chat apps: it maps bilingual headers (`Verse`/`Bait`, `Chorus`/`Reff`), expands Indonesian SMS shorthand and common worship typos (`yg`→`yang`, `dgn`→`dengan`, `tuhn`→`Tuhan`, `yessu`→`Yesus`, `aleluya`→`Haleluya`) while preserving uppercase emphasis, and splits lines and slides to configurable character and line budgets.

**8. BibleBrain-to-`.xml.gz` offline compiler and renderer-side PDF rasterizer.** Rather than depending on cloud Scripture APIs during services, `bibleBrainService.ts` walks BibleBrain's paginated book endpoints, compiles verses into RAMEDIA's `<bible>` XML schema, gzips the payload with `pako`, and stores an MD5-hashed `.xml.gz` file locally alongside the bundled `TB` Bible. Similarly, `src/core/utils/pdf.ts` uses `pdfjs-dist` in the renderer to rasterize imported PDFs at 2× scale into cached per-page JPEGs (`saveCompiledPdf`, with an automatic `repairPdfMediaCache` self-heal path) so every local window and remote browser output serves PDF slides as instant static images (`/api/media/:id/pdf-page/:n`).

## Tech stack

**Confirmed**
- **Desktop & server:** Electron `^43.1.1` (`electron-builder` `^26.0.12`, `vite-plugin-electron` `^0.29.0`), Node ESM (`dist-electron/bootstrap.js`), custom privileged `ramedia-media://` protocol, and embedded Node `http` server on port `17884` (auto-incrementing on port collision). *(Both `README.md` and `docs/index.html` state "Electron 28+", whereas `package.json` uses Electron 43.)*
- **Frontend:** React `18.2`, TypeScript `5.2`, Vite `5.1`, Tailwind CSS `3.4`, Framer Motion `11`, Zustand `4.5`, React Router `6.22`, `react-resizable-panels`, Lucide & Phosphor icons, and a custom React Context i18n provider (`src/i18n/index.tsx` supporting `id` and `en`, despite `README.md` listing `i18next`).
- **Database & storage:** SQLite in WAL mode via `better-sqlite3` `^12.6.2` and `drizzle-orm` `^0.45.1` (with automatic `sqlite.backup()` pre-migration snapshots in `backups/automatic/`), `pako` `^2.1.0` (gzip Bibles), `adm-zip` `^0.5.17` (ZIP backup/restore), and `pdfjs-dist` `^5.6.205`. `paradox.js` is listed in `package.json` but unused in `src/`.
- **Native & streaming:** Custom C++17 `ndi-helper` (`native/ndi-helper/ndi-helper.cpp`) linked against `libndi` (`darwin-arm64` binary bundled), Chromium `desktopCapturer`, native WebRTC (`RTCPeerConnection`), and Server-Sent Events.

**Inferred**
- Primary development environment is Apple Silicon macOS targeting Indonesian congregations (`darwin-arm64` is the only bundled NDI binary, npm macOS scripts default to `--arm64`, commit timestamps use UTC+7, and default locale, comments, error strings, andbundled `TB` Scripture are Indonesian).
- Two features show unfinished integration at `v0.1.1`: `aiService.ts` downloads a GGUF model file without an inference engine, and `seedPlaylistService.ts` queries `playlists` / `playlist_items` tables declared in `schema.ts` that are omitted from the raw SQL `CREATE TABLE` block in `src/electron/database/index.ts` (while `ControllerView.tsx` currently holds playlists in React state).

## Sources

- https://github.com/michaelyuswandi/RAMEDIA
- https://github.com/michaelyuswandi/RAMEDIA/releases
- https://michaelyuswandi.github.io/RAMEDIA/
- https://github.com/michaelyuswandi/RAMEDIA/blob/main/README.md
- https://github.com/michaelyuswandi/RAMEDIA/blob/main/package.json
- https://github.com/michaelyuswandi/RAMEDIA/blob/main/media_management.md
- https://github.com/michaelyuswandi/RAMEDIA/blob/main/src/electron/main.ts
- https://github.com/michaelyuswandi/RAMEDIA/blob/main/src/core/models/outputSettings.ts
- https://github.com/michaelyuswandi/RAMEDIA/blob/main/src/electron/ndi/ndiRuntimeService.ts
- https://github.com/michaelyuswandi/RAMEDIA/blob/main/native/ndi-helper/ndi-helper.cpp
- https://github.com/michaelyuswandi/RAMEDIA/blob/main/src/electron/services/aiService.ts
- https://github.com/michaelyuswandi/RAMEDIA/blob/main/src/electron/services/bibleBrainService.ts
