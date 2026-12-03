# OpenWorship

OpenWorship, written "Open Worship app" in its own documentation and installers, is a free, open-source presentation and Bible-study application for churches that runs on Windows, macOS and Linux. It is built as an Electron desktop app and is published by the "Open Worship Foundation" (a name used in `package.json` and the Microsoft Store packaging notes; the GitHub organization `OpenWorshipApp` lists its location as the United States of America). Almost all of the work is by one GitHub user, `raksa`, who holds 2,582 of about 2,600 commits; three other contributors have 3 to 7 commits each. The app carries built-in Khmer support (a Khmer interface pack, Battambang fonts and Khmer Bible book names are the first-listed language pack), which suggests a Cambodian link, but no source states the maintainers' country, so that is not claimed. The license is GNU GPL v2.0 (`LICENSE.txt`, GitHub license tag `GPL-2.0`). It is free with no paid tier; the README says it is meant to be "free forever". The first public release is the alpha tag `v0.0.1-a` (GitHub release dated 2022-07-17; repository created 2022-01-31; the GitHub organization dates from 2018-03-18). Versions have used the date scheme `YYYY.MM.DD` since 2025; the current version is **2026.11.22**, published 2026-11-23 (commit `edecd1c`). Windows (x64 and ARM64), macOS (Apple silicon and Intel) and Linux (Ubuntu/Debian `.deb` and Fedora `.rpm`, x64 and ARM64, plus AppImage) builds are offered from the project's website, `www.openworship.app`. Researched on 2026-12-03 from the GitHub repositories `OpenWorshipApp/open-worship-app-dt` and `OpenWorshipApp/www.openworship.app` (README, `package.json`, source tree, tags, releases, the in-repo user manual under `docs/manual-sources`, privacy policy, and contributor memory notes under `.claude/memory`), the live `info.json` download manifests on openworship.app, and web searches.

Disambiguation: several unrelated projects share the name. This file covers only the OpenWorshipApp project above. Others found while researching are a 2010 Java/Qt lyrics projector on SourceForge (`open-worship`, versions 0.5 to 0.6.2, GPLv3, last release October 2010), a PHP "web-based ministry planner" on SourceForge (`openworship`, 2007, abandoned), a Python project called "OpynWorship" on SourceForge, and the "Open Worship" site by `inno8` (Electron/React/Django, MIT). They are not described further here.

## Development history

Release dates below are the dates of the commit each git tag points to (GitHub releases exist for only five of the 23 tags and mostly have one-line notes). Feature dates marked "(notes)" come from the maintainers' own working notes in `.claude/memory/*.md` in the repository, which carry "modified" timestamps; these are dates of the note, not of a public release.

