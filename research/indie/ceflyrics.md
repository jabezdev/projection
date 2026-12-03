# CEFLYRICS

CEFLYRICS (originally `CEFLIRICS` until v1.1.1) is a free, open-source Spanish-language church projection application for Bible passages, worship lyrics, photos, videos, and countdown timers, developed by Elias David Mansilla (GitHub `Dust-03`, Argentina) for a local congregation (`CEF`). The main presenter ships for **Windows 10/11 64-bit** as an unsigned NSIS installer (`CEFLYRICS-Instalador-*.exe`), paired with **CEFLYRICS Control** (a native Android WebView APK plus a mobile web remote for iOS/browsers) and a zero-install LAN viewer page for Smart TVs and secondary screens. It is licensed under **GPL-3.0-only** at no cost, with no accounts, cloud services, or paid tiers; the bundled `CEF` church logos in `assets/` are reserved outside the GPL. Development began on 2026-11-03 (repository created 2026-11-04), and the latest release is **v2.1.8 (2026-11-25)** (`main` sits at v2.1.1 while tags `v2.1.2`–`v2.1.8` live on tagged commits ahead of `main`, alongside historical `v0.1.0`–`v1.3.3` builds archived on 2026-11-27).

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-11-03 | `v0.1.0` (archived) | Clean-room spec (`docs/investigacion.md`), LAN video-sync prototype, Electron + Svelte 5 + SQLite skeleton, public-domain USFM Bibles, Spanish reference parser (`CEFLIRICS`). |
| 2026-11-04 to 11-08 | `v1.0.0` – `v1.2.5` | LAN TV viewer on port 8787, Android remote APK with PIN pairing, rename to `CEFLYRICS` (`v1.1.1`), TXT/OpenLyrics song and XML/USFM Bible importers, single-file backup, F11 fullscreen, custom NSIS installer. |
| 2026-11-16 | `v1.3.0` – `v1.3.3` | On-demand single-verse queries to cut RAM, GitHub auto-updater, automatic two-slide splitting for long verses, 5% proportional safe margins, separate Bible/song themes, text outlines, Holyrics JSON import. |
| 2026-11-18 | `v1.4.0` | Starred shortcuts integrated into the custom title bar with hover previews, bundled OFL font weights/italics, percentage margins, landscape layout on mobile remote. |
| 2026-11-21 | `v1.5.0` – `v2.1.0` | Phone photo/video uploads (`v1.5.0`), navy/gold *Cabina de transmisión* UI redesign with color-coded Bible book groups and remappable output keys (`v2.0.0`), full PC backup/restore from phone with console approval prompts (`v2.1.0`). |
| 2026-11-22 | `v2.1.1` – `v2.1.7` | Category filters on title-bar shortcuts, accent-insensitive song deduplication, multi-ring `text-shadow` outlines, automatic FFmpeg transcoding of phone videos for TVs (`v2.1.6`), Argentine legal/privacy terms in installer (`v2.1.7`). |
| 2026-11-25 | `v2.1.8` | ES5 transpilation, `-webkit-` CSS fallbacks, and XHR polling for legacy Smart TV browsers; dual port 80 + 8787 listener so TVs can connect using only the bare IP address. |

## Features (current version)

**Bible and lyrics**
- Bundles four public-domain Bibles compiled from USFM into `bibles.db` (Reina-Valera 1909, KJV, WEB, BSB) and imports user-supplied USFM (`.usfm`/`.sfm`) and XML Bibles (auto-detecting Zefania, OSIS, Beblia, and OpenSong schemas).
- Spanish reference parser (`jn 3 16`, `1 Co 13:4-7`, `primera de Juan 1`, single-chapter books like `Judas 3`), full-text FTS5 search, color-coded canonical groups (Pentateuch through Epistles), step-by-step book/chapter/verse picker, and natural-punctuation splitting of verses over 360 characters.
- Song library with FTS5 search, section labels (`Verso`, `Coro`, `Puente`, `Precoro`, `Intro`, `Final`), `//` stage-only notes stored in the schema, TXT/OpenLyrics/Holyrics-JSON import with title and lyric-body deduplication, and TXT folder export.

**Console, themes, media, and timers**
- Preview-before-live workflow (*Vista previa* → *Al aire*), dark/light operator console, animated SVG dove splash screen, and starred quick-access shortcuts (`Ctrl+1`–`Ctrl+9`) pinned directly in the window title bar with category filters and drag reordering.
- Independent typography and background styles for Bible vs. songs: 8 bundled OFL font families, weight, italic, line height, uppercase, shadow, multi-ring outline width/color, percentage margin, CSS gradients, or looping image/video backgrounds.
- Content-addressed (`sha256`) image and video library with background FFmpeg conversion to TV-compatible MP4, plus multiple concurrent timers (duration or target wall-clock time, fullscreen or bottom-right corner overlay, completion message).
- Four customizable live-override buttons (defaulting to `F8` Wallpaper/Logo, `F9` Background, `F10` Black, `Esc` Clear) whose labels, actions, and hotkeys sync to connected phones.

