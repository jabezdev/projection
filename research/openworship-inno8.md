# Open Worship (inno8)

Open Worship is a free, open-source church lyrics presentation app for Windows, macOS and Linux. It manages a local song library, builds service schedules ("setlists"), projects lyrics to a second screen, and can send the lyrics as an NDI video source to OBS, vMix or Wirecast. It is published under the GitHub account `inno8` (repository `inno8/open-worship`, GitHub account created 2026-03-05) and appears to be the work of a single developer: the repository has one contributor, commit author name "assignon", with package metadata giving the contact `dev@inno8.nl` (the `.nl` domain suggests the Netherlands, but no country is stated anywhere). There is no company, no pricing and no subscription; the README, the docs and `desktop/package.json` state an MIT license ("free for personal and commercial use"), although the repository tree contains no `LICENSE` file and GitHub's API reports no detected license. The first commit is dated 2026-03-15 and the first public release (v1.0.0) was published on 2026-03-20; the current version is **1.0.12**, released **2026-04-19**. The desktop app is an Electron + React + TypeScript application with a local SQLite database and an optional, separate Django backend for sync. Researched on 2026-12-03 from the GitHub repository (API metadata, source tree, all 81 commits, 12 releases, 26 issues), the project's GitHub Pages documentation site, and web searches. The project is very young (about one month of active commits, then a pause from 2026-04-19), small (3 stars, 0 forks at research time) and has no independent reviews, forum threads or press coverage that could be tied to it. The name is shared by several unrelated projects (see the end of "Development history").

## Development history

All dates come from the GitHub API (release `published_at`, commit author dates; times are UTC). The release pages on GitHub have empty bodies (the CI workflow sets `generate_release_notes: true`, but the notes are blank for every tag), so what each release contained is reconstructed from the commits between tags and from the version bumps in `package.json`. Tags v1.0.10 does not exist; the sequence jumps from v1.0.9 to v1.0.11.