| When | Version | What landed |
| --- | --- | --- |
| 2018-03-18 | (organization) | GitHub organization `OpenWorshipApp` created; the website blog field points to openworship.app. |
| 2022-01-31 | (repository) | Repository `open-worship-app-dt` ("dt" = desktop) created. |
| 2022-06 / 2022-07-17 | `v0.0.1-a` | First tagged release, described only as "Alpha test". Tag commit is a merge of PR #51 from `raksa/main` (2022-06-12); GitHub release published 2022-07-17. The 2022-era `TODO.md` lists slide editing (resize/move/rotate, fonts, backgrounds, back/front), presenting flow, settings pages, screen-size thumbnails, a lyric list, and "auto update" as open items. |
| 2022-07 to 2025-05 | (no tags) | No tagged releases are found for almost three years. The repository continued to receive commits (about 2,600 in total by late 2026). The README for this period is not preserved in the sources found. |
| 2025-06-11 | `release-2025.7.3-test` | First date-style tag (a "test" release). Merge of PR #64. |
| 2025-10-18 | `release-2025.10.16` (GitHub release) | "fix bugs, improve performance". Privacy policy effective 2025-10-17. Website repository (`www.openworship.app`) had been created 2025-06-29. |
| 2025-11-24 | `release-2025.11.22` | "improved bible, fix bugs". Merge of PR #86 from the `develop` branch. README screenshots dated 2025-11-25 and 2025-11-30 show a Presenter window and Bible Study light/dark views. |
| 2026-01-11 | `release-2026.01.11` (GitHub release 2026-01-13) | "Bugs fixed, improved some style". Release script gained a version confirmation prompt. |
| 2026-02-09 / 2026-02-10 | `release-2026.02.08`, `release-2026.02.09` | Refactor of the Microsoft Office helper code and "new slide management features" (PowerPoint/Word handling). |
| 2026-03-23 | `release-2026.03.22` | Fix: error handling when copying `deno` files during packaging. |
| 2026-05-17 | `release-2026.05.17` | Commit "updated for apple intel minimum system version" (macOS Intel build). |
| 2026-06-20 | `release-2026.06.19`, `release-2026.06.20` | Version bumps (`package.json` and lockfile). |
| 2026-07-20 | `release-2026.07.19` | "fixed versioning". Notes: codebase audit (2026-07). |
| 2026-08-14 | `release-2026.08.13` | Extra Binaries pack `0.0.2` first appears in the download manifests (2026.08.13). (notes) On 2026-08-10 yt-dlp, ffmpeg and QuickJS were removed from the installers and moved into an on-demand "Extra Binaries" download (about 36 MB saved per platform); optional password protection for exported archives (`OWAENC`) and `.owabdata.tar.gz` Bible XML archives landed the same week. |
| 2026-09-13 | `release-2026.09.12` | Extra Binaries `0.0.3`. (notes, Sept 2026) The built-in help assistant (chatbot) gained tools for putting a verse on screen by reference, foreground items (countdown, clock, marquee, quick text), writing lyrics from a web page, attachments, and a spending cap (default US$1 per rolling hour or 150 model calls); `File → Export/Import Data` (`.owadata.tar`), a portable `$DATA_DIR_PATH` alias for the data folder, Help → Keyboard Shortcuts, canvas box shadows. |
| 2026-09-30 / 2026-10-01 / 2026-10-02 | `release-2026.09.29`, `release-2026.09.30`, `release-2026.10.01` | Three tags in four days; commits "updated version" and "updated tests". |
| 2026-10-25 / 2026-10-26 | `release-2026.10.24`, `release-2026.10.25` | "added cloudflare": Extra Binaries `0.0.4` adds `cloudflared` for an internet tunnel for Screen Mirror and virtual displays. (notes, 2026-10-08 to 2026-10-20) Virtual displays (up to eight app-only monitors watched in a browser or as MP4), casting to TVs (Google Cast, DLNA, Roku), Export/Import Settings (`.owasetting.tar.gz`), custom OpenAI-compatible LLM servers (LM Studio, Ollama), Amazon Bedrock as a chatbot provider, a free key-less chatbot provider, MCP server so outside AI agents can drive the app, per-connection intercom. |
| 2026-11-03 | `release-2026.11.02` | "updated for release 2026.11.02". (notes) Language packs and the Extra Binaries pack can be passed on as files; Long Text Show (several languages side by side); open-lyric consumed from npm. |
| 2026-11-15 | `release-2026.11.15` | Extra Binaries `0.0.6` adds the app's own MCP server executable (`mcp/open-worship-app-mcp`). Many UI commits that day (confirm before leaving the Bible Reader, folder picker, animation). |
| 2026-11-23 | `2026.11.22` (GitHub release, latest) | "fixed bugs, enhanced UX/UI". Current version. The GitHub release has no body text and no attached assets; installers are served from openworship.app instead. |

### Patterns

