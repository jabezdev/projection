# Crater Bible Project

Crater (full name "Crater Bible Project", also written "Crater") is free, open-source worship and scripture projection software for churches, made by Eyetu Kingsley, a solo software developer in Lagos, Nigeria, who publishes under the GitHub organisation `vygr-labs` (the data folder and crash-report paths say "Voyager Labs") and the account `CodeKing12`. It shows Bible verses, song lyrics, pictures, videos, PDFs and sermon slides on a projector, TV, stage monitor or NDI stream. It is licensed GPL-3.0-or-later (with an extra attribution term, "Crater, created by Eyetu Kingsley"), has no price, no account and no trial, and runs on Windows 10/11 (64-bit), macOS 14+ and 64-bit Linux (AppImage). There are two code generations under the same name: an Electron + Astro + SolidJS app (repository `CodeKing12/crater`, GitHub org `vygr-labs`, first commit 2025-10-05, first release 2025-11-07, last release v0.5.10 on 2026-05-01) and a from-scratch Qt 6 / QML / C++ rewrite (repository `vygr-labs/crater-v2`, first commit 2026-05-10, first release v0.6.1 on 2026-08-04). The Qt rewrite is the product that the project's website, documentation and installers now describe; the Electron repository's last commit is 2026-10-25 and its documentation site was rewritten for the Qt app on 2026-09-21. The current version is **0.8.0, published 2026-11-21**; its last commit is 2026-11-22. Researched on 2026-12-03 from both GitHub repositories (full clones, 399 commits in `crater-v2` and 188 in `crater`, release notes, pull-request descriptions, source tree and docs), the official site getcrater.org (home, features, download, practice pages) and the documentation site's source files. Note: the starting brief listed the Electron + NDI stack; the repositories show that stack was replaced by Qt from v0.6.1 onward, so this file covers both and treats Qt as current.

## Development history

Dates are GitHub release `published_at` (UTC) and git commit dates. The project has no formal changelog file; release notes are short, and from v0.6.1 on they are auto-generated lists of pull-request titles.

### Electron generation (repository `crater`)

| When | Version | What landed |
|---|---|---|
| 2025-10-05 | (initial commits) | Repository created from an Astro template; Astro + SolidJS + Electron app, Panda CSS, Ark UI, a Chakra-style theme. |
| 2025-10-21 to 11-06 | (unreleased) | Debug settings and build fixes; default databases made distributable (10-22); image and video display with "reduced/no stuttering" playback (10-22/23); theme editor with resizable elements, system font list, text auto-fit, Video.js UI (10-24/25); scripture filter with arrow-key navigation (10-27); song import moved to a `worker_thread` (10-28); isolated render contexts, themes rendered live instead of screenshots (10-29); max font size and video/image backgrounds in themes (11-02); schedule saving and loading (11-06). |
| 2025-11-07 | 0.0.1 (titled "0.1.0") | First public build ("a working build of the application, but it still needs some updates"). Windows NSIS installer (about 129 MB), macOS arm64 DMG, Linux AppImage. |
| 2025-11-10 | 0.2.0 | Performance work and fixes, "ready for user feedback and testing". Fuzzy-search libraries added; a licence file (GPL-3.0 text) committed the same day. |
| 2025-11-11 | (commit) | Scripture searching; video audio muted by default. |
| 2025-11-15 | 0.2.2 | After "our first test user": bootstrap, automatic screen selection, schedule/preview/live auto-scroll fixes, video sync. |
| 2025-11-28 | 0.2.5 | Project branding; MkDocs documentation site with auto-deploy workflow; artefact names without version tag. |
| 2025-11-29 | 0.3.2, 0.3.5 | "Revamped UI & UX", upgraded theme editor, default themes, Windows icon fix (0.3.2). Strong's tab and database, app logger, error dialog from the main process, Linux build config (0.3.5). |
| 2025-11-30 to 12-01 | (commits) | SQLite FTS5 trigram search for songs and scriptures, fuzzy song search, global colour palette and brand tokens, panel resizing, 14 bundled translations, a placeholder NDI module (12-01), video syncing. |
| 2025-12-02 | 0.4.2 | Strong's controls toggle, resizable panels, proper scripture and song search, default-theme fix on first install. |
| 2025-12-03 | 0.4.3 | Build workflow fix for corrupted databases being copied into the package. |
| 2025-12-07 to 12-13 | (commits) | Fixes "discovered during the live demo on the first Sunday of December 2025"; schedule drag ordering, mini-displays in Preview/Live, per-item and per-song theme editing, a remote-control UI integrated into the app (12-13). |
| 2025-12-14 | 0.4.6 | "Did a lot" (release note). Assets: Windows .exe, macOS arm64 .dmg, Linux AppImage and .deb. |
| 2025-12-22 to 12-23 | 0.4.7 | Remote-control web UI migrated to SolidJS and shipped (WebSocket server in a child process, Vite-built web app). |
| 2025-12-28 to 12-31 | 0.5.0 to 0.5.2 | New special-scripture search UX, Ctrl+Tab tab switching, builds for more Linux distributions, song-editor rework with spatial navigation, progress tracking for song imports and FTS5 rebuild, custom window placement (12-31). Releases carry no notes. |
| 2026-01-11 | 0.5.4 | "UX Improvements": search-input focus and scripture filter fixes. |
| 2026-01-22 to 01-30 | 0.5.9 | Schedule scroll jank and translation-change scroll fixes; green colouring removed. |
| 2026-03-17 | (commit) | "Updated licensing": GPL-3.0-or-later declared, `CONTRIBUTING.md` and `CLA.md` added. |
| 2026-05-01 | 0.5.10 | "NDI properly implemented": NDI output for OBS/Streamlabs/vMix decoupled from Live state (spawns a hidden projection window), NDI trademark attribution, release workflow changed to a manual workflow that auto-increments versions. Last Electron release. |
| 2026-05-10 | (commit) | "Video flow audit" document; the Qt port begins the same day in the new repository. |
| 2026-09-21 to 10-25 | (docs only) | Documentation site rewritten for the Qt app (0.7.2 downloads, EasyWorship media import guide, Linux AppImage steps); on 2026-10-25 the last Electron-repo commit changed the bundled Bible database to public-domain only with KJV as default. |

