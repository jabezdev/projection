# LyricDisplay

LyricDisplay is a free, open-source real-time lyric control, multi-output projection, and broadcast overlay application for church worship services, live streams, concerts, and stage productions. It is developed by lead developer Peter Alakembi (GitHub `PeterAlaks`) with co-developer David Okaliwe (credited together as the LyricDisplay Team on `lyricdisplay.app`, with small pull-request contributions from GitHub users `arekku17`, `psyirius`, and `phdalandan`); neither developer states a country on GitHub or the website, though the donation system on `lyricdisplay.app/donate` processes payments in Nigerian Naira (`NGN`) via Paystack and defaults to `NGN` when the browser timezone is `Africa/Lagos`. Source code is licensed under `GPL-3.0-or-later` with a separate `TRADEMARK` notice reserving the LyricDisplay name and logos; the software is completely free (`$0`), has no paid or Pro tier, requires no user account, and is funded only by voluntary donations. It runs on Windows 10/11 (x64 NSIS installer and Microsoft Store package), macOS 13 Ventura or later (Apple Silicon `arm64` and Intel `x64` DMG/ZIP), and Linux (`x64` AppImage), while serving browser-based audience, stage, timer, multiview, OBS Dock, and mobile/web remote interfaces from an embedded local server. Development began with the initial Git commit on 2025-08-05 (`v1.0.1` tagged 2025-08-09), the first public release on the OBS Studio Forums (`v4.4.0`) landed on 2025-10-15, and the first GitHub Release (`v4.8.0`) was published on 2025-10-21; the current release is **7.0.3** (published **2026-11-30**, alongside LyricDisplay NDI Companion **1.1.0** on the same date, with one post-release commit on 2026-12-01). Researched on 2026-12-03 from the `PeterAlaks/lyric-display-app` and `PeterAlaks/lyricdisplay-ndi` GitHub repositories (source trees, documentation, API specs, 804 commits, 60 tags, 52 main releases, 11 companion releases, and 26 issues/pull requests), the official website (`lyricdisplay.app`), the Microsoft Store listing, and the OBS Studio Forums resource and discussion thread.

## Development history

All release dates below are UTC `published_at` timestamps from GitHub Releases, supplemented for August–October 2025 by Git commit timestamps, non-release tags, and the OBS Studio Forums version history.