- **Cadence.** After the 2022 alpha there is a long gap in tags, then from mid-2025 roughly monthly date-named tags, with bursts (three tags 2026-09-30 to 2026-10-02; two tags on 2026-02-08/09 and 2026-06-19/20). The repository's last push was 2026-11-23.
- **Versioning.** `YYYY.MM.DD` in `package.json` (currently `2026.11.22`); the git tag is `release-YYYY.MM.DD`, with the tag date sometimes a day earlier or later than the name. The Extra Binaries pack is versioned separately (`0.0.2` to `0.0.6`) and the language packs have their own numbers (Khmer `0.0.180`, French `0.0.161` in the repo).
- **Channels.** No beta or nightly channel is documented. One tag is suffixed `-test` (`release-2025.7.3-test`). The in-app updater is described in `RELEASE.md` as a "download-page updater" that compares against the version on the website; Microsoft Store installs are serviced by the Store.
- **Direction.** From a slide-and-Bible projector toward a larger system: Microsoft Office/PDF handling, Screen Mirror and virtual displays, TV casting, an AI help assistant with an MCP server for outside agents, and an 87-folder language-pack system. README "future features" lists dynamic lyric import, dynamic Bible import, cloud data sync, auto updates and interactive Bible games.
- **AI-assisted development.** The repository contains a `.claude/` directory with about 420 files (skills, a "robot test" checklist, and some 265 memory notes dated July to November 2026), and the user manual says its pages are generated from a QA "robot" test source. This is evidence that Claude Code is used in development; the notes quote the maintainer's requests.
- **Ownership.** No company is named; the package author is "Open Worship Foundation" with a Gmail contact address (`owf2025@gmail.com`). The README describes the project as "maintained and supported by the community".
- **Controversies.** None found. No pricing changes (the app is free). A privacy policy (effective 2025-10-17) states no analytics, no tracking, and network use only for optional Bible downloads; the later AI, tunnel and update features add outbound connections that the policy text, last updated in October 2025, does not describe.
- **Stated pain points in notes.** Linux sandboxing (`ELECTRON_DISABLE_SANDBOX`, `chrome-sandbox` fix), Fedora packaging (`libxcrypt-compat`, `rpm-build`), Windows developer mode for packaging, Apple notarization instructions for Mac users (the website includes Mac install instruction pages for Intel and ARM).

## Features (current version)

Everything below comes from the README, the in-repo manual (`docs/manual-sources`, 77 pages generated against workflows version 2026-11-22), the packaging config and the source tree. The software is free, so no feature is paid-tier only; features that need a third-party account, key or a downloaded add-on are marked.

### Service planning / playlist (Presenting Flows)
- The left column has a **Documents** list (songs, slide documents, PDFs, PowerPoint and Word files) and a **Presenting Flows** list (a "running order"). Items are dragged onto a flow's name row: backgrounds (colour, gradient, pattern, animation, image, video, camera, website), a document or a single slide, a Bible verse, a foreground preset (marquee, countdown, clock) with its text and style.
- Flows run from a preview panel. Actions on lines include clearing or showing and hiding the screen, "Next: Timeout" (wait, then move on by itself), "Next: Interval" and "Jump to" (loops that can be stopped), a per-line **Keyboard Event** key, "CC elements" (one line triggers others), **Media Control** (play the video/song inside a slide), and sending a line to one particular screen or parking it.
- A flow can be shared to another machine (W-22j) and built from an order of service by the AI assistant.
- Keyboard remotes: Space, →, ↓ and Page Down move on in the active panel; pressing the key three times within 1.5 seconds hands the keys back to the presented content (made for presenter clickers).
- **Auto-play** for any slide list: seconds per slide, Repeat All, Step, Random Up To, and Wait Until The Video Ends. The same strip runs backgrounds (Fills, Animations, Images, Videos, Webs).
- Documents can be **pinned**, listed in more than one folder ("folder sessions"), compared side by side in floating slide previews, and carry document and per-slide notes that never reach the audience screen.