### Qt generation (repository `crater-v2`)

| When | Version | What landed |
|---|---|---|
| 2026-05-10 to 05-11 | (unreleased) | "Scaffold QT6/QML port"; UI shell, core logic, theme editor and scripture tab in two days. |
| 2026-05-18 to 05-23 | (unreleased) | Rich-text song editing, NDI sender, decoupled projection and NDI render pipeline, PDF preview, EasyWorship import (05-20), release workflow, transitions, Ninja Multi-Config plus sccache builds, one-shot Qt 6.8.2 source build for private headers (05-23). `data-v1` release (Strong's databases) published 2026-05-23. |
| 2026-05-26 to 06-06 | (unreleased) | Fuzzy scripture search, font import, self-contained `.craterheme` bundles, gradients in the theme editor, theme JSON import and AI-design docs, draft-release CI. |
| 2026-07-22 to 07-24 | (unreleased) | Strong's dictionary and interlinear reader, song collections, fourteen console colour themes, wired settings (song default theme, auto-advance, scripture footer, NDI pixel format/resolution, highlight current verse), per-item media fit/crop/loop/mute, search rework, 20 translated UI catalogs with live language switching, Ctrl+K global search. A ProPresenter-parity roadmap was added to `docs/TODO.md` on 07-23. |
| 2026-08-04 | 0.6.1 | First tagged Qt release: wired the "Soon" settings, per-item image/video options, FTS search quality (sanitised queries, ranking, highlighting, lyric snippets), 20 UI translations, global search palette. |
| 2026-08-20 | 0.6.2 | In-app updates (verified download and install); audience window demotes to a preview when its display is lost; Go Live split button with output picker; single-display mode with full-size output behind the console; seven issues reported by a tester ("Timi") fixed. |
| 2026-08-23 | 0.7.0 | Multi-display outputs, stage monitor, sermon-notes presentations with presentation themes; Ctrl+Arrow slide line-up; edit song/scripture rows without touching the library; stream lower-third themes. |
| 2026-08-27 | 0.7.1, 0.7.2 | Schedule-editing and presentation fixes (0.7.1). Named layouts ("designs") per presentation slide, theme-editor design authoring, "Design with AI" prompt/reply workflow (0.7.2). |
| 2026-10-03 | 0.7.3 | Linux AppImage (first Linux Qt build), Bible translation cache, Plum & Rose scripture default theme, "October batch": compact UI density, data profiles, live controls dock, full video transport, multi-select with bulk actions, drag-in to schedule, WMV import, import skip reports. |
| 2026-10-04 | 0.7.4 | Startup loader on first launch, shared Bible library with per-profile translation lists, theme and canvas fixes. |
| 2026-10-08 | 0.7.5 | Fixes from a tutorial-video recording pass (issues #38 to #69), first-run Bible index fix, tutorial/doc links inside the app. |
| 2026-10-09 | 0.7.6 | Slide-jump keys, direct wheel scrolling, auto-scroll settings, two new song themes, logo placeholder mark. `data-v2` release holds the bundled Bible database (ten public-domain English translations). |
| 2026-10-12 | 0.7.7 | Public-domain Bibles only (others added on upgrade only if missing), getcrater.org links, per-content-type transitions, **licence changed to GPL-3.0-or-later**, resizable console panels, NDI start setting, fixes from "Sunday's service", detection of launches that die before the console appears with fallback to simpler graphics. |
| 2026-10-15 | 0.7.8, 0.7.9 | VC++ runtime shipped beside `crater.exe`, update check on every launch, one instance per user (0.7.8). Direct import of songs from EasyWorship 2009 databases, profile reset (0.7.9). |
| 2026-10-17 | 0.7.10, 0.7.11 | File pickers above the console, text-box context menu (0.7.10). UI polish, background theme export with progress (0.7.11). |
| 2026-10-18 | 0.7.12 | Stage monitor fitting and settings with a stage timer, branded installer, drag from library to schedule, search-hit chapter opens on Live, Qt file-picker fallback. |
| 2026-10-25 | 0.7.13 | Bible import from Zefania, OpenSong, OSIS, USFM and USX (also zipped), copy scripture in YouVersion style, Ctrl+C copies a whole song, transparent WebM playback. |
| 2026-10-30 | 0.7.14 | NDI: transparent headless frame sent as straight alpha, 60 fps, conversion and send moved off the GUI thread; replacing a Bible on import keeps the old copy. |
| 2026-11-08 | 0.7.15 | Song-list stability, ad-hoc signing of the Mac bundle (to stop "damaged" warnings), Mac CI moved to macos-15. |
| 2026-11-21 | 0.8.0 | Live timers, clock and messages over the audience output; opt-in anonymous usage numbers; graphics-crash trail with automatic OpenGL fallback; per-node motion in themes and a "Slate" lower third; schedule save/open as `.craterschedule` files; a Strong's theme kind with the "Lexicon" theme; split-screen scripture (two translations or two passages); per-profile translation order. |
| 2026-11-22 | (commit) | Author-attribution notice added to every version of the licence notice (`NOTICE`, issue #177). |

### Patterns

- **Cadence.** Electron: 14 GitHub releases in 6 months (Nov 2025 to May 2026), then silence. Qt: 19 releases between 2026-08-04 and 2026-11-21 (about one every six days, twelve of them in October). Releases are cut by a manual GitHub Actions workflow that bumps patch/minor/major, builds Windows, macOS and Linux, and creates a draft release only if every build passes.
- **Rewrite.** The Electron app was reimplemented, not ported, in Qt 6 / QML. The stated reason is hardware: the target machine is an Intel HD 4000-class laptop with 4 GB RAM, and the architecture document says "No web view embedded for any UI. Defeats the entire reason we left Electron."
- **Feedback-driven.** Release notes and commits repeatedly cite real use: a "first test user" (Nov 2025), a live demo on the first Sunday of December 2025, "Timi's" seven issues (Aug 2026), "tutorial-recording issues" (Oct 2026), "the issues from Sunday's service" (Oct 2026), and a Boot Camp MacBook with repeated Intel graphics-driver crashes (issue #155, fixed in 0.8.0).
- **Recurring fix themes.** Scripture selection/scroll position when switching translation; song search focus and ranking; theme-editor layout (cards, auto-layout, undo); schedule drag/scroll; projection window placement and multi-display handling; NDI frame format and threading; Windows file pickers; macOS Gatekeeper/"damaged" warnings (issue #159 still open); graphics-driver crashes.
- **Direction.** The Qt `docs/TODO.md` and the 07-23 commit frame the roadmap as parity with a major commercial presenter (stage display, timers, messages, lower thirds, motion themes, remote control). Remaining items listed there: phone remote control (WebSocket server planned, UI "ships in v1.1"), NDI audio, RTL layout mirroring, PowerPoint/Google Slides import, more import sources.
- **Licensing.** The Electron repo carried a GPL-3.0 text from 2025-11-10 while its README described the licence as "very lenient"; GitHub reports it as "Other". `CLA.md` and `CONTRIBUTING.md` (contributors must sign a CLA; no direct pushes) arrived 2026-03-17. The Qt repo is GPL-3.0 with a section 7(b) attribution term. The software has never been paid or subscription-based; no pricing change has occurred.
- **Distribution.** Unsigned on Windows and macOS (no Authenticode certificate, no Apple Developer ID); the installer and the macOS bundle are ad-hoc signed only. This is stated on the website and is a recurring user-facing step ("Run anyway", "Open Anyway").
- **Ownership.** Solo developer. GitHub shows one contributor (`CodeKing12`, 399 of 399 commits in `crater-v2`; 187 of 188 in `crater`, the other being a bot); 0 to 1 stars, 0 forks. The old repository's `package.json` is at 0.5.9 and tags run to v0.5.10.
- **Electron-era releases without assets.** The API lists no downloadable files on releases 0.5.2, 0.5.4, 0.5.9 and 0.5.10, and none on the Qt releases 0.6.1 to 0.7.6 (the first with files is 0.7.7 per the API listing; the website downloads page links 0.7.x installers, so earlier assets were likely removed or hosted elsewhere; not verified).

## Features (current version)

Taken from v0.8.0 source, pull-request descriptions and the documentation site (whose text was last updated on 2026-10-25 and so lags 0.8.0 in a few places; where a 0.8.0 feature is not yet in the docs, it is marked "0.8.0"). Everything is free; there are no Pro tiers.

### Console layout and workflow
- One console window with a top bar, three panels (Schedule on the left, Preview in the middle, Live on the right) and a library of six tabs underneath: Songs, Scripture, Strong's, Media, Presentations, Themes. Custom title bar (controls on the right on Windows, left on macOS; Win+arrow snapping works).
- Preview → Live model: clicking an item stages it in Preview; double-click or Enter sends it Live. Preview is invisible to the room.
- Colour coding: gold = lined up, red = on screen, cyan = selected/enabled.
- Go Live opens the projection window; End Live closes it. A split button picks the target display and Fullscreen vs Windowed.
- Clear (hides text, keeps background; Ctrl+C or Ctrl+.) and Logo (Ctrl+L) buttons. The logo can be a picture or video set from Media; without one Crater shows a Crater mark/the word CRATER. "Clear" can be set per output to hide "Text only" or "Everything" (0.8.0).
- Arrow keys, Home/End, PgUp/PgDn (previous/next chorus or tag) and Enter act on whichever area (library, Preview, Live) was clicked last. Ctrl+Up/Down lines up a slide in Live without showing it until Ctrl is released; Ctrl+PgUp/PgDn steps Live even with a dialog open.
- Live controls dock that stays beside open dialogs.
- Compact UI density; resizable console panels; the layout is remembered; single-instance (a second launch brings the console forward).
- Right-click menus on all items; multi-select with Ctrl/Shift click and bulk actions in the library; drag library items into the schedule (double-click, then drag).
- F1 opens a shortcut manual; Ctrl+K opens global search; Ctrl+, opens Settings.

### Service planning / schedule
- Schedule panel: songs, scriptures, media, presentations and Strong's entries in one list. Add with right-click, Ctrl+T, or Shift+Enter from global search. Drag grip handle to reorder; Ctrl/Shift click to select several; Delete removes.
- Each row is a copy: edit a song or scripture row for one service only ("Save to Schedule", Ctrl+S) with "Reset to source"; or "Save to Library". Per-row rename, duplicate, per-row theme override, "Change passage…".
- Autosave a few seconds after each change plus on close; last 10 versions kept in a `.history` folder; by default a clean quit empties the working schedule while a crash preserves it.
- Named saved schedules (Save, Save as new, open, rename, delete); an unsaved-changes dot; Ctrl+S / Ctrl+Shift+S.
- 0.8.0: save a schedule to a `.craterschedule` file (with the songs, themes, presentations, pictures and fonts it uses; videos/pictures optional) and open it on another computer; opening merges into the current profile and reuses matching items.
- Auto-advance slides (5, 10, 15, 20, 30, 45 or 60 s; loop at end) for any multi-slide live item; pauses while Clear is on.

### Songs and lyrics
- Songs library with collections (many-to-many), favourites, sort by name, most recent, newest, oldest, and "All Songs / My Favorites / My Collections" sidebar.
- Search modes: All (titles, authors, lyrics, title ranked first), Title, Lyrics, Author. FTS5 with trigram tokenizer; quoted phrases, `-word` exclusion, `OR`; apostrophe-tolerant; typo-tolerant fallback ("songs similar to…"); matched-lyric snippet and highlighting; recent-searches list. Words under three letters are skipped except in short-only searches.
- Song editor: Structured (cards with free-text labels) and Raw text (`[Verse 1]` labels) views, switch with Ctrl+M; bold, italic, underline and seven text colours; paste keeping bold/italic/underline (Ctrl+V) or plain (Ctrl+Shift+V); undo/redo; live preview of the selected section in the song's theme; per-song theme; fields for author, copyright and CCLI number.
- Each section is one slide, labelled; long sections auto-shrink in the theme text box. Song "credits" (author, CCLI) can show on the slide via theme linkage (default off).
- Duplicate, delete, copy a whole song (Ctrl+A twice, then Ctrl+C).
- CCLI numbers are stored and displayed (badges in the list, credit line on slides); no CCLI SongSelect integration or reporting was found.
- Import: EasyWorship 6 and 7 (`Songs.db` + `SongWords.db`, titles, authors, copyright, CCLI, lyrics split at blank lines and recognised labels; duplicate skipping; all-or-nothing) and EasyWorship 2009 (0.7.9). No ProPresenter, OpenLP, OpenLyrics or CCLI file import; other songs are pasted via Raw text view.

### Bible / scripture
- Bundled: ten public-domain English translations (ASV, BBE, BSB, Darby, Douay-Rheims 1899, Geneva 1599, KJV, Webster's, WEB, YLT) in a 57 MB `bibles.sqlite` (release `data-v2`); the docs state the library adds about 300 MB after first launch (index build). Older Electron builds shipped up to 14 translations; the website hero still says "14 Bible translations included" while the features page and docs say ten.
- Import more translations from file (0.7.13): Zefania XML, OpenSong, OSIS, USFM and USX, including zipped files; importing a Bible that already exists replaces it but keeps the old copy (0.7.14). The FAQ page (written earlier) says adding translations is unsupported; the 0.7.13 release and website features page supersede it.
- Per-profile translation list, drag/right-click reordering, hidden translations.
- Reference mode: flexible abbreviations ("jn 3 16", "1cor 13:4", "first corinthians 13:4"), misspelling tolerance, Space completes a short book name, an "Interpreted:" line shows how the typing was read, range "John 3:16-18" (one chapter), typing a translation code ("jn 3:16 web") switches translation; optional "controlled" book/chapter/verse boxes.
- Search mode: full-text over the current translation (best 100 results, quotes, `-`, `OR`), or across all translations with a library-icon toggle. Ctrl+F toggles modes.
- Verse selection with Shift/Ctrl click and Shift+Up/Down; multi-verse passages are one slide with verse numbers and "Reference (VERSION)" title. Switching translation keeps the verse; double-click a translation code to send it live.
- Options: highlight current verse (steps through a passage with the others dimmed), reference footer ("Book Chapter:Verse"), verse numbers on/off.
- 0.8.0 split-screen scripture: two translations or two passages side by side; any scripture theme gets an automatic split layout; verses over about 180 characters break into parts with ellipses; swap sides; stepping moves both sides.
- Copy scripture in YouVersion style (0.7.13).
- Strong's: 14,700 entries (8,857 Hebrew, 5,843 Greek); Dictionary view (search by number such as H430 or G26, or by word) and a KJV Reader with Strong's-tagged words; project a definition (long entries split into slides, "H430 · 1/3"); the Strong's tab can be hidden. 0.8.0 gives Strong's its own theme kind with a built-in "Lexicon" theme (Strong's word, part of speech, page text, page counter).

### Slides and presentations
- Presentations tab: sermon decks written inside Crater. Each slide has title, subtitle, picture (from Media), body, left/right column text and speaker notes. Slide designs from the deck's theme: Title slide, Section divider, Title + content (default), Two columns, Quote, Picture, Blank. Slide reorder by buttons; live slide preview in the editor.
- Speaker notes appear only on an output in Stage mode.
- Three built-in presentation themes: Stage Bold, Clean Light, Midnight Focus.
- No PowerPoint or Keynote import; PDFs are supported as media (below). Presentations are not searched by global search (per docs).

### Media (images, video, audio, PDF, backgrounds)
- Pictures: PNG, JPEG, GIF, BMP, WebP. Videos: MP4, MOV, M4V, WebM, MKV, AVI; WMV import added in 0.7.3 (the EasyWorship media guide still tells users to convert WMV first). PDF: each page becomes a slide; password-protected PDFs are refused; a rectangle can be dragged on a PDF page in Preview to show just that part. Files up to 4 GB; items are copied into Crater's own `media` folder; an import of more than 200 files asks for confirmation; skipped files are reported with reasons.
- Audio-only files are not supported (audio-only WMA refused).
- Per-item options: Contain / Cover / Stretch fit (global default configurable), crop (16:9 box, free shape with Shift), loop and mute for video; duplicate and rename. Drag and drop import, grid or list view, sort by name/date/type/size, filters for Images / Videos / Favorites, search by name.
- Videos start playing when live, loop by default, play sound through the computer; full transport: Ctrl+P play/pause, Ctrl+Shift+P stop and rewind, Alt+Left/Right ±10 s, Alt+Home restart, Alt+Up/Down volume, Ctrl+M mute. Preview can cue a video; the Live transport is read-only for slides it did not start.
- Transparent WebM plays with its transparency (0.7.13; a transparent copy is made).
- Video thumbnails are generated and cached on disk; media follows when the data folder moves.
- Media is used as theme backgrounds and on presentation slides.

### Live input (cameras, NDI, capture)
- No camera, capture-card or NDI-input source was found; Crater only sends NDI, it does not receive it.

### Text styling and themes/templates
- Themes tab with kinds: Song, Scripture, Presentation and (0.8.0) Strong's. Built-in themes include Classic Dark (song, scripture), Plum & Rose and Graphite & Cyan (songs and scripture, added 0.7.3/0.7.6), Stage Bold, Clean Light, Midnight Focus (presentations), a compact branded stream lower third, song and scripture "straps", Slate Lower Third and Lexicon (0.8.0).
- Visual theme editor: layers (Text and Container) on a canvas with Layers and Properties panels; drag, resize (eight handles), rotate (Shift snaps to 15°), skew; align, front/back, lock/hide, duplicate (Ctrl+D), 50-step undo/redo, zoom 10 to 400%, Alt-measure gaps; positions are percentages so themes scale to any resolution.
- Text properties: font (any installed or imported `.ttf`/`.otf`), size, weight Thin to Black, line and letter spacing, colour, drop shadow, text outline with width and softness (0.7.4), alignment, case (as typed/UPPER/lower/Title), auto-fit with a maximum size, content binding (verse text, lyric, reference/title, slide title/subtitle/body/right column, Strong's slots, split right side, custom text).
- Containers: solid fill or gradient (linear, radial, conic, mesh; 2 to 6 stops; conic and mesh can animate), corner radius, media background with opacity, Card/Group auto-layout (stack members top to bottom with padding and gaps so lower thirds grow with their text), hug/stack relations to other nodes.
- 0.8.0 per-node motion: entry, exit and (for text) verse-change phases of fade, slide, wipe or grow with distance, duration, delay and easing; Play entry / Play exit in the editor; keyed lower thirds animate in and out.
- Theme precedence: per-item theme, then the screen's default, then the content kind's default. Defaults can be set per output ("Primary HDMI", "NDI Broadcast", each extra output).
- Share a theme as one `.craterheme` file (a zip with manifest, tokens, content-addressed media and optionally fonts, and a font-licence warning dialog); v1 JSON-only files are refused; bulk export runs in the background with progress. Import theme JSON as well.
- "Design with AI": Crater builds a prompt, the user pastes it into an external AI assistant and pastes the reply back; Crater validates and loads it. Crater itself makes no calls to any AI service.
- Duplicate and save-as for themes (0.8.0).

### Transitions and animations
- Per output: Cut, Crossfade (default) or Fade through black; duration Instant, Fast (150 ms), Normal (280 ms, default), Slow (500 ms), Very slow (1 s); NDI can have its own settings when Dual output mode is on; transitions can be set per content type (0.7.7). "Reduce motion" turns every transition into a cut on all screens and freezes animated gradients.
- Slide-level motion is via the per-node theme motion above.

### Audience output and multiple screens
- Primary output on a chosen display (remembered by display name), Fullscreen or Windowed, optional taskbar/Alt-Tab entry; if the display is unplugged the output drops to a small preview and returns when the display comes back.
- Single-display mode: a small corner preview, or a full-size output behind the console.
- Multiple outputs: any number of extra outputs, each Mirror (own theme and transition) or Stage mode, own display, on/off; warnings for missing displays or shared displays; Esc in an output window turns it off. A built-in Stage Monitor output exists, switched off by default.
- The console warns in-app when an output shares its display.
- Render-resolution setting exists in code but is hidden (not functional).

### Stage / confidence display
- Stage mode output with high-contrast fixed layout: current slide words fitted to the area, speaker notes, next slide label plus first two lines (or the next schedule item), title and section name, slide counter, clock, and a tag when the audience is cleared or on the logo.
- Settings > Projection > Stage Display: show next, notes, clock, timer; text size Smaller to Largest (80 to 140%). Stage timer button: service timer (count up) or countdown of 5 to 60 minutes, pause/resume/restart, amber at the last two minutes then red "OVER +0:47".

### Timers and messages
- 0.8.0 Messages button in the top bar (Ctrl+Shift+M): countdown (length, or until a time of day), count-up with pause/reset, clock (12/24 hour, optional seconds), message (free text or six quick messages); position top/centre/bottom; background none, dim or solid; appears on the projector, every mirror output and NDI, and stays through slide changes, Clear and Logo. Not shown on the stage display, and a countdown over a full-screen video background does not reach the TV browser cast.

### Remote control and mobile apps
- "Cast to TV browser" (Settings > Remote Control): serves the live projection over HTTP on the LAN (ports tried 7373, 7374, 7375, 8099), MJPEG at about 12 fps up to 1280×720 for slides, switching to a native `<video>` with HTTP Range when the whole output is a video; view-only, no password, off at every launch. Described in the source as "temporary / self-contained / removable".
- Phone/tablet remote control is not shipped. Settings shows disabled Connection options (Enable remote control, Port, Require password). The Electron generation did ship a SolidJS remote web UI served by a WebSocket child process (v0.4.7 onward); the Qt app does not yet.
- Browser-based "Practice" simulator on getcrater.org: a mock console with a projector, timed drills, KJV/WEB and five hymns; progress stored only in the browser.
- No native mobile apps.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)
- NDI output (NDI runtime from NDI Tools required; loaded at run time, the NDI SDK is not bundled). Docs say Windows only; the code also probes `libndi.dylib` on macOS.
- Stream name "Crater Live" (resets to the default each launch); pixel format BGRA (default), BGRX or UYVY; resolution Native (1080p) or 720p; 60 fps; headless QRhi renderer (default on) that works without any projector window; on-demand rendering (up to 30 fps) for slow laptops; Dual output mode (separate themes and transition for the stream, e.g. lower thirds); "Hide pictures and video" sends blank frames when media is live; Hide NDI / Show NDI button; top-bar NDI icon shows grey, cyan (sending), gold (receiver on preview) or red (receiver on program); a reminder after five minutes of content.
- Transparent background sent as straight alpha since 0.7.14 so receivers can key.
- NDI audio is not implemented ("Include audio" is a disabled "Soon" switch). No SDI, Syphon or Spout output.
- Clear can be set to remove everything so the NDI feed goes empty (0.8.0).

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)
- None found: no Planning Center, SongSelect, MIDI, DMX or Stream Deck support. CCLI numbers are stored per song only. The only external hand-offs are NDI, the TV-browser cast, the update check and the optional log/usage reports.

### Cloud, sync and collaboration
- No cloud service, accounts or sync. Data is local. A profile or schedule can be exported and opened on another machine. The only server-side parts are a GitHub release feed for updates, an optional diagnostics upload, an opt-in usage endpoint on getcrater.org, and the website's "stay in touch" and "request a feature" forms.

### Import/export and backup
- Import: EasyWorship 6/7 and 2009 songs; Bible files (Zefania, OpenSong, OSIS, USFM, USX, zipped); `.craterheme`; theme JSON; fonts; `.craterschedule`; whole profiles. Media is imported by drag and drop; the docs give a ten-minute manual procedure for moving EasyWorship pictures and videos.
- Export: themes (single or bulk), schedules, profiles (with fonts and sizes), copy a whole song or verse to the clipboard.
- Profiles (0.7.3): separate named sets of songs, themes, media, presentations, schedules, installed Bibles and content preferences, for one church, service or operator per PC; switching restarts Crater; import/export/duplicate/reset; hardware settings (screens, outputs, NDI, UI language) stay global. A startup picker can be enabled.
- Backup: close Crater and copy the data folder; schedules also keep `.history` copies; settings are written atomically; databases take a pre-migration backup.
- Data folder: `%APPDATA%\Voyager Labs\Crater` on Windows, `~/Library/Application Support/Voyager Labs/Crater` on macOS, `~/.local/share/Voyager Labs/Crater` on Linux; files `songs.sqlite`, `app.sqlite`, `bibles.sqlite`, `media`, `fonts`, `crater.log`. Console settings are in the Windows registry under `HKEY_CURRENT_USER\Software\Voyager Labs\Crater` (an INI file for non-default profiles).

### App, settings and languages
- Settings sections: Appearance, Projection (Output, Transitions, Multiple Outputs, Stage Display, Defaults, Fonts), Scripture, Song, Search, Media, Remote Control, NDI, Profiles, Updates, Diagnostics, Help.
- Console colour themes (15 swatches including Auto): Dark (default), Light, Midnight, Auto, High Contrast, Dusk, Sepia, Nord, Solarized Dark and Light, Gruvbox, Dracula, Royal Purple, Amber, Ecclesial Blue; Font size S/M/L; Reduce motion.
- 21 interface languages switchable live without a restart (English plus 20 AI- and community-assisted catalogs: es, pt-BR, fr, de, it, nl, ru, uk, pl, ro, zh-CN, zh-TW, ko, ja, id, fil, sw, hi, vi, ar); system language is detected on first run; untranslated strings fall back to English; Arabic text is right-to-left but the layout is not mirrored. Extra languages can be dropped in as `.qm` files.
- Global search (Ctrl+K): across scripture (reference first, then text), songs, Strong's, media and themes; up to six per group; preview pane with song sections selectable by Tab; per-type default action (Stage to Preview, Reveal in tab, Go Live); Ctrl+Enter goes live, Shift+Enter adds to the schedule.
- Updater: checks GitHub on every launch (skipped if checked in the last ten minutes), shows a dot on the Settings gear, downloads only on request, verifies SHA-256 from `SHA256SUMS.txt` or the API digest, and installs on an explicit click (Windows runs the installer; macOS opens the DMG; Linux has no self-update, the AppImage must be replaced by hand).
- Diagnostics: "Send logs to developer" (explicit button; log lists file names and paths from the media library), automatic upload of the startup trace and log tail only when a launch dies before the console appears (can be switched off), a "Share anonymous usage" switch (off by default; a random install id, version, OS, CPU architecture, locale, launches per day and go-live counts by kind; the server derives a country and keeps no IP).
- Crash handling: Windows crash handler records module and offset and writes a minidump (newest five kept); a launch that dies before the first frame steps down Direct3D 11, then OpenGL/WARP, then software rendering; after a mid-service GPU-driver crash the next launch uses OpenGL and shows a notice.
- In-app tutorial videos and docs linked from Settings and the schedule empty state; YouTube channel "@craterbibleproject".

### Licensing and pricing
- Free, GPL-3.0-or-later. No subscription, trial, licence key, or per-computer limit ("Free on as many computers as you like"). Contributions require a CLA (in the Electron repo's `CONTRIBUTING.md`). Section 7(b) additional term requires keeping "Crater, created by Eyetu Kingsley" in the About block and `NOTICE`. The author asks for GitHub stars and email feedback; no donation or sponsorship page was found.
- Scripture texts and Strong's data are distributed separately from the source and keep their own terms; only public-domain Bibles ship.

## Innovative ideas

1. **Schedule rows are copies.** Editing a song or passage in the schedule changes it for this service only ("Save to Schedule"), with "Reset to source" or "Save to Library" as explicit choices.
2. **Crash-aware autosave.** The schedule autosaves a few seconds after each change, and the last 10 versions are kept in a `.history` folder. A clean quit empties the working schedule, while a crash keeps it for recovery.
3. **Portable schedule bundles.** A `.craterschedule` file (0.8.0) packs the songs, themes, presentations, pictures and fonts a service uses, so it opens complete on another computer.
4. **Forgiving scripture entry.** Reference mode accepts "jn 3 16", "first corinthians 13:4" and misspellings, and shows an "Interpreted:" line. Split-screen scripture gives any theme an automatic two-translation layout, and long verses break automatically.
5. **Stage-only speaker notes.** Sermon slides made inside Crater carry speaker notes that appear only on outputs set to Stage mode.
6. **Clear that pauses auto-advance.** Auto-advance timers pause while Clear is on, so hiding text never lets the slideshow run on unseen.

## Tech stack

### Confirmed

**Current generation (crater-v2, Qt)**
- **Language and UI:** C++20 core and app, QML front end. GitHub language statistics for `crater-v2`: QML 2.44 MB, C++ 2.04 MB, CSS 95 KB, Python 63 KB, CMake 49 KB, Shell, PowerShell, Inno Setup, GLSL, C. About 101,000 lines across 145 QML files plus C++ headers/sources (excluding vendored code).
- **Framework:** Qt 6.11 (`find_package(Qt6 6.11 …)`; CI installs 6.11.1 through `jurplel/install-qt-action` pinned to a specific aqtinstall commit): Core, Concurrent, Gui, GuiPrivate (for `rhi/qrhi.h`), Qml, Quick, QuickControls2, QuickEffects, ShaderTools, Sql, Multimedia, Pdf, WebSockets, Widgets, Network, Test. Linked dynamically under LGPL-3.0 (`THIRD_PARTY_NOTICES.md`).
- **Targets (`CMakeLists.txt`):** `crater-core`, a headless static library (databases, search, import/export, themes, schedule, profiles, update/checksum logic) with no Qt Quick dependency, and `crater`, a thin executable (QML engine, windows, NDI, updater, browser cast). Build uses CMake 3.21+, Ninja Multi-Config and sccache; macOS deployment target 13.0.
- **Rendering for output:** Qt Quick scene graph on Qt RHI, Direct3D 11 by default on Windows (OpenGL, WARP and software fallbacks via `GraphicsLadder`), other backends by `QSG_RHI_BACKEND`. A GLSL fragment shader compiled to `.qsb` draws animated gradients. The audience window, extra outputs and a headless NDI renderer all instantiate the same `ProjectionScene.qml`; the NDI path uses `QQuickRenderControl` with a `QRhiTexture` and asynchronous readback (`docs/render-pipeline-decouple.md`).
- **Video/audio:** Qt Multimedia (the third-party notices list FFmpeg inside Qt Multimedia for playback); transparent WebM handled by a small custom module (`TransparentVideo.cpp`).
- **PDF:** Qt PDF (PDFium) through a `PdfPageImageProvider`.
- **Database:** vendored SQLite 3.50.4 amalgamation (`core/src/third_party/sqlite3.c`) compiled with FTS5, a thin RAII wrapper, WAL mode, `PRAGMA user_version` migrations as `core/src/db/migrations/{app,songs,bibles}/V###__*.sql` (app database reached V015), `Qt6::Sql` deliberately not linked. Bible and Strong's data are separate SQLite files (`bibles.sqlite`, `strongs-bible.sqlite`, `strongs-dictionary.sqlite`; the Strong's pair is staged into a `legacy` folder beside the executable).
- **Zip/archives:** custom stored-only reader/writer for `.craterheme`, `.craterschedule` and profile archives; vendored `puff` (zlib 1.3.1) for inflating zipped Bibles.
- **Networking:** Qt Network for the updater and uploads; a hand-written TCP/HTTP server for the TV-browser cast (MJPEG and Range video); `Qt6::WebSockets` is linked for the planned remote.
- **NDI:** the NDI runtime library is loaded dynamically (`NdiAbi.h` declares the few needed types, so the SDK is not needed to build; on Windows it searches `Processing.NDI.Lib.x64.dll` in PATH, `NDI_RUNTIME_DIR_V4/V5/V6`, and standard install folders). Trademark attribution is shown.
- **i18n:** Qt `lupdate` catalogs (`app/i18n/crater_*.ts`/`.qm`), `TranslationService` with live `retranslate()`.
- **Fonts and icons:** Funnel Sans (interface), Lucide icons.
- **Packaging:** Windows Inno Setup installer (`packaging/crater.iss`, `Crater-Setup-<version>.exe`, per-machine, admin, x64, VC++ runtime bundled) plus a portable zip; macOS DMG and zip (built on macos-15, ad-hoc signed; one binary for Intel and Apple Silicon per the downloads page); Linux AppImage on `ubuntu-22.04` (needs glibc 2.35+, runs on X11/XWayland by default). Scripts: `scripts/release.ps1`, `release.sh`, `release-linux.sh`; five GitHub Actions workflows.
- **Update channel:** `UpdateService` reading GitHub releases from a compile-time URL, host allow-list, exact asset names, SHA-256 verification (`docs/auto-update.md`).
- **Tests:** 26 C++ test files in `core/tests` (Qt Test), covering Bible import/formats/cache, themes, profiles, schedule model, version comparison, checksums, graphics ladder and more.
- **Website:** `vygr-labs/crater-website`, Astro + TypeScript (`astro.config.mjs`, `package.json`, `pnpm-lock.yaml`); getcrater.org pages for features, download, practice, request, report and stay-in-touch, plus guide pages ("easyworship-alternative", "propresenter-alternative", "stream-church-service-ndi" and others). The usage endpoint is `getcrater.org/api/usage`.
- **OS requirements:** Windows 10/11 64-bit with Direct3D 11 (Intel HD 4000 class and newer), macOS 14 Sonoma or later per the website (the CMake deployment target is 13.0), 64-bit Linux with glibc 2.35+ (Ubuntu 22.04, Debian 12, Fedora 36); 4 GB RAM; about 1 GB free disk (about 230 MB app on Windows, 320 MB on Mac, plus about 300 MB of Bibles).
- **Stated budgets (`ARCHITECTURE.md`):** cold start under 1.5 s, under 150 MB resident for console plus projection (under 200 MB with NDI), Bible lookup under 1 ms, Bible FTS search under 50 ms.

**Previous generation (Electron, repository `crater`)**
- Electron 38, TypeScript, Astro 5 with SolidJS (`@astrojs/solid-js`, `solid-js`), Ark UI (`@ark-ui/solid`), Panda CSS, `solid-spring`, `solid-gesture`, `@tanstack/solid-virtual`, `electron-redux`, `electron-store`, `electron-updater` with GitHub publishing, `electron-builder` (NSIS, AppImage, deb, tar.gz, DMG), Video.js, `better-sqlite3` (FTS5 trigram), `fuse.js` and `fuzzysort`, `rtf-parse` and `html2canvas`, `pino`/`electron-log`, `ws` plus a Vite-built SolidJS remote web app, `font-list`, Yarn 4.10.3, and `@vygr-labs/ndi-node` (a native NDI addon whose `.node` and runtime DLL are unpacked from the asar). Installers were 125 to 190 MB. The `package.json` declares `GPL-3.0-or-later`.

### Inferred
- A custom frameless console window is implemented in QML/C++ (`WindowChrome`, `TitleBar.qml`) rather than with native widgets; Qt Widgets is linked only for native file dialogs.
- The Windows data folder "Voyager Labs" suggests that Voyager Labs (`vygr-labs`) is the author's own small organisation or brand rather than a company with staff; no company registration was found.
- Music/chord charts, key transposition, ChordPro and OpenLyrics are absent from the source tree and docs, so the product treats songs as lyric slides only.
- The Linux build is the least exercised: the project's own `docs/uncertain.md` (2026-10-18) lists that media URLs on Linux/macOS are built by string concatenation, "output behind the console" does nothing off Windows, Linux has no in-app update, and macOS "has not been run" at the time of writing; subsequent releases added a Mac ad-hoc signature and macos-15 builds but issue #159 (macOS says Crater is damaged) is still open.
- The commit history shows heavy use of AI-assisted workflows (long, structured pull-request descriptions with "Checked" sections, an "AI prompt" feature, AI-assisted translations); this is an observation about style, not a stated fact by the author.

## Sources

- https://github.com/CodeKing12/crater (redirects to https://github.com/vygr-labs/crater): README, `package.json`, `electron-builder.yml`, `license.txt`/`COPYING`, `CONTRIBUTING.md`, `CLA.md`, `TODO`, `site/docs/*` (documentation source), `.github/workflows`, full commit history and tags
- https://github.com/vygr-labs/crater/releases and API https://api.github.com/repos/vygr-labs/crater/releases
- https://api.github.com/repos/CodeKing12/crater (repository metadata)
- https://github.com/vygr-labs/crater-v2 (README, `CMakeLists.txt`, `core/`, `app/`, `docs/ARCHITECTURE.md`, `docs/TODO.md`, `docs/uncertain.md`, `docs/auto-update.md`, `docs/render-pipeline-decouple.md`, `docs/theme-schema.md`, `NOTICE`, `THIRD_PARTY_NOTICES.md`, `packaging/crater.iss`, `.github/workflows/*`, `app/qml/dialogs/ShortcutsDialog.qml`, `app/src/BrowserCastService.*`, `app/src/NdiService.cpp`, full commit history of 399 commits)
- https://github.com/vygr-labs/crater-v2/releases (v0.6.1 to v0.8.0, `data-v1`, `data-v2`) and API https://api.github.com/repos/vygr-labs/crater-v2/releases
- https://github.com/vygr-labs/crater-v2/pull/8, /165, /168, /169, /170, /171, /172, /141, /13 (pull-request descriptions)
- https://github.com/vygr-labs/crater-v2/issues (issues #155, #159, #176, #177 and others)
- https://github.com/vygr-labs/crater-website (repository listing)
- https://getcrater.org/ (home), https://getcrater.org/features, https://getcrater.org/download (showing v0.7.15 at fetch time), https://getcrater.org/easyworship-alternative, https://getcrater.org/playground
- http://crater.voyagerlabs.tech/ and https://crater.voyagerlabs.tech/ (old documentation host named in the repository; unreachable from the research machine, content taken from the `site/docs` sources in the repository instead)
- https://www.youtube.com/@craterbibleproject (linked from the website; not opened)