| When | Version | What landed |
|---|---|---|
| 2025-08-05 – 2025-08-12 | Pre-release / `v1.0.1` | Initial commit (`2025-08-05`), unpacked Windows `.exe` build (`2025-08-06`), drag-and-drop `.txt` loading, output sync button, `v1.0.1` tag (`2025-08-09`), `electron-updater` integration (`2025-08-10`), and in-app lyric search (`2025-08-11`). |
| 2025-08-29 – 2025-08-30 | `v2.0` – `v2.1.0` (commits) | Search result navigation, bracketed translation-line grouping, New Song Canvas creation/editing, lyric cleanup formatting, dark mode toggle, download progress window, and eased output display toggle transitions. |
| 2025-09-06 – 2025-09-27 | `v3.x` cycle (commits) | Secondary controller web panel, setlists, initial online lyrics search, recent files and unsaved-changes guard (`2025-09-14`), JWT authentication for the Socket.IO server (`2025-09-19`), OS-backed secure token storage and join-code pairing (`2025-09-20`–`27`), and NSIS installer config (`2025-09-25`). |
| 2025-10-06 – 2025-10-16 | `v4.0` – `v4.4.5` | Zustand store selectors, list virtualization (`react-window`), full-screen output mode (`v4.0` commit `2025-10-11`), beta online lyrics provider libraries, QR-code join-code auto-connect, line-splitting parser, and first public OBS Studio Forums release (`v4.4.0` on `2025-10-15`, `v4.4.5` on `2025-10-16`). |
| 2025-10-21 | `v4.8.0` | First GitHub Release (Windows x64 NSIS `.exe` only, 253.7 MB): EasyWorship Song Import Wizard, two additional online lyric providers, improved search ranking, in-app feature help modal, and refactored Connection Diagnostics. |
| 2025-10-22 | `v4.9.0` | Fixed white background in vMix/Wirecast and white flashes in OBS; added in-app Integration Guide under the Help menu. |
| 2025-10-25 | `v5.0.0` | LRCLIB and ChartLyrics online providers, welcome splash screen, keyboard workflow shortcuts, settings help modal, "Max lines before text resize" autosizer control, lowercase `i` cleanup capitalization, and 3-second hover tooltips. |
| 2025-11-02 | `v5.2.0` | Collapsible advanced sections in Output Settings, automatic multi-line lyric grouping, manual line ungrouping from the control panel, lyric transition animation settings, and fixed background band height option. |
| 2025-11-10 | `v5.7.0` | Dedicated Stage monitor output (`/#/stage`) with current/next lyric lines, custom messages, and timer; external display detection for second-screen projection; hands-free lyrics Autoplay; Connection Diagnostics client-count fix. |
| 2025-11-18 | `v5.8.0` | First multi-platform release adding macOS (`arm64` and `x64` DMG/ZIP) and Linux (`AppImage`, plus `.deb` and `.rpm` in this version only); startup loading window, timestamp-driven Intelligent Autoplay, and built-in Output Settings templates. |
| 2025-11-24 – 2025-11-28 | `v5.8.1` – `v5.8.3` | Per-output enable/disable switches, saving `.ldset` setlists to disk, quit confirmation, multi-monitor fixes, LAN video background rendering improvements, Windows backend process teardown fix, and HTML stripping in update notes. Linux `.deb`/`.rpm` assets dropped in favour of `AppImage`. |
| 2025-12-05 – 2025-12-07 | `v5.9.0` – `v5.9.5` | System-installed font discovery (`font-list`), custom colour picker (`react-colorful`), setlist limit raised to 50 items, keyboard font-list navigation, LAN multi-PC video streaming fixes, and auto-updater bridge fix. |
| 2025-12-17 | `v5.9.12` | Section marker recognition and grouping in the lyrics list, LRC timestamp authoring/saving in New Song Canvas, toast sound mute toggle and icon updates (PRs #3, #4, #6 by `psyirius`), and OpenAPI/AsyncAPI documentation specs (`psyirius` PRs #2, #5 merged `2025-12-20`). |
| 2025-12-19 – 2025-12-23 | `v5.10.0` – `v5.10.8` | Multi-item lyrics list context menu, "Always Show Background" switch for fullscreen mode, silent in-place saves in New Song Canvas, coalesced undo/redo with cursor/scroll state, fractional background band opacity, and longer backend startup timeouts for slower PCs. |
| 2026-01-02 | `v6.0.0` | "New Year Update": custom desktop top menu bar replacing the native Electron menu, loading existing `.txt`/`.lrc` files into the canvas editor, dark mode header toggle, and loading-window z-order fix. |
| 2026-01-14 | `v6.1.0` | Setlist export to A4 PDF and TXT (titles-only or full lyrics), multi-resolution Preview Outputs modal, multi-file drag-and-drop, text alignment controls, section-tag insertion buttons in canvas, and setlist keyboard shortcuts. |
| 2026-01-24 – 2026-02-07 | `v6.2.0` – `v6.2.5` | User-saved custom Output Settings templates (`v6.2.0`), Open Hymnal publication year metadata and remote-client settings reset fix (`v6.2.1`, issue #7), LAN IP detection and mobile controller connection fixes (`v6.2.5`, PR #8 by `arekku17`), and macOS Gatekeeper `xattr -cr` instructions. |
| 2026-03-05 | `v6.2.10` | EasyWorship 2009 Paradox database support (`paradox-reader`, fixing issue #10) and PowerPoint (`.pptx`) folder import wizard. |
| 2026-03-12 – 2026-03-16 | `v6.3.0` – `v6.3.1` | "Q1 2026 Update": NDI output via the separate `lyricdisplay-ndi` companion (`v1.0.0`–`v1.0.3`), MIDI and OSC external hardware/software control, User Preferences modal, letter-spacing/tracking control (PR #12 by `phdalandan`), platform-aware integration guides, and automatic `better-sqlite3` Electron ABI rebuilds (`v6.3.1`). |
| 2026-04-04 – 2026-04-19 | `v6.3.10` – `v6.3.12` | Custom outputs `Output 3`–`Output 6` with NDI registry sync, quick parser popover, repeatable refrain/chorus markers, stage-only lines, hardware-acceleration and auto-update preferences (`v6.3.10`); line-spacing control and independent fullscreen typography/margin overrides (`v6.3.11`); Project Output display-assignment modal and `stageMessages` manager (`v6.3.12`). |
| 2026-05-03 – 2026-05-06 | `v6.3.15` – `v6.3.16` | Dedicated Timer Control module and `/time` display route, JWT secret rotation UI (`v6.3.15`); reusable User Media library modal, fullscreen custom image/logo element overlay, interactive tutorial popovers, and removal of dead Vagalume and Hymnary.org lyric providers (`v6.3.16`). |
| 2026-05-20 – 2026-06-01 | `v6.4.0` – `v6.4.3` | OBS Source Creator via OBS WebSocket (`v6.4.0`); lazy route loading, production crash logging, OOM crash recovery window, and fixes for main-process memory ballooning when Timer Control stayed open (`v6.4.1`–`v6.4.3`). |
| 2026-06-07 – 2026-06-13 | `v6.5.0` – `v6.5.3` | Live Safety Mode, Production Readiness pre-service health modal, Operator Action Log modal with export, OSC commands for Intelligent Autoplay and zero-based `/setlist/load` (issues #15–#17), `Escape` to close fullscreen projections (issue #14), and bundled worship background images (`v6.5.3`). |
| 2026-06-28 – 2026-07-04 | `v6.6.0` (tag) – `v6.6.2` | LyricDisplay Dock (Beta) headless mode for OBS Custom Browser Docks (issue #13), Lyric Video Studio with audio + `.lrc` timeline and FFmpeg MP4 export, UI refresh, and browser-source memory leak fixes (`v6.6.1`); triple-checked LRC timestamp UI exposure and per-second timer auto-fit memory fix (`v6.6.2`). |
| 2026-07-14 – 2026-07-25 | `v6.7.0` – `v6.7.1` | DOCX, RTF, and Markdown lyric file imports, revamped First-Run Tour, Microsoft Store AppX packaging config, and graceful handling of unsigned macOS update checks (`v6.7.0`); Timer Scheduler (`.ldsch` agenda automation), Preview Lines safety mode, and removal of dead ChartLyrics provider (`v6.7.1`). |
| 2026-08-06 – 2026-08-11 | `v6.8.0` – `v6.8.1` | Indexed in-app File Navigator, `/preview` multiview route, clean URLs without `#` hash, NDI Companion offline ZIP installer, opt-in anonymous launch telemetry, and packaging slimming that cut the Windows installer from 233 MB to 120 MB and macOS `arm64` DMG from 986 MB to 136 MB (`v6.8.0`); visual gradient angle dial and backend/OSC port-collision guards (`v6.8.1`). |
| 2026-08-21 – 2026-08-28 | `v6.8.4` – `v6.8.6` | Offline MilkDrop/Butterchurn WebGL visualizer backgrounds (26 presets) for Lyric Video Studio and fullscreen outputs, Connected Outputs status strip, "Reset LyricDisplay" factory-reset action, and hardened ZIP extraction (`v6.8.4`); NDI unzip hotfix (`v6.8.5`); 3-digit millisecond LRC timestamp fix (`v6.8.6`, issue #24). |
| 2026-09-08 – 2026-10-19 | `v6.8.7` – `v6.8.12` | Configurable production backend port (`v6.8.7`); unified updater window (`v6.8.8`); NSIS installer Windows Firewall rule checkbox and toast-based display disconnect alerts (`v6.8.9`); 42 additional Open Hymnal hymns (bringing the bundle to 337) and static-IP false-alarm fix (`v6.8.12`). |
| 2026-10-28 | `v7.0.0` | One-year anniversary release: Structured Song Editor saving deterministic `.ldsong` files, automatic `Documents/LyricDisplay/Lyrics` library, play-order arrangements and repeatable `[Bridge]`/`[Tag]`/`[Verse]` markers, per-output Song Credits & CCLI footer, EasyWorship/PPTX conversion to `.ldsong` with metadata, presentation clicker support, `Shift + letter` and OSC `/lyricdisplay/section` jumps, duplicate songs in setlists, graphite dark-by-default UI, Live/Cued tally & status bar, low-memory direct-rendered previews, isolated server event handlers, and Electron 45 upgrade. |
| 2026-11-07 | `v7.0.1` | One-step batch conversion of indexed `.txt` libraries to `.ldsong`, four Time Display flash modes, full keyboard shortcuts inside LyricDisplay Dock, selectable audio output device for toast sounds, and saving online/mobile-draft/Dock songs as `.ldsong`. |
| 2026-11-18 | `v7.0.2` | Kinetic typography transition engine (8 presets, 3 intensities, 2 templates), `Lines per Slide When Pasting` preference, smart paste cleanup (stripping chord lines, SongSelect footers, and hymnal stanza numbers with Undo), Intelligent Autoplay mid-song start/resync (issue #26), and Windows update per-user/per-machine scope preservation. |
| 2026-11-30 – 2026-12-01 | `v7.0.3` | `lyricdisplay://import-schedule` deep links and authenticated HTTPS Schedule Sources for Timer Control; NDI Companion `v1.1.0` with one OS process per NDI output, straight-alpha conversion, held-frame resend, and Live/Degraded/No Signal health badges. One post-release commit (`2026-12-01`) refactored store persistence for output presence heartbeats. |

### Patterns

- **Release cadence:** Extremely rapid, steady iteration — 804 commits across 16 months (`790` by `PeterAlaks`), producing 60 Git tags and 52 GitHub Releases in the 13 months between `2025-10-21` and `2026-11-30` (roughly one release every week, alternating larger feature milestones like `5.0`, `5.7`, `6.0`, `6.3`, `6.6`, `6.8`, and `7.0` with quick bug-fix point releases). Across GitHub Releases, installers have been downloaded 11,631 times (`9,275` Windows, `1,854` macOS DMG, `502` Linux), while the OBS Studio Forums resource lists 37,793 views/downloads.
- **Beta channels:** No separate beta or nightly release channel exists on GitHub (`prerelease: false` on all 52 releases; `electron-updater` tracks `releaseType: "release"`). Experimental subsystems are instead shipped behind `(Beta)` labels inside stable releases, such as online provider libraries in `v4.4.0` and LyricDisplay Dock (Beta) since `v6.6.0`/`v6.6.1`.
- **Direction and scope discipline:** LyricDisplay started in August 2025 as a simple local browser-source lyric overlay for OBS/vMix and expanded into a full lyric production suite (multi-output projection, stage display, timers/schedules, NDI, MIDI/OSC, `.ldsong` authoring, kinetic typography, and MP4 lyric video export). However, the maintainer actively guards its lyrics-focused scope: when contributor `phdalandan` submitted PRs #18 and #19 in July 2026 adding a full Bible/Scripture search and projection mode backed by `bible-api.com`, Peter Alakembi tested and declined to merge it (`2026-07-06`), stating that scripture expanded LyricDisplay beyond its core direction until he decides whether scripture belongs as an optional module or separate workflow.
- **AI-assisted workflow:** The repository includes an `AGENTS.md` contributor/agent guide, and the OBS Studio Forums listing carries an explicit "AI Usage Disclosure" stating that AI tools assist with code generation, debugging, research, UI exploration, documentation, and testing while product direction, architecture, review, and maintenance remain under Peter Alakembi's responsibility.
- **Recurring engineering and fix themes:**
  - *Long-run memory and process isolation:* `v6.4.1`–`v6.4.3` and `v6.6.1`–`v6.6.2` fought Chromium/Electron OOM crashes caused by Timer Control polling and per-second auto-fit recalculations; `v7.0.0` replaced iframe/socket preview frames with direct React frame rendering and isolated server socket handlers; `lyricdisplay-ndi` `v1.1.0` split NDI capture into one Electron render-worker process per output.
  - *Lyric parsing vs deterministic slides:* A full year of edge-case bug reports around bracketed translations, LRC timestamps, section headers, and line grouping culminated in `v7.0.0`'s explicit `.ldsong` file format so prepared songs render identically regardless of local parser preferences.
  - *Unnotarized builds and native modules:* Direct GitHub downloads are unsigned (`CSC_IDENTITY_AUTO_DISCOVERY=false`), requiring SmartScreen/Gatekeeper guidance, disabling macOS in-app auto-updates (`v6.7.0`), and prompting Microsoft Store distribution (`9PBRX9PT5S16`) for trusted Windows installs. Packaging scripts also gained automated Electron ABI verification for `better-sqlite3`, `@julusian/midi`, and `keytar`.
  - *Dead third-party lyric APIs:* Vagalume and Hymnary.org were removed in `v6.3.16` and ChartLyrics in `v6.7.1` after prolonged upstream downtime, leaving bundled Open Hymnal plus LRCLIB and Lyrics.ovh with circuit-breaker health scoring.
- **Ownership, licensing, and telemetry:** Owned continuously by Peter Alakembi (with David Okaliwe as co-developer). No pricing or subscription changes have occurred. A `TRADEMARK` policy was added to clarify that `GPL-3.0-or-later` does not grant rights to distribute modified forks under the LyricDisplay name/logo, and `v6.8.0` added strictly opt-in (`shareAnonymousUsageData: false` by default) launch/update version pings in packaged builds.

## Features (current version)

All features described below reflect version **7.0.3** (`2026-11-30`) and require no paid tier.

### Service planning / playlist

LyricDisplay separates song running orders (**Setlists**, `.ldset`) from timed service rundowns (**Schedules**, `.ldsch`):

- **Setlists (`.ldset`):**
  - Managed via **Setlist Manager** (`Ctrl/Cmd + Shift + S`), quick-add (`Ctrl/Cmd + Alt + S`), and previous/next song shortcuts (`Ctrl/Cmd + Shift + Left/Right`).
  - Default capacity is **50 items**, user-configurable in **Preferences → File Handling** between **10** and **100 items** (`MIN_SETLIST_ITEMS = 10`, `MAX_SETLIST_ITEMS = 100`, performance warning at **75 items**). Maximum `.ldset` file size is **10 MB** (`2 MB` max content per item).
  - Supports drag-and-drop reordering (`@dnd-kit`), multi-file drops, and adding the same song more than once (for reprises; entries are numbered and tracked by unique item ID). Next/previous song navigation stops at the start/end of the setlist rather than wrapping, and Stage Display shows `"End of setlist"` at the end.
  - Saved `.ldset` files retain a single `.bak` backup alongside the primary file for automatic corruption recovery.
  - **Setlist Export (`v6.1.0+`):** Exports A4 PDFs (via `pdfkit`, with creation timestamp and LyricDisplay footer) or plain `.txt` documents in two modes: numbered song titles with lyric line counts, or full song lyrics with LRC timestamps stripped.
- **Service Schedules (`.ldsch`):**
  - Built in **Timer Control → Schedule** (`ScheduleCreatorWizard`) or on the public web tool at `https://lyricdisplay.app/create-schedule`.
  - UTF-8 JSON format (`format: "lyricdisplay-schedule"`, `version: 1`) holding **1–100 items**, `title` (up to 160 chars), `eventDate` (`YYYY-MM-DD`), `eventStartTime` (`HH:MM`), and `idealEndTime` (`HH:MM`).
  - Each item supports a `label` (up to 160 chars), `timed: true/false`, `durationMinutes` or `durationMs` (1 second to 24 hours), operator-only `notes` (up to 500 chars, shown on Timer Control's Next Schedule Item card and never projected), and an optional clock-anchored `plannedStartTime` (`HH:MM`) with overlap warnings.
  - Includes intelligent free-text agenda parsing (pasting a written order of service to extract durations, titles, and speakers) and a Start Reconciliation Wizard when starting a service earlier or later than `eventStartTime`.
- **Companion web planners:** `https://lyricdisplay.app/create-setlist` and `https://lyricdisplay.app/create-schedule` let worship leaders build `.ldset` and `.ldsch` files and export PDFs in any browser without installing the desktop app.

### Songs and lyrics

- **Dual authoring modes (`/new-song`):**
  - **Structured Song Editor (`.ldsong`, added `v7.0.0`):** Author songs section by section and slide by slide. `Enter` adds a line, `Shift + Enter` splits into a new slide, `Ctrl/Cmd + T` adds a translation line (`> text`), and `Ctrl/Cmd + /` marks a stage-only note (`// text`). Every line has a clickable role chip (`Lyric`, `Translation`, `Stage only`). Includes a **Play order** (`Arrangement`) builder so sections written once play multiple times, a live pixel-accurate slide preview switchable across every output and resolution with zoom, and a **Song check** panel flagging slides that overflow. `.ldsong` files render identically on every machine without heuristic splitting or grouping.
  - **Classic Text Canvas (`.txt` and `.lrc`):** Freeform text editor with line measurement overlays, Find (`Ctrl/Cmd + F`), Find & Replace (`Ctrl/Cmd + H`), coalesced Undo/Redo (`Ctrl/Cmd + Z` / `Ctrl/Cmd + Shift + Z`), line duplication (`Ctrl/Cmd + D`), section-tag insertion toolbar, LRC `[mm:ss.xx]` / `[mm:ss.xxx]` timestamp authoring, and smart **Cleanup** (`Ctrl/Cmd + Shift + C`).
- **Smart paste & text formatting:**
  - Pasting outside a line field in the Structured Editor lays raw text into sections and slides (`pasteLinesPerSlide` default `2`), automatically recognizing sequential hymnal stanza numbers (`1.`, `2)`), trailing `[Refrain]`/`[Chorus]` repeat calls, chord lines (stripped), and SongSelect/copyright credit footers (moved to metadata), with a one-click Undo banner.
  - Configurable auto-capitalization of first letters, standalone `I`, and an editable list of **16 default religious terms** (`Jesus`, `Jehovah`, `God`, `Yahweh`, `Lord`, `Christ`, `Holy Ghost`, `Holy Spirit`, `Bible`, `Amen`, `Hallelujah`, `Hosanna`, `Savior`, `Saviour`, `Redeemer`, `Messiah`), plus typographic quote/dash normalization.
- **Plain-text parser, line splitting, and grouping (for `.txt`, `.md`, `.rtf`, `.docx`):**
  - Recognizes **28 default section-tag phrases** (`Verse`, `Vamp`, `Chorus`, `Hook`, `Refrain`, `Bridge`, `Intro`, `Outro`, `Pre-Chorus`, `Post-Chorus`, `Pre-Hook`, `Post-Hook`, `Interlude`, `Break`, `Instrumental`, `Solo`, `Rap`, `Rap Verse`, `Spoken`, `Coda`, `Backing Vocals`, `Ad-Lib`, `Ad-Libs`, `Outro Chorus`, `Final Chorus`, `Ending Chorus`, `Tag`, `Ending`, customizable up to 80 chars each), with structure-tag handling modes `isolate`, `strip`, or `keep`.
  - **Reusable sections:** Writing `[Chorus]`, `[Bridge]`, `[Pre-Chorus]`, `[Tag]`, `[Hook]`, or `[Verse 1]` once and placing the bare marker later repeats its lines automatically; `[Chorus 2]` stays separate if given its own lyrics or falls back to `[Chorus]` if bare.
  - **Line splitting:** Configurable target length (`60` chars), min (`40`), max (`80`), and overflow tolerance (`15`).
  - **Grouping & translations:** Automatic short-line grouping (default max `2` lines per group, max `45` chars per line, optional cross-blank-line grouping) and automatic translation grouping for lines wrapped in `[ ]`, `( )`, `{ }`, or `< >`. Operators can manually group or ungroup lines via right-click context menu in the live lyrics list, and per-song custom groupings persist across sessions.
- **Live cueing, search, and autoplay:**
  - Virtualized lyrics list (`react-window`) with red **Live** tally when on air, outlined **Cued** state when master output is off, horizontal section-jump chips (`Shift + C/V/B/P/T/I/O/E`), in-song live search (`Ctrl/Cmd + F`), optional **Preview Lines** two-step safety mode (single-click previews, `Enter` or double-click sends live), and a bottom **Live Status Bar** showing current live text, next line, and wall clock.
  - **Autoplay (`Ctrl/Cmd + P`):** Timer-based progression (default `5 s` interval, optional loop, start-from-first, skip blank lines).
  - **Intelligent Autoplay (`Ctrl/Cmd + Shift + P`):** Drives `.lrc` timestamped songs at exact timestamps, supporting mid-song start from the selected line and live resync when clicking another line.
- **Song Credits & CCLI:**
  - Reads `# Key: value` file headers (`Title`, `Author`/`Writer`/`Artist`, `Copyright`, `Administrator`, `CCLI Song Number`, `Album`, `Year`) and LRC tags (`[ti:]`, `[ar:]`, `[au:]`, `[al:]`, `[id:]`).
  - Global **CCLI License Number** in **Preferences → General**; per-output **Song Credits** footer selectable as `Off` (default), `First line`, `Last line`, `First & last`, or `Every line`, with configurable position (`bottom-left`, `bottom-center`, `bottom-right`, `top-left`, `top-center`, `top-right`), font size (default `22 px`), colour (`#FFFFFF`), and opacity (`85%`).
- **Online Lyrics Search (`Ctrl/Cmd + Shift + O`):**
  - Searches three key-free providers concurrently with 45-second TTL caching, circuit-breaker health penalties, and artist-aware relevance scoring (`1,015` bundled known artists in `shared/data/knownArtists.json`):
    1. **Open Hymnal** (offline bundled dataset of **337** public-domain hymns with author, year, meter, topics, verses, and refrains).
    2. **LRCLIB** (`lrclib.net`, synced `.lrc` and plain lyrics).
    3. **Lyrics.ovh** (`api.lyrics.ovh`, plain lyrics by artist/title).
  - Non-timestamped results import directly as structured `.ldsong` documents; synced results load as `.lrc`.

### Chords and music

- LyricDisplay does not store, transpose, or display guitar/piano chord charts on stage or audience outputs, nor does it render musical notation/sheet music.
- When pasting chord sheets into the Song Editor (`v7.0.2+`), pure chord lines (such as `G   C/G   D7   Em`, slash chords, accidentals `♯`/`♭`, `sus`/`dim`/`maj`/`add`, bar lines, `N.C.`, and `x2` markers) are automatically detected and stripped so chords do not appear on lyric slides.
- Audio playback (`MP3`, `WAV`, `M4A`, `AAC`) is built into **Lyric Video Studio** for timeline synchronization and MP4 rendering, not in the main live setlist player.

### Bible / Scripture

- There is **no built-in Bible database or Scripture lookup module** in v7.0.3. Scripture text can only be displayed by pasting or typing verses as lyric slides/files.
- In July 2026, a community contributor submitted pull requests (#18 and #19) implementing a Scripture mode with `bible-api.com` public-domain translations; the lead developer declined to merge it on 2026-07-06 to keep the core app focused on lyrics until a modular or separate scripture workflow is designed.

### Slides and presentations (PowerPoint / PDF / Keynote)

- **PowerPoint (`.pptx`) Song Import Wizard:** Scans a selected folder of `.pptx` files, parses `ppt/slides/slideN.xml` via `JSZip`, and converts each presentation into a `.ldsong` file where each PowerPoint slide becomes one lyric slide (`Skip`, `Overwrite`, or `Rename` duplicate handling).
- LyricDisplay does **not** render native PowerPoint slide graphics/layouts, Keynote decks, or PDF slide presentations on outputs.

### Media (images, video, audio, backgrounds)

- **User Media Library:** Central modal (`UserMediaModal`) storing reusable local uploads under `<userData>/backend/uploads/user-media/` up to **1,000 files** (`MAX_USER_MEDIA_FILES = 1000`) and **200 MB per uploaded file** (`MAX_MEDIA_UPLOAD_BYTES = 200 MiB`).
- **Supported media formats:**
  - *Images:* `JPEG` (`.jpg`/`.jpeg`), `PNG`, `GIF`, `WebP`, `AVIF`.
  - *Videos:* `MP4` (`.mp4`/`.m4v`), `WebM`, `Ogg` (`.ogg`), `QuickTime` (`.mov`).
  - *Bundled worship backgrounds:* `worship-gradient.jpg`, `stained-glass.jpg`, and `hymn-texture.jpg`.
- **Fullscreen backgrounds & overlays:** Each lyric output in Fullscreen Mode can display a solid colour, linear gradient, uploaded/bundled image or looping video background, or an offline **MilkDrop/Butterchurn WebGL visualizer** (`26` curated presets across 4 categories: *Calm / Worship-Friendly*, *Moderate Motion*, *Energetic*, and *Audio-Reactive*, with single or seeded-random preset selection, `0.25–3×` sensitivity, `0–90%` dimming, and `Draft` / `Balanced` / `High` quality). Outputs also support an optional **Fullscreen Element / Image** layer (for church logos or watermarks) with configurable scale, position, X/Y padding, opacity, and blur, plus an **Always Show Background** toggle so backgrounds remain visible when lyrics are toggled off.
- **Lyric Video Studio (`/lyric-video-studio`):** Dedicated studio combining an `.lrc` file (with one-click jump to New Song Canvas to author `.lrc` tags) and an audio track (`.mp3`, `.wav`, `.m4a`, `.aac`). Features an interactive timeline, timing offset (`ms`), gap behaviour (`keep-previous-line`, `background-only`, `blank`, `show-title`) with configurable clear-after delay (default `2,500 ms`), optional opening title screen (title, subtitle, details, duration up to `30 s`), intro/outro padding, style inheritance from any lyric output or dedicated studio style, audio-reactive Butterchurn visualizer, live window/projector output (`/lyric-video-live-output`), and offline **MP4 export** via FFmpeg (`libx264` in `Balanced` CRF 20 / `Best` CRF 18 modes, or probed hardware H.264 encoders in `Faster` mode: NVIDIA `h264_nvenc`, Intel `h264_qsv`, AMD `h264_amf` on Windows, and Apple `h264_videotoolbox` on macOS; up to `250,000` frames, default `1920×1080` at `30 fps`). Users can point LyricDisplay at an installed `ffmpeg` binary, folder, or downloaded `.zip` archive.

### Live input (cameras, NDI, capture)

- None. LyricDisplay does not ingest live camera feeds, capture cards, or incoming NDI video streams; camera compositing is handled downstream in OBS Studio, vMix, Wirecast, or a hardware switcher using LyricDisplay's transparent browser or NDI outputs.

### Text styling and themes / templates

- **Fonts:** Ships with **11 bundled SIL Open Font License families** (`Bebas Neue`, `Fira Sans`, `Inter`, `Lato`, `Montserrat`, `Noto Sans`, `Open Sans`, `Poppins`, `Roboto`, `Space Grotesk`, `Work Sans`) and enumerates all OS-installed fonts on desktop via `font-list`.
- **Per-output typography & layout:** Each lyric output (`Output 1`–`Output 6`) independently configures font family, size (`Output 1` default `48 px`, `Output 2` default `72 px`), bold, italic, underline, all-caps, alignment (`left`, `center`, `right`), letter spacing (tracking), line spacing, primary text colour (`#FFFFFF`), translation line colour (`#FBBF24`) and bound/custom translation font size, text stroke/border (`0+ px` and colour), drop shadow (colour, opacity `0–10`, X/Y offset, blur), vertical lyric position (`upper`, `center`, `lower`), horizontal/vertical margins (`xMargin`, `yMargin`), and lower-third background band (solid or linear gradient with visual angle dial, opacity with decimals, vertical padding, and `adaptive`, `custom` line-count, or `locked to Max Lines` height).
- **Max Lines autosizer:** Optional per-output **Max Lines** limit (default `3`) with a **Minimum Font Size** floor (default `24 px`) that dynamically shrinks wrapping lines to fit without changing slide breaks across outputs.
- **Fullscreen overrides:** Toggling Fullscreen Mode on an output remembers and restores separate overlay vs fullscreen font sizes, colours, translation sizes/colours, margins, spacing, and Max Lines settings.
- **Templates:** Includes **14 built-in Output Templates** (*Default*, *Transparent Lower Third*, *Transparent Center Focus*, *Transparent Lyric Video Impact*, *Kinetic Lower Third*, *Kinetic LED Wall*, *Worship Lower Band*, *Livestream Subtitle Band*, *Bilingual Two-Line*, *Centered Lyric Band*, *Fullscreen Worship Gradient*, *Fullscreen Stained Glass*, *Fullscreen Blackout*, *Hymn Fullscreen Texture*, *Transparent Large Venue* — 15 entries including Default) and **6 Stage Display Templates** (*Default*, *Classic Stage*, *Minimal Focus*, *Colorful Guide*, *Large Text*, *Compact View*), plus user-saved custom templates with live hover card previews.

### Transitions and animations

- **Standard transitions (`Framer Motion`):** `None`, `Fade`, `Scale`, `Slide`, and `Blur`, with configurable duration from **100 ms to 2,000 ms** (`150 ms` default on lyric outputs, `300 ms` on Stage). Separate global/per-output transition settings control lyric line changes, master output visibility toggles, background media switches, and timer state changes.
- **Kinetic Typography (`v7.0.2+`):** Deterministic word- and grapheme-level animation engine (`shared/kineticTypography.js`, seeded via FNV-1a + Mulberry32 so projector windows, previews, NDI workers, and frame-stepped MP4 exports render identical motion):
  - **8 entry presets:** Word-unit *Cascade*, *Scatter*, *Punch*, *Drop*, *Zoom*; letter-unit *Typewriter*, *Wave*, *Converge* (selectable individually or as a non-repeating permutation pool).
  - **4 exit presets** (*fade*, *scatter*, *blur*, *sink*) and **2 hold motions** (*drift*, *float*, toggleable).
  - **3 intensity profiles:** *Subtle* (`0.45×` amplitude, `700 ms` settle), *Medium* (`1.0×`, `1,000 ms`), *Wild* (`1.6×`, `1,400 ms`).
  - **Variation & looping:** Recipe variation *Per song part* (repeats of `[Chorus]` keep the same look) or *Every line*, plus optional continuous replay looping with a `1,000–30,000 ms` hold interval (`4,000 ms` default).

### Audience output and multiple screens

- **Up to 8 distinct display feeds:** Two default lyric outputs (`output1`, `output2`), up to **4 user-added custom lyric outputs** (`output3`–`output6`), a **Stage** confidence output (`/stage`), and a dedicated **Timer** output (`/time`), plus a **Multiview Preview** grid (`/preview`) that renders all feeds simultaneously and can itself be projected to an external monitor.
- **Projection management:** **Project Output** modal (`Ctrl/Cmd + Alt + P`) assigns any feed to detected physical monitors (`displayManager.js`), persists monitor assignments, shows a green indicator while active, surfaces non-blocking 10-second toasts if a cable disconnects, and closes projected fullscreen windows on `Escape`.
- **Shared cue / independent layout model:** Every lyric output receives the same active cue at the same instant; styling, backgrounds, credits, transitions, and Max Lines auto-shrinking are independent per output, whereas slide/line grouping belongs to the song.

### Stage / confidence display

- Accessible as a projected Electron window or on any LAN browser/tablet at `http://<host>:4000/stage`.
- Displays current live lyric (`120 px` bold white default), next lyric (`72 px` grey with configurable `#FFA500` arrow), previous lyric (`28 px` dim grey), translation lines (`#FBBF24`), current and upcoming setlist song titles (`automatic` or manual mode), live countdown timer / wall clock, and scrolling custom stage messages.
- Supports `// text` stage-only cue notes (visible on Stage Display while audience outputs stay blank/unchanged), optional **Clear Empty Lyrics Screen** when no line is live, and one-click **Full Screen** overrides for Upcoming Song, Timer, or Custom Messages.

### Remote control and mobile apps

- **Browser-based Mobile & Web Controller** (no native iOS/Android App Store binary required): opened on phones, tablets, or secondary laptops on the same LAN by scanning the QR code in **Tools → Connect Mobile Controller** or visiting `http://<LAN-IP>:4000` and entering a **6-digit join code** (regenerated on every app launch).
- **Brute-force protection:** `JoinCodeGuard` locks out a client IP/device for **15 minutes** after **5 failed attempts** within a **10-minute** window.
- **Capabilities & permissions:** Mobile/web controllers receive a 24-hour signed JWT (`web` / `mobile` role) permitting live line cueing, output toggling, style adjustments, setlist reading/loading, presentation-clicker navigation, screen Wake Lock during services, and **Remote Lyric Draft submission** — lyrics typed or edited on a phone are queued for operator review in the desktop **Draft Approval Modal** before going live or saving as `.ldsong`.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)

- **Browser Sources (OBS, vMix, Wirecast):** Clean transparent HTML5 routes served by the embedded Express/Socket.IO server on port `4000` (configurable under **Preferences → Advanced → Production Server Port**): `/output1`–`/output6`, `/stage`, `/time`, and `/preview`.
- **OBS Source Creator (`Output → OBS Source Creator`):** Built-in OBS WebSocket v5 client (default `127.0.0.1:4455` or LAN IP, optional password) that inspects OBS scenes and creates or updates a locked, sized, transparent Browser Source directly inside the chosen OBS scene (`stretch`, `fit`, `fill`, `width`, or `height` bounds).
- **LyricDisplay Dock for OBS (Beta):** Headless runtime mode (`npm run electron-dev:headless` or **Switch to Dock** / `Start LyricDisplay Dock Mode.cmd`) that runs the backend and system tray without the main desktop window, paired with a compact OBS Custom Browser Dock (`obs-dock.html` / `/obs-dock`) supporting full live keyboard shortcuts, song loading/editing, setlists, and output controls inside OBS on lower-spec PCs.
- **NDI Output (via LyricDisplay NDI Companion `v1.1.0`):**
  - Downloaded on demand from **Output → NDI Preferences** (or installed from an offline `.zip` verified against published SHA-256 checksums) so users who do not need NDI avoid the ~128–144 MB companion download.
  - Runs a coordinator process over local TCP JSON-line IPC (`127.0.0.1:9137`) that supervises **one separate Electron offscreen render-worker process per enabled NDI output** (auto-restarting crashed workers up to 3 times/minute), sending video via `grandi` v2 and the **NDI SDK 6** runtime.
  - Converts Chromium's premultiplied alpha to NDI-compliant **straight-alpha BGRA**, switches frames that stay opaque for 1 second to **BGRX** to skip alpha overhead, continuously re-sends static frames so late-joining receivers get an immediate image, and reports per-output **Live**, **Degraded**, or **No Signal** status badges plus cadence telemetry. On Linux, NDI discovery requires `avahi-daemon`.
- **SDI / DeckLink:** Not supported natively.

### Timers and messages

- **Timer Control (`/timer-control`, `Ctrl/Cmd + Shift + T`) & Time Display (`/time`):**
  - Modes: **Countdown** (duration in minutes/seconds, default `5 min`) and **Count to Time** (12- or 24-hour target wall time), plus **Schedule** automation (`.ldsch`) with timed and manual items, between-item transition countdowns (default `10 s`, `"Next item starts in"`), and real-time `"on track / behind"` ideal-end tracking.
  - Configurable **Warning** (`60 s` default, `#F59E0B`) and **Critical** (`30 s` default, `#EF4444`) colour thresholds, **Overrun** count-up mode, **4 flash modes** (`off`, `critical`, `afterZero`, `always`), auto-fitting `Bebas Neue` typography, progress bar, secondary item labels, and idle/concurrent wall-clock display.
  - Authoritative server-side timer revisioning prevents stale controller overwrites and preserves running timers across backend restarts within the same app session.
- **Stage Messages:** Up to **50 saved custom messages** (`MAX_STAGE_MESSAGES = 50`), each up to **220 characters** (`MAX_STAGE_MESSAGE_LENGTH = 220`), with configurable scroll speed (`3,000 ms` default) and optional fullscreen alert mode on `/stage`.

### Integrations

- **EasyWorship Import Wizard:** Reads **EasyWorship 6 and 7** SQLite databases (`Songs.db` + `SongWords.db` via `better-sqlite3`) and **EasyWorship 2009** Paradox tables (`Songs.db` + `SongKeys.db` via `paradox-reader`), automatically searching profile subfolders (`Databases/Data`, `Default_*/Databases/Data`, `v6.1/Databases/Data`), stripping RTF control groups, preserving bracketed translation lines, and writing `.ldsong` files with title, writers, copyright, administrator, and CCLI song number.
- **MIDI Input (`Preferences → External Control`):** Powered by `@julusian/midi` with **10-second MIDI Learn** mode and customizable Note-On and Control-Change mappings. Default mappings: `C2` (`36`) prev line, `C#2` (`37`) next line, `D2` (`38`) toggle output, `D#2` (`39`) clear output, `E2` (`40`) toggle autoplay, `F2` (`41`) prev song, `F#2` (`42`) next song, `C4`–`C6` (`60`–`84`) direct selection of lines 1–25, and `CC 1` (Mod Wheel) / `CC 7` (Volume) proportional line scrolling.
- **OSC Control & Feedback (`Preferences → External Control`):** Built-in UDP OSC server (`dgram`, default listen port `8000`, feedback port `9000`, customizable prefix `/lyricdisplay`, loopback-bound by default with optional LAN toggle, IPv4 source allowlist, rate limiter, and duplicate-message window). Supports **19 input addresses** (`/line`, `/line/next`, `/line/prev`, `/section`, `/output`, `/output/1`, `/output/2`, `/output/stage`, `/autoplay`, `/autoplay/start`, `/autoplay/stop`, `/autoplay/intelligent`, `/autoplay/intelligent/start`, `/autoplay/intelligent/stop`, `/setlist/next`, `/setlist/prev`, `/setlist/load`, `/clear`, `/sync`) and **9 state-feedback addresses** (`/state/line`, `/state/output`, `/state/output/1`, `/state/output/2`, `/state/stage`, `/state/songname`, `/state/linecount`, `/state/autoplay`, `/state/autoplay/intelligent`).
- **External Schedule Links & Sources (`v7.0.3+`):** Accepts `lyricdisplay://import-schedule?data=<base64url>` protocol links (up to 24,000 chars / ~17 KB JSON) from external planning tools and polls authenticated `HTTPS` (or `http://localhost`) JSON endpoints (`Authorization: Bearer <token>`, stored in OS credential vault) every 5 minutes while Timer Control is open, prompting the operator to **Load**, **Review**, or **Not now** while keeping a currently running item intact if its `id` matches.
- **Not present:** No direct Planning Center Services API sync, no direct CCLI SongSelect OAuth/API login (only pasted SongSelect text/credit extraction and manual CCLI licence footer), no DMX/Art-Net lighting output, and no dedicated Elgato Stream Deck plugin (Stream Deck / Bitfocus Companion integrate via OSC or MIDI).

### Cloud, sync and collaboration

- **Offline-first local architecture:** All core features (projection, browser sources, `.ldsong`/`.txt`/`.lrc`/`.docx` files, Open Hymnal, setlists, schedules, Butterchurn visualizers, NDI) operate completely offline.
- **LAN multi-device collaboration:** Multiple web/mobile controllers, OBS Dock instances, and browser displays sync in real time through the local Socket.IO server, guarded by role permissions and **Live Safety Mode** (which blocks destructive remote mutations and defers app updates while live).
- **No vendor cloud:** There are no LyricDisplay user accounts or cloud-hosted song libraries. Cross-machine sync relies on portable files in `Documents/LyricDisplay/Lyrics` (compatible with standard folder backup/sync tools) and optional HTTPS schedule endpoints.

### Import/export and backup

- **Lyric file imports:** `.ldsong`, `.txt`, `.lrc`, `.md`/`.markdown`, `.rtf`, and `.docx` (via `mammoth` + custom archive bounds: default file-size limit **2 MB**, configurable **1–10 MB**, DOCX archive capped at `4,096` entries / `64 MB` uncompressed).
- **Batch library migration:** One-click `.txt` → `.ldsong` converter in **Preferences → File Handling → Indexed Lyrics Folders** (creates `.ldsong` alongside `.txt` originals while preserving custom line groupings).
- **Exports:** `.ldsong` and `.txt` song saves (plain-text export expands play-order arrangements and wraps translations in parentheses), `.ldset` setlists, A4 PDF and TXT setlist printouts, `.ldsch` timer schedules, MP4 lyric videos, JSON user-preferences export/import, and Operator Action Log exports.
- **Persistent Song Library & Factory Reset:** Automatically creates and indexes `Documents/LyricDisplay/Lyrics` on first launch so songs and imports survive reinstalls and **Preferences → Advanced → Reset LyricDisplay** (which wipes preferences, templates, indexes, caches, and logs while leaving external lyric folders untouched).

### App, settings and languages

- **File Navigator (`Ctrl/Cmd + O`):** Keyboard-first in-app browser with typo-tolerant search across filenames, paths, and `.ldsong`/`.txt`/`.lrc` lyric text, live previews, recent files (default `10`), filesystem watching, and compact save-destination picker. Bounded to **up to 10 user-indexed folders** in UI (`20` hard cap including system roots in `FILE_NAVIGATOR_LIMITS`), **25,000 files** or **512 MB** per folder, and **32 MB per root / 64 MB total** cached searchable text.
- **Production safety & diagnostics:**
  - **Live Safety Mode:** Protects active services from accidental closes, destructive remote edits, and update restarts.
  - **Production Readiness (`Tools → Production Readiness`):** Pre-service checklist auditing 10 areas (backend readiness, socket connection, loaded lyrics, setlist validity, enabled outputs, display projection, NDI companion/frame-rate health, app version, media asset reachability, and Live Safety).
  - **Operator Action Log:** Retains up to **750** live-control events (`ACTION_LOG_MAX_ENTRIES = 750`) for review/export.
  - **Connection Diagnostics & JWT rotation:** Live connected-client inspector and one-click JWT secret rotation in Advanced Preferences.
- **Audio & UI details:** Graphite production theme (`dark` default since `v7.0.0`, plus `light` and `system`), selectable audio output device for notification toast sounds (`Preferences → General → Toast Sound Output`) so alerts go to operator headphones rather than stream audio, interactive First-Run Tour, contextual 3-second tooltips, and tutorial popovers.
- **Keyboard shortcuts:** Comprehensive shortcut map across 11 contexts (`Space` or clicker `B`/`.` blank toggle, `PageUp`/`PageDown`/arrows/`Home`/`End` navigation, `1`–`6` output tabs, `0` Stage tab, `Shift + C/V/B/P/T/I/O/E` section jumps, `Ctrl/Cmd + O/N/E/F/P/I`, etc.).
- **Languages:** User interface and documentation are in **English only** (`en-US` in AppX manifest; no UI i18n locale files). Lyric rendering, search, and kinetic grapheme segmentation (`Intl.Segmenter`) support full UTF-8 Unicode text and bilingual translation lines.

### Licensing and pricing

- **Price:** Free (`$0` USD) for all features on all platforms; no Pro tier, trial, watermark, subscription, or registration.
- **Source license & trademarks:** `GPL-3.0-or-later` (`LICENSE` in root; `lyricdisplay-ndi` also `GPL-3.0-or-later`). Under `TRADEMARK`, the LyricDisplay name, logos, and icons are reserved trademarks of the project owners and may not be used to brand modified forks without written permission.
- **Donations:** Voluntary one-time or recurring (monthly/quarterly/annual) donations at `https://lyricdisplay.app/donate` via **Paystack** (processed in Nigerian Naira: presets `₦5,000`, `₦10,000`, `₦25,000`, `₦50,000`, min `₦50`; recurring tiers *Supporter* `₦5,000`, *Builder* `₦15,000`, *Patron* `₦30,000`; or displayed in USD `$5`/`$10`/`$25`/`$50`, min `$2`, converted at live exchange rates) and **GitHub Sponsors** (`github.com/sponsors/PeterAlaks`).
- **Telemetry:** Opt-in only (`shareAnonymousUsageData: false` by default, gated by `TelemetryConsentModal`, active in packaged builds only, disabled via `LYRICDISPLAY_TELEMETRY_DISABLED=1`), sending anonymous UUID, version, platform, and `launch` / `update_completed` events to `https://lyricdisplay.app/.netlify/functions/telemetry`.

## Innovative ideas

1. **Reusable sections in plain text.** Write `[Chorus]` once and put the bare marker later, and the lines repeat automatically. The parser recognises 28 section-tag phrases and has tunable line-splitting targets.
2. **Timestamp-driven autoplay.** "Intelligent Autoplay" drives `.lrc` songs at exact timestamps, starting mid-song from the selected line and resyncing live.
3. **Cued vs Live tally.** A red Live tally shows when output is on air, and an outlined Cued state shows when master output is off, as on broadcast switchers.
4. **Paste-a-service schedules.** A written order of service can be pasted and parsed into durations, titles and speakers. A Start Reconciliation Wizard handles late starts, and companion web planners create the same setlist and schedule files.
5. **Online lyrics with resilience.** It searches three key-free lyric providers at once, with caching, circuit-breaker health penalties and artist-aware scoring.
6. **Self-healing setlists.** Each saved `.ldset` keeps a `.bak` backup for corruption recovery.

## Tech stack

### Confirmed

- **Desktop runtime & process architecture (`package.json`, `docs/PROJECT_STRUCTURE.md`):**
  - **Electron `^45.1.0`** (`main.js` + modular `main/` directory) with strict `contextIsolation: true`, `nodeIntegration: false`, full operator preload (`preload.js`), and four restricted preloads (`preloads/passive.cjs`, `browser.cjs`, `loading.cjs`, `updater.cjs`). Requires **Node.js 22** for development.
  - Forks and supervises a child Node process (`server/index.js`) rather than running Express inside the renderer or main thread, isolating dev (`LyricDisplay-Dev`) and production (`LyricDisplay`) user-data and credential namespaces.
- **Frontend / UI framework (`package.json`, `src/`):**
  - **React `^19.2.7`**, **React Router DOM `^7.18.1`** (`BrowserRouter`), **Vite `^8.3.5`**, **Tailwind CSS `^4.3.2`**, **Radix UI** primitives (`checkbox`, `popover`, `progress`, `select`, `slider`, `slot`, `switch`, `tabs`) with `shadcn`-style `components.json`, `lucide-react` icons, `react-colorful` colour/gradient pickers, `DOMPurify`, and `qrcode`.
  - **State management:** **Zustand `^5.0.16`** composed from 8 slices (`src/context/LyricsStore.js`), mirrored across port changes through a native `renderer-persistent-storage` bridge.
  - **Virtualization, drag-and-drop, and animation:** `react-window ^2.5.1`, `@dnd-kit/core ^6.3.1` + `@dnd-kit/sortable ^10.0.0`, **Framer Motion `^14.7.1`**, and custom pure-JS kinetic typography (`shared/kineticTypography.js`).
- **Output & visualizer rendering:**
  - Audience (`/output1`–`6`), Stage (`/stage`), Timer (`/time`), and Multiview (`/preview`) views are React DOM/CSS surfaces (`LyricVisualFrame.jsx`, `StageOutputFrame`, `TimeOutputFrame`) served as clean HTTP routes by Express to Electron projection `BrowserWindow`s and external OBS/vMix/Wirecast Chromium browser sources.
  - **WebGL visualizers:** `butterchurn 3.0.0-beta.5` and `butterchurn-presets 3.0.0-beta.4` (MIT).
- **Video playback & lyric video export:**
  - Live video backgrounds use Chromium's native HTML5 `<video>` decoder.
  - Lyric Video Studio (`main/ipc/lyricVideoExport.js`) renders frames in a hidden transparent `BrowserWindow` (`/lyric-video-export-frame`), captures raw bitmaps (`toBitmap()`) or PNGs via `webContents.capturePage()`, and pipes them to an external **FFmpeg** process (`libx264`, `h264_nvenc`, `h264_qsv`, `h264_amf`, or `h264_videotoolbox`, `yuv420p` MP4).
- **Database, storage & file parsing (`package.json`, `main/`, `server/`):**
  - No SQLite database is used for LyricDisplay's own song library; songs are plain UTF-8 files (`.ldsong`, `.txt`, `.lrc`) on disk under `Documents/LyricDisplay/Lyrics` and watched folders, indexed in memory/JSON by `main/fileNavigator.js` and searched with `fuse.js ^7.1.0` and custom scorers.
  - **`better-sqlite3 ^13.0.3`** and **`paradox-reader ^1.3.0`** are bundled specifically for importing EasyWorship 6/7 SQLite and EasyWorship 2009 Paradox databases (`main/easyWorship.js`).
  - Document/archive/PDF libraries: `mammoth ^1.12.0` (DOCX), `jszip ^3.10.1` (PPTX/DOCX), `unzipper ^0.12.5` (hardened NDI/FFmpeg archive extraction), `pdfkit ^0.20.2` (setlist PDF export), `font-list ^2.0.1` (system fonts).
  - Local persistence: `electron-store ^12.0.0` (schema-versioned preferences, MIDI/OSC settings, recents, templates) and debounced JSON session snapshots (`server/realtime/sessionPersistence.js`).
  - Secrets: **`keytar ^7.9.0`** (OS keychain: Windows Credential Manager, macOS Keychain, Linux `libsecret`) with an automatic **AES-256-GCM** (`crypto.createCipheriv`, `0600` key file) encrypted JSON fallback (`server/security/secretManager.js`).
- **Local backend, networking & external control (`server/package.json`, `main/`):**
  - **Express `^5.2.1`**, **Socket.IO `^4.8.3`** / `socket.io-client ^4.8.3`, `cors`, `express-rate-limit ^8.5.2`, `multer ^2.5.0`, and **`jsonwebtoken ^9.0.3`** (24h client JWTs, 7d admin tokens, 180-day secret rotation policy), formally specified in `docs/openapi.yaml` and `docs/asyncapi.yaml` and enforced in CI by `scripts/validate-api-contracts.js`.
  - **MIDI & OSC:** `@julusian/midi ^3.6.1` (`main/midiController.js`) and custom UDP OSC parser/serializer over Node `dgram` (`main/oscController.js`).
  - **OBS integration:** Native browser `WebSocket` client implementing OBS WebSocket v5 (`src/integrations/obs/obsWebSocketClient.js`).
- **NDI Companion (`PeterAlaks/lyricdisplay-ndi`):**
  - Separate GPL-3.0-or-later repository (`v1.1.0`), built with **Electron `^43.3.0`**, `electron-builder ^26.15.3`, `electron-store ^11.0.2`, and **`grandi ^2.0.2`** (NDI SDK 6 bindings), using TCP JSON-line coordinator IPC (`port 9137`) and per-output `--render-worker` offscreen processes.
- **Website & web services (`lyricdisplay.app` bundle):**
  - React SPA hosted on **Netlify** with Netlify Functions (`/.netlify/functions/telemetry`, `paystack-donation`, `donation-currency`), **Supabase** (`@supabase/supabase-js`) for published testimonials/blog content, and **Paystack** checkout.
- **Packaging, CI/CD & OS requirements (`package.json`, `.github/workflows/build-release.yml`, `INSTALLATION.md`):**
  - **`electron-builder ^26.18.0`** (`appId: "com.lyricdisplay"`) and **`electron-updater ^6.8.11`** (GitHub Releases provider with blockmap verification and manual confirmation gated by Live Safety).
  - GitHub Actions runs Node.js `22` quality/contract/unit suites (`node --test`, 77 test files in `tests/`), production `npm audit`, native `keytar` source rebuilds, packaged runtime smoke tests (`scripts/verify-packaged-runtime.js`), and multi-OS builds (`windows-2022`, `macos-latest`, `ubuntu-latest`).
  - **v7.0.3 installer sizes:** Windows NSIS x64 `.exe` `141.0 MB` (plus Microsoft Store AppX config targeting Windows `10.0.17763.0`+), macOS `arm64` DMG `148.7 MB`, macOS `x64` DMG `152.6 MB` (`minimumSystemVersion: "13.0"` in `package.json`, though the older OBS Forum listing still says macOS 11+), Linux x64 `AppImage` `154.0 MB`. Recommended hardware baseline in `INSTALLATION.md`: 8 GB RAM and 1920×1080 display (minimum listed on OBS Forums: dual-core i3, 4 GB RAM, Intel HD 4000, 1280×720, 500 MB disk).

### Inferred

- **Private repository for `lyricdisplay.app`:** Neither of `PeterAlaks`'s two public GitHub repositories contains the marketing site, `/create-setlist` and `/create-schedule` web tools, Netlify Functions, or `/admin` CMS bundle seen on `lyricdisplay.app`, indicating the website is maintained in a separate private repository deployed to Netlify.
- **Nigerian base of operations:** Although neither Peter Alakembi nor David Okaliwe lists a location on GitHub or the website, Paystack settlement in Nigerian Naira (`NGN`), `Africa/Lagos` timezone currency detection on `/donate`, and Nigerian pastor/service examples in `docs/LDSCH_FORMAT.md` (`"Pst. Onoja Solomon"`, `"Celebration Service – First Service"`) strongly indicate the team is based in Nigeria.

## Sources

- https://lyricdisplay.app
- https://lyricdisplay.app/sitemap.xml
- https://lyricdisplay.app/documentation
- https://lyricdisplay.app/integration-guide
- https://lyricdisplay.app/easyworship-import
- https://lyricdisplay.app/create-setlist
- https://lyricdisplay.app/create-schedule
- https://lyricdisplay.app/donate
- https://github.com/PeterAlaks
- https://github.com/PeterAlaks/lyric-display-app
- https://github.com/PeterAlaks/lyric-display-app/releases
- https://github.com/PeterAlaks/lyric-display-app/issues
- https://github.com/PeterAlaks/lyric-display-app/issues/18
- https://github.com/PeterAlaks/lyric-display-app/issues/19
- https://github.com/PeterAlaks/lyric-display-app/blob/master/README.md
- https://github.com/PeterAlaks/lyric-display-app/blob/master/INSTALLATION.md
- https://github.com/PeterAlaks/lyric-display-app/blob/master/package.json
- https://github.com/PeterAlaks/lyric-display-app/blob/master/server/package.json
- https://github.com/PeterAlaks/lyric-display-app/blob/master/TRADEMARK
- https://github.com/PeterAlaks/lyric-display-app/blob/master/THIRD_PARTY_NOTICES.md
- https://github.com/PeterAlaks/lyric-display-app/blob/master/.github/FUNDING.yml
- https://github.com/PeterAlaks/lyric-display-app/blob/master/.github/workflows/build-release.yml
- https://github.com/PeterAlaks/lyric-display-app/blob/master/docs/PROJECT_STRUCTURE.md
- https://github.com/PeterAlaks/lyric-display-app/blob/master/docs/LDSONG_FORMAT.md
- https://github.com/PeterAlaks/lyric-display-app/blob/master/docs/LDSCH_FORMAT.md
- https://github.com/PeterAlaks/lyric-display-app/blob/master/docs/RELEASE_RECOVERY.md
- https://github.com/PeterAlaks/lyric-display-app/blob/master/docs/crossplatformbuilds.md
- https://github.com/PeterAlaks/lyric-display-app/blob/master/docs/openapi.yaml
- https://github.com/PeterAlaks/lyric-display-app/blob/master/docs/asyncapi.yaml
- https://github.com/PeterAlaks/lyricdisplay-ndi
- https://github.com/PeterAlaks/lyricdisplay-ndi/releases
- https://github.com/PeterAlaks/lyricdisplay-ndi/blob/master/README.md
- https://github.com/PeterAlaks/lyricdisplay-ndi/blob/master/package.json
- https://apps.microsoft.com/detail/9PBRX9PT5S16
- https://obsproject.com/forum/resources/lyricdisplay-professional-lyrics-presentation-for-live-production.2239/
- https://obsproject.com/forum/resources/lyricdisplay-professional-lyrics-presentation-for-live-production.2239/history
- https://obsproject.com/forum/resources/lyricdisplay-professional-lyrics-presentation-for-live-production.2239/reviews
- https://obsproject.com/forum/threads/lyricdisplay-professional-lyrics-overlay-for-production-streaming-software.191349/