### Songs and lyrics
- Songs are lyric documents stored as `.owl`. Open Lyric `.ol.md` files can be dragged in and a song can be exported to `.ol.md`. Songs are written in plain-text blocks (`ol:Verse 1`, `ol:Chorus`, …) with chords in square brackets (e.g. `[G]`) and an `ol:Config` block with a Title, **Structure** line (e.g. `V1CV2C`, `x2` repeats; codes V, C, P, B, I, O, T, L, IS) and an **Attachments** field (web links, YouTube links, local `file:///` media become extra slides after the song).
- **Stage previewer**: each song can be previewed at Stage 0 to Stage 5 and beyond ("Increment"). Stage 0 and 4 are plain lyrics; others show chords and notes; Stage 2 to 5 show the next verse, next two, or previous and next. Per-stage **Stage Style** (slide margin 0 to 99 %, a nine-position pad, background opacity, extra font size, light/dark, custom CSS, presets Full Screen, Center, Top Banner, Bottom Banner, saved presets). A song can have its own font on every stage.
- **Atom Mode**: every line becomes its own slide (e.g. `(1)-Verse 1 · 1/4`).
- **Lyric Editor** with structure and chord checking (known chord names only), live follow of edits, Ctrl+S.
- **Long Text Show**: one text, usually a song, in two or more languages side by side, scrolling, drawn in the Bible layer.
- Import: a built-in hymnal of about 36 English public-domain songs (Amazing Grace, It Is Well…) with no sign-in; **CCLI SongSelect** import through the SongSelect Partner API (needs credentials CCLI already issued; the manual says CCLI has retired new partner sign-ups; the final consent step was "source-verified but not observed"); songs made from a PowerPoint, Word, PDF or slide file by the AI assistant; AI actions to translate a song, add chords, change its key, add a part.
- Public-domain songs keep a "Hymnary.org" source slide at the end.

### Chords and music
- Chords in lyric text, shown on stages other than 0 and 4. No transposer or chord-sheet printing is documented apart from the AI assistant "change its key" action. Audio files play from an **Audios** tab in the Background panel (player per track).

### Bible / Scripture
- Offline Bible reading, search and presentation. King James Version (public domain) is included in the source tree (`kjvBibleXMLTextHelpers`, `bible-data/LICENSE.txt`); other translations are downloaded from the project's Bible server (`bibles-development.openworship.app`, "optional Bible downloads" per the privacy policy) or imported from XML (file or URL; example from the Beblia XML repository), stored in the browser database (IndexedDB database named `bible`).
- **Bible Lookup** (Ctrl+B): step-by-step picker (book grid, chapter, verse) or typing (`John 3:16`, `John 1:50-6:3`, `John 1-3`), Tab to complete, Esc to clear; Ctrl+Shift+Enter saves the passage and shows it on screen; verse ranges by Shift-click or drag; multi-chapter passages with a "…" button; **Ctrl+→ / Ctrl+←** steps the on-screen passage by as many verses as shown.
- **Parallel Bibles**: several versions side by side on the audience screen, one column each; a version name opens a list (Shift-click to add a column). Optional Line Sync.
- **Bible Reader** page: panes, "Add Extra Bible", split vertical/horizontal, history, text size, auto-scrolling passage, mark-up/highlights, **Bible Notes** (editor with floating toolbar, share page of notes to another machine), **Bible Find** whole-Bible search, **cross references** (an AI-assisted feature with OpenAI key), **Bible names and places lookup** (people, tribes, cities, maps), **Connection Graph** of people and places, location and people shown in the passage, Resources (your own files beside a verse; Markdown preview with Mermaid and a Monaco editor), translation publisher/copyright display, "Generate Slides" from a saved passage into several versions at once (font size auto or in px).
- Style of on-screen Bible text: Dark/Light, tiles Normal, Thin Outline, Outline, Heavy Outline, Soft/Deep/Hard Shadow, Lifted, Glow, Haze, Halo, Blue Edge; saved presets. Non-English Bibles read in their own language with their own book names; in-verse name underlining works in non-English Bibles.
- **Bible audio** ("Play Bible audio automatically") needs an OpenAI API key (AI Providers settings).
- Bible XML collections can be exported/imported as `.owabdata.tar.gz` (the Bible versions you downloaded are not included; only hand-added XML).