**LAN television output, mobile remote, and backups**
- Local HTTP/WebSocket server broadcasting live slides, timers, and media to up to 32 read-only Smart TV browsers (audio muted by default to prevent hall echo, toggleable centrally).
- Multi-operator phone control via browser or the self-hosted Android APK: PIN pairing, per-device revocable keys, landscape two-column view, gallery media upload, and full `.ceflyrics` database+media backup/restore.

**Not yet implemented (planned in `docs/investigacion.md`):** playlists/service order, stage-monitor view rendering `//` notes, side-by-side Bible versions, NDI output, voice-to-verse, and porting the Stage 0 frame-accurate video-sync engine into the main app.

## Innovative ideas

**1. Legacy Smart TV browser compatibility pipeline.** Rather than requiring HDMI distribution or modern streaming sticks, CEFLYRICS compiles a separate LAN viewer bundle (`vite.lan.config.ts`) transpiled through TypeScript to **ES5** (`iife`), avoiding CSS variables, `calc()`, `gap`, `inset`, and `classList`. Its shared `packages/render-engine` writes pre-2013 `-webkit-linear-gradient(90 - angle)` rules before standard gradients, falls back to `background-size` when `object-fit` is absent, and renders text outlines as two concentric rings of 24 unblurred `text-shadow` offsets because older TV WebViews paint `-webkit-text-stroke` over the glyph fill (`v2.1.4`–`v2.1.5`). If WebSockets fail within 4 s (`src/renderer/lan/main.ts`), the TV switches to 500 ms `XMLHttpRequest` polling (`/api/pantalla`), defers the 2.6 MB font sheet unless `document.fonts` exists, and prints uncaught JS errors + User-Agent onscreen during initial setup instead of leaving a blank screen.

**2. Bare-IP television entry with opportunistic port-80 binding.** Typing `:8787` with a TV remote is error-prone, so `LanServer` (`src/main/lan-server.ts`) binds its fixed port `8787` (retrying every 5 s if busy rather than shifting ports) while opportunistically opening a second listener on port `80`. When port 80 is free, the *Transmisión* panel instructs operators to enter only the bare IP on the TV; if another program holds port 80, it cleanly falls back to `IP:8787`, while QR codes always keep `:8787` to avoid local firewall/VPN port-80 traps. The server also records the host IP last used by a TV (`lan.lastIp`) and alerts the booth if DHCP changes it, displaying the NIC's MAC address for router reservation.

**3. Self-hosted 27 KB thin-shell Android remote with subnet probing.** The Windows installer embeds `ceflyrics-control.apk` and serves it over LAN at `/app.apk` via QR code, bypassing app stores and internet access (`docs/plan-control-movil.md`). `MainActivity.java` (~220 lines, zero third-party dependencies) is a pure shell: it sets `FLAG_KEEP_SCREEN_ON`, intercepts Android Back so an accidental tap sends the app to the background instead of closing, scans all 254 hosts on the phone's `/24` Wi-Fi subnet using a 48-thread pool against `/api/ceflyrics`, and loads `/control/` from the PC so desktop updates upgrade the mobile UI automatically.

**4. Console-approved, finite-use tickets for phone uploads and full backups.** Phones pair once with a 6-digit PIN (5 failed attempts lock the IP for 60 s) and receive a per-device 256-bit token stored only as a SHA-256 hash (`src/main/lan-control.ts`), so rotating the PIN for guests never breaks already-paired phones. When a phone requests to upload media or run a full PC `.ceflyrics` export/import, the PC console pops an approval prompt (*Permitir*, *Permitir siempre*, *Denegar*) naming the device and exact photo/video counts and byte size. Approval issues a short-lived random ticket (`issueTicket`) decremented once per uploaded file, keeping permanent device tokens out of HTTP URLs and blocking unapproved extra files.

**5. FFmpeg-only "TV-safe" background transcoding.** Volunteers frequently upload 4K 60 fps HEVC phone videos that Smart TV browsers cannot decode. `MediaService` (`src/main/media.ts`, `src/main/video.ts`) queues videos one at a time in the background—badging items *"Convirtiendo para la tele…"*—parses `ffmpeg -i` `stderr` directly without bundling `ffprobe`, and transcodes non-compliant files to 8-bit `yuv420p` H.264 High@L4.1 MP4 (`<=1080p`, `<=30 fps`, `+faststart`), transparently serving the new `.mp4` even if a saved style still references the old extension.