| When | Version | What landed |
|---|---|---|
| 2026-03-15 (00:04 UTC) | (pre-release) | Initial commit: Django + DRF + Channels backend with Songs and Schedules APIs, text-file import endpoint and a WebSocket hub at `/ws/sync/`. Electron scaffolding followed 15 minutes later. |
| 2026-03-15 | (pre-release) | Same-day build-out of the desktop app: Library, Schedule, Presenter and Settings views styled to "Stitch designs"; SQLite persistence (issue #10) via `better-sqlite3`; text-file song import (#12); custom-text editor for schedule items; multi-display presentation window (#6); verse splitting and lyrics search; GO LIVE and controls moved into a top bar; Settings panel (#11). |
| 2026-03-16 | (pre-release) | Background image management (file-based, per-song background picker, presenter and output support). NDI output added: first with a mock fallback, then switched the same day to `koffi` calling the NDI Runtime DLL directly ("no SDK needed"), verified working with OBS; several fixes for garbled output, text size and the `app-bg` protocol. WebSocket sync client (#9, #14), user documentation (#13), splash screen with pre-checks (#15), electron-builder for all platforms (#16), GitHub Pages landing page (#17). |
| 2026-03-17 | (pre-release) | "API Integration" settings (API token with warning on clear, base URL, song/schedule/heartbeat endpoints, heartbeat interval default 60 min); song and schedule sync from an external REST API; heartbeat background check with desktop notifications; Electron-side `api:fetch` proxy to bypass CORS; songs from synced schedules saved to local DB; lyric formatting into 3-line verses; session schedule; app logo (#19). |
| 2026-03-19 | (pre-release) | Text-shadow sliders, presenter state persistence, black toggle, expanded docs; release workflow split into per-OS jobs with `workflow_dispatch`; CI fixes (the optional `grandiose` NDI dependency was removed since NDI uses koffi). |
| 2026-03-20 12:09 | v1.0.0 | First public release: Windows installer (NSIS `.exe`) and `.zip`, macOS arm64 `.dmg`, Linux `.AppImage` and `.deb`. |
| 2026-03-20 13:05 | v1.0.1 | "NDI not working in packaged builds" fix; version bump to 1.0.1. |
| 2026-03-20 13:54 | v1.0.2 | Auto-update notifications (electron-updater, GitHub provider). |
| 2026-03-20 16:30 | v1.0.3 | Shadow settings applied immediately to the live presentation; improved update UI (always-visible update button). |
| 2026-03-20 17:35 – 17:46 | v1.0.4, v1.0.5, v1.0.6, v1.0.7 | Four releases in about 11 minutes: reverted the new purple-gradient icon back to the original red logo, better update-check feedback with toast messages, `app.isPackaged` used for dev detection instead of `NODE_ENV`, logo not showing in production builds fixed. |
| 2026-04-05 00:59 | v1.0.8 | After a 16-day gap: Announcements view (images, text, videos), lower-third opacity setting, background image processing (1920×1080 and 1920×360 variants), Google Fonts (Montserrat, Poppins, Roboto) added to `index.html`. |
| 2026-04-05 01:09 | v1.0.9 | Lower-third text positioning refinement and announcements fixes. |
| 2026-04-07 15:15 | v1.0.11 | Collapsible sidebar, dynamic version display, text border (stroke) setting, search ranking in Library, announcements stored in the database, responsive presenter. (v1.0.10 was never published as a tag/release.) |
| 2026-04-19 14:50 | v1.0.12 | Schedule date shown inline with the schedule name; `schedule_date` API field supported. This is the latest release and the last commit on `master`. |
| 2026-04-19 → 2026-12-03 | none | No new commits or releases found. The repository's `updated_at` field shows 2026-06-12 (metadata change, not code). Two issues remain open: #1 "[Backend] Google Drive import integration" and #18 "Create binary release pipeline". |

Patterns
- **Cadence:** 81 commits in about five weeks (2026-03-15 to 2026-04-19), most of them in the first six days. 12 tagged releases, 8 of them on 2026-03-20 alone as the packaged-build and auto-update pipeline was debugged. After v1.0.12 there has been no activity for about 7.5 months at research time.
- **Development style:** the repo carries `CURSOR_BRIEF.md` and `CURSOR_TASK.md`, i.e. task briefs written for the Cursor AI editor, and early commit messages ("WIP: Electron scaffolding (to be completed in Cursor)", "match Stitch designs") indicate AI-assisted development and design mock-ups. The issue list (#2 – #24) reads like a generated backlog; issues were closed within days of creation.
- **Direction:** started as a Django-backed sync system and "a better alternative to EasyWorship" (from `CURSOR_BRIEF.md`), then moved to a local-first Electron app whose standout feature is NDI output for livestream lyric overlays; later work added announcements and sync with a church's external API (token plus endpoints), implying the author built it for a specific church workflow.
- **Recurring fixes:** NDI in packaged builds (v1.0.1), NDI garbled output / text size (2026-03-16), the custom `app-bg://` protocol for background images, logo and icon not showing in production builds, and update-check behavior.
- **Beta channels:** none. All releases are marked as full releases (`prerelease: false`); there is no beta or nightly channel. GitHub's "latest" is v1.0.12.
- **Ownership/company changes, pricing, controversies:** none found. No paid tier ever existed; the FAQ says "There are no subscriptions or in-app purchases."
- **Naming:** the docs site is published under two paths, `inno8.github.io/openworship` and `inno8.github.io/open-worship/` (both return the same Just the Docs site; the former redirects to a trailing-slash URL). The README links to the second. Unrelated projects with similar names exist: "OpenWorship" on SourceForge (a different GPL lyric app), `cleo876.github.io/open-worship` (another project), and the Calvin Institute's "Open Worship" music resource; none of these appear related to this product.

## Features (current version)

Source of truth: the GitHub Pages docs (`docs/*.md` in the repo), the README, and the source code of v1.0.12. Where the docs and the code disagree, this is noted. Nothing here is Pro-only: there is a single free edition.

### Service planning / playlist ("Schedules")
- Multiple named schedules (default name "Sunday Service"), each with a date; one is "active". Schedules auto-save; they can be renamed (pencil icon), duplicated, loaded and deleted (per the user guide). Notes field exists in the database.
- Schedule item types are exactly three (database `CHECK` constraint): `song`, `custom` (custom text with a title and free text) and `blank` (black slide).
- Add songs from a searchable grid on the right side of the Schedule view with a "+" button (appended to the end); reorder with up/down arrows per row (the user guide also mentions drag-to-reorder, but the building-schedules doc and code describe arrows); remove with an X.
- "Session schedule": songs added from the Presenter's Songs tab on the fly show in the Schedule tab.
- Schedule date displayed inline next to the name (v1.0.12). The "Schedule" menu entry was hidden in the sidebar in a March 17 commit; schedule management then happens in the Present view ("Back to Schedules").
- Schedules can also be pulled from an external API (see Integrations).

### Songs and lyrics
- Song fields: Title, Author, Lyrics, Tags (comma-separated), and an optional default background per song.
- Section markers on their own line in square brackets: `[Verse 1]`, `[Verse 2]`, `[Chorus]`, `[Pre-Chorus]`, `[Bridge]`, `[Intro]`, `[Outro]`, `[Tag]`, `[Refrain]`; any label is accepted and shown as the section title.
- Automatic slide splitting: about 3 lines per slide; long sections are split into parts titled like "Verse 1 (1)", "Verse 1 (2)". If no marker starts the lyrics, `[Verse 1]` is added.
- Library: search matches title, author, lyrics and tags; results are ranked (title match 3, author/tag 2, lyrics 1 — added in v1.0.11). Add, edit, delete (confirmation, cannot be undone). Deleting a song does not remove it from existing schedules.
- Inline editing of a single verse's text from the Presenter (an "edit verse" modal) and of the whole song (an "edit song" modal).
- Import: `.txt`, `.text` and `.lyrics` files, one song per file, multiple files at once. First line is the title; an optional second line like `by Name`, `Author: Name` or `Artist: Name` is the author.
- No chords, no CCLI/SongSelect integration, no translation/multi-language lyric layout, no song-history or usage reporting found in the docs or code.

### Chords and music
- Not present. No chord charts, transposition or audio playback.

### Bible / Scripture
- No built-in Bible module or verse lookup. Scripture can be shown only by typing it into a Custom-text schedule item (the docs give "John 3:16 — For God so loved the world…" as an example).

### Slides and presentations (PowerPoint / PDF / Keynote)
- Not supported. The FAQ states that importing from PowerPoint or ProPresenter is not possible directly; only plain-text files are imported.

### Media (images, video, audio, backgrounds)
- Backgrounds: solid color presets or any custom color, plus imported images (`jpg`, `jpeg`, `png`, `webp`; multi-select import). On import each image is converted to PNG at 1920×1080 and a second 1920×360 "lower-third" variant is generated (cropped from the bottom of the full image; images under 500 px tall or wider than 4:1 are treated as ready-made banners and scaled to 1920×360). Files are stored by UUID in the user data folder and served through a custom `app-bg://` protocol.
- A default background in Settings; per-song override in the Library; a per-slide background change in the Presenter's Preview panel.
- Announcements view (added v1.0.8) with three tabs: Images (lower-third images), Text (text announcements) and Videos. The file pickers accept `image/*` and `image/*,video/*`; items are stored as data URLs in SQLite. In the code, a "video" announcement is sent to the output as a slide whose background image is the stored file, and the NDI renderer loads backgrounds with a browser `Image` object, so true video playback on the NDI/projector output is not evident from the source (inferred; the docs do not describe video playback).
- Text announcements have formatting options stored as JSON: bold, italic, underline, font size (default 48 px; capped at 32 px in lower-third mode), text align (left/center/right), text color, and display mode (`lower-third` or `full-screen`), with an optional background image.
- No audio playback, no looping motion backgrounds, no media library beyond images.

### Live input (cameras, NDI in, capture)
- None. The app only sends (NDI output); it does not receive cameras, NDI sources or capture devices.

### Text styling and themes / templates
Settings → Appearance (all global; there are no per-song or per-slide text themes or templates):
- Font family: dropdown with System Default, Poppins, Roboto, Montserrat (these three loaded from Google Fonts in `index.html`, so they require internet access on first load), Georgia, Times New Roman, Arial, Verdana, Segoe UI, Courier New.
- Font size: slider 8–200 px, step 2 (default 4rem = 64 px; the docs mention a default of 62 px).
- Font weight: 100–900, step 100 (default 400).
- Text color (default `#ffffff`).
- Text shadow: blur 0–20 (default 8), offset X 0–10 (default 2), offset Y 0–10 (default 2), shadow color (default `rgba(0,0,0,0.8)`).
- Text border (stroke): width 0–10, color (added v1.0.11).
- Lower-third background opacity: 0–100 %, step 5 (added v1.0.8).
- Text position: Center or Lower Third.
- Text is centered, wrapped at 90 % of the frame width, with a line height of 1.4× the font size.

### Transitions and animations
- None found. Slide changes are instant; there are no fades, motion backgrounds or transitions in the docs or renderer code.

### Audience output and multiple screens
- A frameless, fullscreen, always-on-top, skip-taskbar Electron window is opened on the chosen display (Settings → Display → Presentation Output; "Auto (Primary)" or a named monitor). If none is chosen, the first non-primary display is used, otherwise the primary.
- GO LIVE / STOP buttons: GO LIVE sends the current Preview to the output; the button turns green and shows "● STOP". Single click on a verse updates Preview (and Live if already live); double-click pushes it live and turns GO LIVE on. "→ LIVE" sends Preview to Live.
- Black button / `B` key: immediate black output; pressing again or advancing restores the previous slide (the store keeps `slideBeforeBlack`).
- Presenter layout: left panel with Schedule and Songs tabs, centre verse/slide list, right Preview and Live panels (wider side panels and smaller previews after a March 17 change); responsive presenter layout added in v1.0.11; collapsible sidebar (v1.0.11).
- The main window is 1400×900 by default (minimum 1000×700).

### Stage / confidence display
- None. There is no stage display, notes view or separate confidence monitor.

### Remote control and mobile apps
- None for operating the presenter. There is no phone/tablet remote, web remote or companion app.
- The optional backend exposes a WebSocket hub for data sync (songs/schedules changes), not for remote control.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)
- NDI output, enabled in Settings → NDI Output with a configurable Source Name (default "Open Worship"); the status line reads "Broadcasting as <name>".
- Two frame sizes: **Center** = 1920×1080 (full screen) and **Lower Third** = 1920×360 (a strip to place at the bottom of a 1080p canvas, Position Y 720 in OBS). Default text position in the store is Lower Third.
- Frames are rendered in the app window with an `OffscreenCanvas`, read back with `getImageData`, converted RGBA→BGRA and sent through NDI's `NDIlib_send_send_video_v2` at a declared 30000/1001 (29.97) fps, progressive. Frames are only re-rendered when the slide changes (cached by serialized slide JSON).
- Alpha: when no slide is live, or the slide is blank/blacked, the frame is fully transparent (alpha 0), so OBS shows nothing. The video format is BGRA, so alpha is carried in the stream; however, a live slide fills the frame with the background (default `#000000`), so overlay transparency in practice relies on lowering the lower-third opacity or on chroma keying. The docs recommend a solid green (#00FF00) background and an OBS Chroma Key filter (similarity about 400, smoothness about 80). The FAQ also suggests OBS Color Key on black.
- Docs: install NDI Tools / NDI Runtime from ndi.tv/tools, install the DistroAV OBS plugin (the FAQ still links the older `obs-ndi/obs-ndi` repo), add an "NDI™ Source" in OBS. Also compatible by description with vMix and Wirecast. Firewall ports 5960–5969 are mentioned for troubleshooting; wired Gigabit Ethernet is recommended.
- A "Mock mode" ("NDI MOCK") runs the pipeline without sending a real stream when the NDI Runtime is not found.
- OBS Window Capture of the presentation window is documented as a fallback (no transparency).
- Platform note: the NDI loader looks only for Windows paths (`C:\Program Files\NDI\NDI 6 Runtime\v6\Processing.NDI.Lib.x64.dll`, NDI 5, `NDI_RUNTIME_DIR_V6/V5`, NDI Tools and x86 locations). There is no macOS/Linux library lookup in `NdiKoffi.ts`, so real NDI output is evidenced only on Windows.
- No SDI, no HDMI capture, no RTMP, no direct streaming.

### Timers and messages
- None. No countdown timers, clocks or stage messages. (Text announcements, above, are the closest equivalent.)

### Integrations
- **External REST API sync (generic):** Settings → API Integration with API Token (show/hide, with a confirmation warning before clearing an existing token: "This token connects Open Worship with an external app where songs and schedules are synced…"), API Base URL, Song Retrieval Endpoint, Schedule Retrieval Endpoint, Heartbeat Endpoint, Heartbeat Interval in minutes (1–1440, default 60). Requests use `Authorization: Bearer <token>`, go through an Electron main-process `net.fetch` proxy to avoid CORS, and accept lyrics under several field names (`lyrics`, `text`, `content`, `body`) and `schedule_date`/`scheduleDate`. A "sync" button in the Library fetches songs; schedules auto-sync on startup; a heartbeat checks for changes and shows desktop notifications for new songs/schedules. This is designed for a specific external system; no named product is mentioned in the repo.
- **Backend WebSocket sync:** Settings → Backend Sync with a WebSocket URL; the client reconnects automatically (starting at 1 s delay) and handles JSON events with an `event` field.
- No Planning Center, CCLI SongSelect, ProPresenter, MIDI, DMX or Stream Deck integration.
- The Library shows an "Import from Google Drive" button on the empty state, but it has no click handler in v1.0.12; Google Drive libraries are in the backend `requirements.txt` and open issue #1, so this is a placeholder, not a working feature.

### Cloud, sync and collaboration
- Local-first; works offline ("Do I need an internet connection? No."). Optional self-hosted Django backend (`backend/`) with REST endpoints for songs (`/api/songs/`, `search`, `import_txt`, `set_default`) and schedules (`/api/schedules/`, `add_item`, `reorder`, item delete) plus a WebSocket at `/ws/sync/`. There is no hosted/cloud service operated by the author, no accounts and no multi-user editing.

### Import/export and backup
- Import songs from `.txt`/`.text`/`.lyrics`; import background images; import announcement images/videos.
- Export Backup (Settings → Data Management): a JSON file named `open-worship-backup-YYYY-MM-DD.json` containing app version, export time, songs, schedules and a few settings (font size, family, weight, text color, default background). There is no restore function ("no built-in restore from backup yet" per the FAQ). "Clear All Data" resets the app after a confirmation dialog. A "Library Stats" line shows song and schedule counts.
- No OpenSong, OpenLP, EasyWorship, ProPresenter, CCLI or OpenLyrics import/export.

### App, settings and languages
- Sections: Library, Schedule (hidden in the sidebar later), Present, Announcements, Settings. Settings groups: Backend Sync, API Integration, Display, NDI Output, Appearance, Backgrounds, Keyboard Shortcuts (read-only reference list), Data Management, About.
- Keyboard shortcuts (Presenter, when focus is not in a text field): `Space`, `→`, `↓` next slide (at the end of an item it moves to the next schedule item); `←`, `↑` previous slide; `B` black screen; `Enter` toggle GO LIVE; `Esc` stop live. The in-app list shows only five lines (the `Enter` shortcut is documented on the website but not in the Settings list).
- Splash screen with pre-checks on startup (issue #15), app logo (red circle with text lines), collapsible sidebar.
- Auto-update: `electron-updater` checks GitHub Releases on launch in packaged builds; downloads are not automatic (`autoDownload = false`), the user is notified and chooses to download, then restart to install (`autoInstallOnAppQuit = true`). An always-visible update button and toast feedback exist.
- UI language: English only; no localization files found. UI is a dark theme (backgrounds `#1a1a2e`, `#16213e`, `#0f3460`, accent `#e94560`) with inline styles.
- Platform notes in docs: Windows SmartScreen warns because the app is not code-signed ("More info → Run anyway"); on macOS right-click → Open the first time (Gatekeeper). Release assets are macOS arm64 only (no Intel build listed) and Linux x64 (`.AppImage`, `.deb`).

### Licensing and pricing
- Free, no subscription, no ads, no in-app purchases. License stated as MIT (README, docs, `package.json`); no `LICENSE` file is present in the tree, though the README links to one and mentions a `CONTRIBUTING.md` that is also absent. There is no Pro tier.

## Tech stack

### Confirmed
- **Desktop shell:** Electron `^36.3.0` (`desktop/package.json`), main process in `desktop/electron/main.ts` (compiled to `desktop/dist-electron/main.js`), preload script with `contextIsolation: true` and `nodeIntegration: false`. Bundled Chromium is evidenced by `desktop/release/win-unpacked` committed to the repo (`LICENSES.chromium.html`, `ffmpeg.dll`, `libEGL.dll`, `libGLESv2.dll`, `vk_swiftshader.dll`, `vulkan-1.dll`, `d3dcompiler_47.dll`).
- **UI:** React `^19.1.0` + TypeScript `^5.8.3`, Vite `^6.3.4` with `vite-plugin-electron`, TailwindCSS `^4.1.4` (plus heavy inline styles), Zustand `^5.0.4` (with the `persist` middleware) for state. Views: `Library.tsx`, `Schedule.tsx`, `Presenter.tsx`, `Settings.tsx`, `Announcements.tsx`, `SplashScreen.tsx`, `Sidebar.tsx` under `desktop/src`. Fonts: Montserrat, Poppins, Roboto from Google Fonts (`desktop/index.html`).
- **Output rendering:** the audience output is a second Electron `BrowserWindow` (frameless, fullscreen, always-on-top) loading the same app at the `#/presentation` hash route. The NDI frames come from a separate `NdiFrameRenderer` (`desktop/src/ndi/NdiFrameRenderer.ts`) that draws text, background and shadows onto an `OffscreenCanvas` (2D context) and sends the RGBA bytes over IPC (`ndi:sendFrame`) to the main process.
- **NDI:** `koffi ^2.15.2` FFI loads `Processing.NDI.Lib.x64.dll` from the installed NDI Runtime and calls `NDIlib_initialize`, `NDIlib_send_create`, `NDIlib_send_send_video_v2`, `NDIlib_send_destroy`, `NDIlib_destroy` (`desktop/electron/ndi/NdiKoffi.ts`). A development note, `desktop/docs/NDI-Runtime-only-alternatives.md`, records that the `grandiose` native module could not be built without the NDI SDK, which is why FFI was chosen; `grandiose` was removed from the dependencies. `desktop/test-ndi.js` is a standalone test script. `asarUnpack` keeps `koffi` and `better-sqlite3` outside the asar archive.
- **Video playback:** none in the output path beyond what Chromium provides in the renderer; the `ffmpeg.dll` in the Electron bundle is Electron's standard one.
- **Database/storage:** `better-sqlite3 ^12.8.0` in the main process, file `open-worship.db` in Electron's `userData` folder, WAL journal mode; tables `songs`, `schedules`, `schedule_items` (foreign keys with cascade delete) and `announcements`; a migration adds `defaultBackground` to songs. Settings and sync configuration are persisted by Zustand `persist` (browser local storage). Background images are plain files in a `backgrounds` folder under user data, served through `protocol.handle('app-bg', …)`.
- **Networking for remotes/sync:** a browser `WebSocket` client with automatic reconnection (`WebSocketSync.ts`) for the optional backend; `net.fetch` in the main process for the external REST API with Bearer-token auth (`ipcMain.handle('api:fetch')`). No embedded web server and no remote-control endpoint in the desktop app.
- **Backend (optional, not bundled in the installers):** Django `>=5.0,<6.0`, Django REST Framework 3.14+, `django-cors-headers`, Channels 4 with `channels-redis` and Daphne (ASGI), but `settings.py` uses `InMemoryChannelLayer` ("Use Redis in production") and SQLite (`django.db.backends.sqlite3`); also `google-api-python-client` and Google auth libraries (for the unfinished Drive import), Pillow, `python-dotenv`, pytest/pytest-django. Apps: `songs`, `schedules`, `config`. `CURSOR_BRIEF.md` says "Django 6" while `requirements.txt` pins below 6.0.
- **Packaging/updater:** electron-builder `^26.0.6`, appId `com.inno8.openworship`, targets: Windows NSIS (not one-click, user can change install directory) and zip, macOS dmg (category `public.app-category.utilities`), Linux AppImage and deb. `electron-updater ^6.8.3` with the GitHub provider (owner `inno8`, repo `open-worship`); release assets include `latest.yml`, `latest-mac.yml`, `latest-linux.yml` and `.blockmap` files. CI: `.github/workflows/release.yml` builds on `windows-latest`, `macos-latest` and `ubuntu-latest` with Node 20 on tags `v*` and publishes with `softprops/action-gh-release@v2`. Installers are unsigned (the docs say so).
- **Installer sizes (v1.0.12 release assets):** Windows setup about 101 MB, Windows zip about 139 MB, macOS arm64 dmg about 128 MB, AppImage about 136 MB, deb about 103 MB. Assets are duplicated under two filename styles (hyphenated and with spaces/dots).
- **Repository composition (GitHub linguist, bytes):** HTML 15.2 M (inflated by the committed `LICENSES.chromium.html`), JavaScript 590 K, TypeScript 402 K, Python 30 K, CSS 2 K. Prerequisites in the README: Node.js 18+ and Python 3.10+ (backend only).
- **OS requirements:** not stated by the author. Release assets imply Windows (x64, NSIS), macOS (arm64 only), Linux (x64 AppImage/deb). Electron 36 itself requires Windows 10+, macOS 11+, and a recent Linux distribution.

### Inferred
- **Platform maturity:** NDI loading code only contains Windows DLL paths, so on macOS and Linux the app will almost certainly run in NDI "mock mode"; the docs describe NDI only with Windows-style tools.
- **Frame rate/performance:** the declared 30000/1001 fps is the metadata passed to NDI; because frames are only re-rendered on slide changes (and the code sends the cached frame), the actual send rate depends on the caller in `useNdiOutput.ts`; the CPU path (canvas → `getImageData` → IPC → RGBA→BGRA copy in JS → FFI) is software-only and not GPU accelerated. Memory use is expected to be typical of Electron apps (the author gives no figures).
- **Development tooling:** brief documents for Cursor and the "Stitch designs" reference suggest Cursor and Google Stitch were used in design and coding; this is inferred from commit messages and file names, not from a statement.
- **Target audience:** a single church's livestream workflow (API sync with token/heartbeat, lower-third NDI strip), rather than a general multi-church product.
- **Author location:** Netherlands is a guess from the `.nl` contact domain only.

## Sources
- https://github.com/inno8/open-worship (repository; README, tree, commits)
- https://api.github.com/repos/inno8/open-worship (repo metadata, created/pushed dates, stars, forks, license field, languages)
- https://api.github.com/repos/inno8/open-worship/releases (12 releases v1.0.0–v1.0.12, asset names and sizes)
- https://api.github.com/repos/inno8/open-worship/tags
- https://api.github.com/repos/inno8/open-worship/commits?per_page=100 (81 commits)
- https://api.github.com/repos/inno8/open-worship/issues?state=all (issues #1–#24)
- https://api.github.com/repos/inno8/open-worship/contributors
- https://api.github.com/repos/inno8/open-worship/git/trees/master?recursive=1 (full file tree)
- https://api.github.com/users/inno8 (account creation date)
- https://raw.githubusercontent.com/inno8/open-worship/master/README.md
- https://raw.githubusercontent.com/inno8/open-worship/master/CURSOR_BRIEF.md
- https://raw.githubusercontent.com/inno8/open-worship/master/CURSOR_TASK.md
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/package.json
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/index.html
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/electron/main.ts
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/electron/database.ts
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/electron/ndi/NdiKoffi.ts
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/electron/ndi/NdiOutput.ts
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/electron/preload.ts
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/docs/NDI-Runtime-only-alternatives.md
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/src/ndi/NdiFrameRenderer.ts
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/src/stores/presentationStore.ts
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/src/views/Settings.tsx
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/src/views/Presenter.tsx
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/src/views/Library.tsx
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/src/views/Announcements.tsx
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/src/services/apiSync.ts
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/src/services/WebSocketSync.ts
- https://raw.githubusercontent.com/inno8/open-worship/master/desktop/src/services/heartbeatService.ts
- https://raw.githubusercontent.com/inno8/open-worship/master/backend/requirements.txt
- https://raw.githubusercontent.com/inno8/open-worship/master/backend/config/settings.py
- https://raw.githubusercontent.com/inno8/open-worship/master/backend/songs/views.py
- https://raw.githubusercontent.com/inno8/open-worship/master/.github/workflows/release.yml
- https://raw.githubusercontent.com/inno8/open-worship/master/docs/index.md
- https://raw.githubusercontent.com/inno8/open-worship/master/docs/getting-started.md
- https://raw.githubusercontent.com/inno8/open-worship/master/docs/user-guide.md
- https://raw.githubusercontent.com/inno8/open-worship/master/docs/adding-songs.md
- https://raw.githubusercontent.com/inno8/open-worship/master/docs/building-schedules.md
- https://raw.githubusercontent.com/inno8/open-worship/master/docs/running-a-service.md
- https://raw.githubusercontent.com/inno8/open-worship/master/docs/ndi-obs-setup.md
- https://raw.githubusercontent.com/inno8/open-worship/master/docs/keyboard-shortcuts.md
- https://raw.githubusercontent.com/inno8/open-worship/master/docs/faq.md
- https://inno8.github.io/open-worship/ (published documentation site, Just the Docs theme)
- https://inno8.github.io/openworship/docs/ (same site under the alternate path)
- https://inno8.github.io/openworship/ndi-obs-setup (published NDI & OBS guide)
- https://obsproject.com/forum/threads/openworship-for-lyrics.162965/ (checked; an unrelated user thread about a differently named "openworship" program, no information used)
- Web searches for "Open Worship inno8 openworship github" and "inno8.github.io/openworship NDI lyrics OBS vMix" (results confirmed the repository, the docs site, and the existence of unrelated similarly named projects at https://sourceforge.net/projects/openworship/ and https://cleo876.github.io/open-worship, not used for facts)

No app-store listings, Reddit threads, review-site entries, interviews or release-note pages for this product were found.