### Slides and presentations (PowerPoint / PDF / Word)
- **Slide Editor** (canvas): slide documents with text boxes, images, shapes, drag and drop, resize/move/rotate, fonts, backgrounds, box shadow and drop shadow, blend mode, back/front order, media and audio links. "Fix slide dimension" button when a document's size differs from the display. Undo/redo, cut/copy/paste, find in page.
- **PowerPoint** (`.pptx`) and **Word** (`.docx`) files in the Documents list are converted for display using bundled `pptx-to-html-conv` and `docx-to-html-conv` libraries and, per the README, **LibreOffice** for office-file conversion (the Microsoft Store notes list "LibreOffice for office-file conversion" as a dependency). The first card of a PowerPoint/PDF/Word document is deliberately blank. "Omit Background" option per PowerPoint file. **Export to PPTX** saves a slide document as a PowerPoint file.
- **PDF** is viewed and presented (`mupdf` dependency). PDF pages become slide cards.
- The AI assistant can edit `.pptx` and `.docx`: spelling, rewrites, speaker notes, add/copy/move/hide slides, fonts and colours, boxes, shapes, tables, charts, SmartArt text, slide master, theme colours/fonts, slide size, transitions and animations, and undo with one press.
- Keynote: not mentioned.

### Media (images, video, audio, backgrounds)
- **Background panel** tabs: **Fills** (colours, gradients, patterns; Customize with type, angle, size, speed and per-colour opacity 0 to 255; Save as Preset; Copy CSS), **Animations** (57 occasion categories in six groups, Sunday service, Christmas, Thanksgiving, wedding, etc.; two kinds, **CSS Animations** and **GLSL Shaders** drawn by the graphics card; Save as PNG or MP4 with chosen resolution and duration), **Images**, **Videos**, **Cameras** (connected camera devices as background), **Webs** (web pages and saved URLs), plus an **Audios** area.
- Show sessions (Fill Show, Animation Show, Image Show, Video Show, Web Show) step through lists with the auto-play strip.
- **Download From URL**: download a video (up to 1080p, H.264 MP4 where available, otherwise usually WebM) or audio (always converted to MP3) from an online link using yt-dlp and ffmpeg from the on-demand Extra Binaries pack.
- Dynamic wallpaper cycling of background images; a screen's own desktop wallpaper is shown behind the mini-screen preview (the audience screen is a transparent window).

### Live input (cameras, NDI, capture)
- A **Cameras** background tab uses attached camera devices (the macOS bundle declares a camera permission "to use as background video"). A browser's camera can be shared into a Screen Mirror host as a camera (`vd-camera:`). Screen capture of the app window (`displayMediaHelpers`) exists in the source.
- NDI, SDI, capture cards, MIDI, DMX: not found in the manual, package files or release notes.

### Text styling and themes/templates
- App theme: system, light or dark. App font choice, with language-specific fonts shipped (Google Sans, Battambang). Bible/Long Text look presets; stage style presets; foreground **Properties** with Dark/Light preset calculation (text kept at 4.5:1 contrast); Custom CSS for stages.
- Slide documents hold their own styling; no separate template gallery was found.

### Transitions and animations
- Per-screen slide transition and background transition rows (`Tr:` with SL for slide); a slide, song, background or overlay can have its own transition (W-48); moving a screen to a stage above 0 sets its slide transition to none. Animated backgrounds as above. The AI assistant can add transitions and animations to `.pptx` files.

### Audience output and multiple screens
- Multiple screens: right-click the mini-screen panel → **Add New Screen**; each card has its own display, clears, transitions and lock; content goes to selected screens, or can be dropped on one card; Select/Deselect/Solo. Show/hide a screen with **F5**.
- **Clear buttons** per screen: Clear All F6, Background F7, Slide F8, Long Text F9, Foreground F10. A **Stop rendering preview** eye for slow computers.
- Per-screen **St:** badge selects the stage look of that screen (see Stage display).
- Draw and spotlight on the app itself (Presenting Control) and a Keyboard Screencast to show keys pressed.

### Stage / confidence display
- Any screen can be set to Stage 0 to 5 (and higher): the slide with its position (`3/12`), the next slide(s) smaller, or the previous slide top left and next bottom right; the same for songs and PowerPoint/PDF/Word. A separate monitor set to Stage 2 shows singers what comes next. Documents have Stage previewers with no per-stage style.