**6. Clean-room specification and Argentine statutory design.** Before coding, the author wrote `docs/investigacion.md` logging every external format or public spec consulted, prohibiting third-party GPL code reuse so the author retains sole copyright to grant a future GPL Section 7 linking exception for proprietary NDI DLLs, and cataloging 18 RV1909 versification shifts found in eBible USFM sources. Both the data model and installer terms (`assets/terminos-y-condiciones.txt`) explicitly encode Argentine statutes: Law 25.326 (classifying church rosters as sensitive religious data, banning visitor logs or prayer-request fields), Law 11.723 (shipping only public-domain Bibles), and Civil Code Art. 53 (consent reminders before projecting minors' images).

**7. NTP-anchored, dual-`<video>` seamless-loop LAN sync prototype.** Stage 0 built and Playwright-verified a standalone LAN sync prototype (`prototype/`, `tests/sync/`) ahead of the main app: receivers run 48-ping NTP bursts (lowest-RTT quartile median plus ppm drift estimation) against server `(anchorTime, anchorPos)` anchors scheduled at `T + 600 ms`. Clients measure frames via `requestVideoFrameCallback`, nudge `playbackRate` by 0.5–2% for 15–120 ms drift, and eliminate browser loop stutter (measured up to 175 ms) by pre-buffering two `<video>` elements from the same in-memory Blob and starting the standby player ~45 ms early, reaching `p95 <= 33.3 ms` across three simulated skewed clocks.

**8. Single-stream `.ceflyrics` binary backup format.** Rather than creating a ZIP archive, `BackupService` (`src/main/backup.ts`) writes one JSON header line (tables, theme settings, user-imported Bibles, and file byte lengths, omitting factory Bibles and phone auth tokens) followed immediately by concatenated raw media and thumbnail bytes. On import, it stream-slices each file by byte offset and validates every SHA-256 hash on disk before replacing SQLite rows inside a single transaction.

**9. Resolution-independent `em` geometry and low-RAM operator previews.** `packages/render-engine/src/index.ts` defines `1em` on the stage root as `min(width, height * 16/9) / 100` and runs a 7-step binary search (`fitText`, down to `MIN_FIT = 0.05`) whenever resize or font-load events fire, guaranteeing identical framing across 720p TVs, 1080p projectors, and ultrawide monitors. To spare modest church PCs from decoding three simultaneous video streams (preview, live thumbnail, and projector), console preview panes instantiate the exact same renderer with `playback: false`, automatically substituting cached `.thumb.jpg` stills (`docs/plan-etapa-1.md`).

## Tech stack

**Confirmed**
- **Desktop runtime & build:** Electron `45.2.2`, `electron-vite` 6, Vite 8, TypeScript ~6.0, Node.js 24/26, `electron-builder` 26 (per-machine NSIS installer running `netsh advfirewall` rules and `packElevateHelper`), `electron-updater` 6.
- **UI & rendering:** Svelte `5.57` (`$state` runes), custom framework-free DOM render engine (`packages/render-engine`), 8 bundled `@fontsource` / `@fontsource-variable` fonts (Figtree, Literata, Inter, Lora, Merriweather, Montserrat, Oswald, Playfair Display).
- **Backend, storage & media:** `better-sqlite3` 13 (SQLite with WAL and FTS5, `BBCCCVVV` integer verse IDs), Node `http` + `ws` 8, `qrcode`, `ffmpeg-static` 5.3, custom `cef-media://` protocol with HTTP `Range` support.
- **Android companion:** Native Java (`android.app.Activity` + `WebView` + `DownloadManager`), Android SDK 34, Gradle 8.7, JDK 17 (`ar.ceflirics.control`).
- **Testing & QA:** Vitest 5 (17 unit suites), Playwright (`@playwright/test` 1.64 running against Electron and Microsoft Edge for H.264 sync tests), `scripts/medir-rendimiento.mjs` RAM/CPU benchmark.

**Inferred**
- Windows is the sole shipped desktop target (`electron-builder.yml` strips macOS/Linux `better-sqlite3` prebuilds and sets `--win`), though the TypeScript/Electron codebase itself is largely OS-agnostic aside from NSIS firewall scripts.
- Commit trailers and branch names (`claude/...`, `Co-Authored-By: Claude Opus 5.5`) indicate AI-assisted development guided by detailed Spanish architectural plans.

## Sources

- https://github.com/Dust-03/CEFLYRICS
- https://github.com/Dust-03/CEFLYRICS/releases
- https://github.com/Dust-03/CEFLYRICS/blob/v2.1.8/CHANGELOG.md
- https://github.com/Dust-03/CEFLYRICS/blob/main/README.md
- https://github.com/Dust-03/CEFLYRICS/blob/main/docs/investigacion.md
- https://github.com/Dust-03/CEFLYRICS/blob/main/docs/plan-etapa-0.md
- https://github.com/Dust-03/CEFLYRICS/blob/main/docs/plan-etapa-1.md
- https://github.com/Dust-03/CEFLYRICS/blob/main/docs/plan-control-movil.md
- https://github.com/Dust-03/CEFLYRICS/blob/main/prototype/README.md
- https://github.com/Dust-03/CEFLYRICS/tree/v2.1.8/src
- https://github.com/Dust-03/CEFLYRICS/tree/v2.1.8/packages/render-engine
- https://github.com/Dust-03/CEFLYRICS/blob/v2.1.8/android/app/src/main/java/ar/ceflirics/control/MainActivity.java