### Remote control and mobile apps
- No phone app and no separate web remote UI for operating the Presenter were found. **Screen Mirror**: one app acts as host and another as guest on the same network or over the internet; the guest page shows what a screen shows. Hosting is off until "Let other computers connect" is turned on; the host serves HTTP and WebSocket on a free port from **39240 to 39259**, lists `address:port` values with a QR code; options include UPnP port forwarding and a built-in **Cloudflare quick tunnel** (needs the Extra Binaries pack). A guest can be linked to several hosts. Per-connection intercom (mic/speaker) and viewer camera sharing, all off by default.
- **Virtual displays**: up to eight app-only monitors (default 1920×1080, black wallpaper, custom resolutions, colour, image or video wallpaper), watched in a web browser page or as an MP4 stream in a media player, with a live viewer count; TVs can pull the stream (Google Cast over CASTV2, DLNA over UPnP AVTransport, Roku over ECP, and browser Remote Playback / AirPlay picker).
- A **Network Sharing** feature ("lwShare", package `lw-share`) shares files and chat with devices; documents, flows, Bible lists, notes and Bible XML can be sent to another machine.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)
- Virtual displays can be watched as a browser page or MP4 and so captured in a broadcast tool as a browser/media source, but no OBS integration, NDI output, alpha-key output or SDI is documented. (The audience window is described as transparent over the monitor's wallpaper.)

### Timers and messages
- **Foreground** widgets (15 components): **Marquee Top** and **Marquee Bottom** (scroll speed in %, 100 % default, top and bottom at once), **Quick Text** (Markdown; presets Bible Verse, Speaker, Song Title, Sermon Title, Event Session, Announcement; seconds on screen), **Messages** (parking, offering notices; many lines; stay until taken down; several stack), **Countdown**, **Clock**, stopwatch, Fill Show and so on. Foreground presets can be saved and dragged into flows. Slide auto-play timers as described above.

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)
- **CCLI SongSelect Partner API** (credentials: Client ID, Subscription Key, Redirect URI, optional Client Secret; sign-in window, session refresh). Public domain hymnal import. Hymnary.org used as lyric source.
- **AI**: Settings → AI Providers with a master switch. Built-in help assistant (🤖) answers from the manual and can press most controls; `/` commands (e.g. `/verse John 3:16`, `/countdown`, `/marquee`, `/lyric <address>`) run without a model; providers include OpenAI, Anthropic, Amazon Bedrock, custom OpenAI-compatible servers (LM Studio, Ollama, any URL) and a free key-less provider; a spending guard is on by default. **AI Chat** (✨) opens ChatGPT, Claude, Gemini, DeepSeek, Kimi, Grok, Mistral, Perplexity, Qwen or Copilot websites in a window, signed in with your own account. **MCP**: the Extra Binaries pack includes an MCP server executable and a picker of about 40 AI clients (Claude Code, Codex, Gemini CLI, Copilot CLI, Claude Desktop, Cursor, Windsurf, VS Code, Zed, Cline, Continue …) with the command or settings text to copy; destructive actions stay manual.
- Planning Center, MIDI, DMX, Stream Deck, ProPresenter import: not found.

### Cloud, sync and collaboration
- No cloud sync. The README lists "Cloud Data Sync" as a future feature. Machine-to-machine sharing (lwShare) and file archives replace it.

### Import / export and backup
- **File → Export Data / Import Data** bundles chosen data folders (Documents, Presenting Flows, Background Images/Videos/Audios/Webs, Foreground Images and Videos, Bible Present, Bible Reader, Bible Notes, Bibles XML, Resources) into an `.owadata.tar` with optional password protection (OWAENC container). **Export/Import Settings** writes `.owasetting.tar.gz` (credentials only into a password-protected file). Bible XML `.owabdata.tar.gz`; language and Extra Binaries packs can be shared as files. Moving the data folder off the Desktop/OneDrive is documented. Moving to the trash instead of deleting. Songs export to `.ol.md`; slide documents export to `.pptx`. Files inside the data folder store paths as `$DATA_DIR_PATH` so a stick can move between machines.

### App, settings and languages
- Settings tabs: Path Settings, General, Languages, Bible, AI Providers, Others (SongSelect, Extra Binaries). Help menu: Open Online Help, Open Chatbot, Report a Problem, Keyboard Shortcuts, Factory Reset, Check for Updates. **Stay Awake** cup: keep the computer awake until switched off or for 30 minutes, 1, 2 or 4 hours. Panels can be hidden/shown/reset from the View menu; tips of the day; every item has a `⋮` menu mirroring right-click for touch screens.
- Languages: only English is built in. Every other language is a plugin installed from Settings → Languages, published online; the source tree has 87 language folders (Khmer, French first), each with dictionary, assistant and Bible name data. Interface and assistant follow the language.
- Windows reserved names (CON, PRN, AUX, NUL, COM1…) are refused as file names.
- Portable: "no installation required, run from any folder" (zip builds), plus NSIS installer, DMG, deb, rpm, AppImage.

### Licensing and pricing
- Free, GPL v2.0, no subscription, no ads. The privacy policy states no collection of personal information, analytics, location or device information. Third-party Bible translations carry their own copyrights, displayed in the app. A Microsoft Store (`.appx`) build is prepared in `package.json` but the Store product ID and identity fields were still placeholders in the version researched.

## Tech stack

### Confirmed
- **App shell: Electron** (`electron ^45.2.3`, `electron-builder ^26.15.3` in `package.json`). `main` is `./electron-build/electron/index.js`; the `electron/` directory holds the main-process controllers (window, screen, menu, `ElectronScreenController`, virtual displays, mirror, upnp, firewall).
- **UI: React 19** (`react ^19.3.1`), TypeScript (README: "Typescript, React, Electron, Bootstrap, SASS"; `typescript` 6 and the native TypeScript 7 compiler `@typescript/native` for the Electron build), Bootstrap 5.3 with Bootstrap Icons, Sass. Built with Vite 8 (`vite ^8.3.8`, `@vitejs/plugin-react-swc`). Tests: Vitest, Testing Library and Playwright. GitHub language statistics for the desktop repo: TypeScript about 42.7 MB, JavaScript 4.7 MB, SCSS 0.45 MB, Shell, PowerShell, a little Rust (2 KB).
- **Rendering of the audience output**: HTML/CSS in Electron renderer windows. `debugging` URLs list `screen.html`, `presenter.html`, `reader.html`, `setting.html`, `lyricEditor.html`, `bibleNote.html`, `appDocumentEditor.html`, `webEditor.html`, `finder.html`, `lwShare.html`, `about.html`. Animated backgrounds are CSS animations or GLSL shaders (`glslAnimationRuntime.ts`, WebGL; a `test-glsl` repo exists). Lyric slides are rendered by the `open-lyric` npm package, not the canvas editor.
- **Documents**: `mupdf` (PDF), `pptx-to-html-conv`, `docx-to-html-conv`, `libreoffice-convert` (needs LibreOffice installed), a hand-written `src/ms-office/` layer (about 66 files) editing PPTX/DOCX XML, `dompurify`, `markdown-it`, `mermaid`, `monaco-editor`, `markdown-it-music`, `bible-note`.
- **Media**: HTML video/audio in the renderer; `yt-dlp-wrap` plus on-demand bundled `yt-dlp`, `ffmpeg` and QuickJS from the Extra Binaries pack (`extra-work/build-extra-bin.mjs`). Electron files `hlsSegmenter.ts`, `fmp4Fanout.ts` and WebCodecs MP4 support virtual-display streaming.
- **Storage**: files in a user-chosen data folder (songs `.owl`, slide documents, flows, JSON settings); the Bible text in browser IndexedDB (`src/db/databaseHelpers.ts`, database name `bible`); app settings in the Electron userData `setting.json`; secrets via `electronSecureSettingHelpers` and `appSecureStorage`.
- **Networking**: `ws` (WebSocket) and Electron HTTP servers for Screen Mirror and virtual displays; port range 39240 to 39259; `upnpHelpers.ts` (UPnP port mapping); `mirrorTls.ts`; `cloudflared` binary (Extra Binaries `0.0.4+`) for quick tunnels; `qr-image` and `jsqr` for QR codes; Google Cast (CASTV2), DLNA and Roku ECP in `castProtocol.ts`/`castTargets.ts`.
- **AI**: `openai`, `@anthropic-ai/sdk`, `chrome-devtools-mcp`, Bedrock via OpenAI-compatible route; Electron `webview` for AI Chat sites; custom MCP server under `tools/owa-devtools-mcp`.
- **Distribution**: electron-builder targets Windows `nsis` and `zip` (x64 and arm64), Linux `deb` and `AppImage` plus a Fedora `rpm` script, macOS `dmg` and `zip` (arm64 and x64), and an optional Microsoft Store `appx`. appId `app.openworship.desktop`. Website `www.openworship.app` is a Vite/React site (repo `www.openworship.app`) that serves `/download/<target>/info.json` manifests with file names and SHA-512 checksums; the release script uploads to S3 with CloudFront invalidation (`@aws-sdk/client-s3`, `client-cloudfront`). Live manifests on 2026-12-03 list `Open Worship app-2026.11.22-win-x64.exe`/`.zip`, `-win-arm64`, `-mac-arm64.dmg`, `-mac-x64.dmg`, `open-worship-app_2026.11.22_amd64.deb`, `_x86_64.rpm`, `.AppImage`.
- **OS requirements**: README: Node.js 22 or newer for building; Windows builds need developer mode and Cygwin/Git-bash for scripts; Fedora needs `libxcrypt-compat`. Mac build `minimumSystemVersion` is `10.0` in config with a later commit about the Apple Intel minimum. Runtime minimums are not stated on the pages found.
- **Language/Bible server**: `bibles-development.openworship.app` (from `src/_owa-crypto/index.ts`), plus a language catalog published online.

### Inferred
- Windows/macOS/Linux minimum versions follow Electron 45 (Chromium-based), which supports recent Windows 10/11, macOS and mainstream Linux; the exact floor is not published.
- The audience window being a transparent Electron window with its own `screen.html` renderer means output, preview and operator UI share one HTML/CSS stack, so low-spec performance relies on a "Stop rendering preview" switch and CSS-only animation options (the manual says CSS animations are light enough for any computer).
- Cloud components appear limited to the Bible/language downloads and website hosting; no account system exists, consistent with the "no data collection" policy.

## Sources
- https://github.com/OpenWorshipApp/open-worship-app-dt (repo, README, `package.json`, `RELEASE.md`, `TODO.md`, `DEBUG.md`, `PRIVACY_POLICY.md`, source tree, `docs/manual-sources/*.md`, `.claude/memory/*.md`, `extra-work/*`, `electron/*`)
- https://github.com/OpenWorshipApp/open-worship-app-dt/releases
- https://github.com/OpenWorshipApp/open-worship-app-dt/tags
- https://github.com/OpenWorshipApp (organization, repo list)
- https://github.com/OpenWorshipApp/www.openworship.app (website source, `DownloadComp.tsx`, `helpers.ts`)
- https://api.github.com/repos/OpenWorshipApp/open-worship-app-dt (and `/releases`, `/tags`, `/contributors`, `/languages`, `/git/trees/main`, `/commits`)
- https://www.openworship.app (home page)
- https://www.openworship.app/download/info.json and `/download/<target>/info.json` (win, win-arm64, mac, mac-intel, linux-ubuntu, linux-ubuntu-arm64, linux-fedora, linux-fedora-arm64)
- https://raw.githubusercontent.com/OpenWorshipApp/open-worship-app-dt/main/README.md
- https://github.com/jaycho1214/openworship (another project with the same name found in search; not covered)
- https://github.com/inno8/open-worship and https://inno8.github.io/openworship (different project, not covered)
- https://sourceforge.net/projects/open-worship/ and https://sourceforge.net/rest/p/open-worship (2010 Java project, not covered)
- https://sourceforge.net/rest/p/openworship and https://sourceforge.net/projects/openworship/ (2007 PHP project, not covered)
- https://sourceforge.net/rest/p/oworship (OpynWorship, not covered)
- https://web.archive.org/web/2011/http://www.open-worship.net/ (2010 Java project site, not covered)
- Web searches for "OpenWorship" (results from cleo876.github.io/open-worship, softpedia.com and others; none described the OpenWorshipApp project)
