# Church Presenter

Church Presenter (the repository and installers call it "ChurchPresenter") is a free, open-source worship presentation application for songs, Bible verses, slides, video, lower thirds, live captions and broadcast graphics. It is published under the GNU GPL v3 by a small team that works under the "ChurchPresenter" GitHub organisation and the "Church Presenter" name. The About page says the project "started as a tool for one congregation", has no investors and has no paid tiers. The two main committers use the GitHub handles `zitlem` (about 2,690 commits) and `grunt2001c` (about 2,195 commits). The company's name and country are not stated publicly. The App Store lists the individual Andrei Chernyshev as the seller of the iOS app. The desktop app runs on Windows 10 (1809) and 11, macOS 11 and later (Apple Silicon and Intel) and Linux. Installers are an `.msi` and a Microsoft Store package for Windows, `.dmg` files for macOS and a `.deb` for Linux. A companion app for iOS and Android controls the desktop app, or can present on its own. The product is a Kotlin / Compose Multiplatform application on the JVM. The GitHub repository was created on 2026-01-25. The oldest GitHub release still listed is v26.2.74 (2026-04-26), although mobile app 1.0.0 was released on 2026-04-08 and an earlier desktop build 26.2.52 is mentioned in the iOS release notes. The latest stable release is **v26.19.33 (2026-11-30)**. A nightly build (26.19.20) and the test build `vtest-startup-1117` (2026-12-02) are also listed as pre-releases. A test build `test-pr1118` (26.19.39, 2026-12-01) was mentioned in the release notes but was no longer in the release list when checked again on 2026-12-03. Research was done on 2026-12-03 from the GitHub repository and API, the product website churchpresenter.org (home, features, wiki, FAQ, system requirements, changelog, EULA, privacy), the Apple App Store listing, the Google Play listing, and a third-party directory profile. The SourceForge project page (`sourceforge.net/projects/church-presenter/`) could not be read because Cloudflare blocked automated access. A search-result snippet says it lists GPLv3 and Android, iPhone, Linux, Mac and Windows as platforms. The code and releases are on GitHub, not SourceForge.

## Development history

Source notes. The desktop timeline comes from the GitHub release notes, which are generated per pull request. Mobile dates come from the website changelog and the App Store version history. Versions are `YY.MINOR.PATCH`. A comment in the build file says Windows MSI limits each version segment to 0–255, so the commit count is split across minor and patch. This checks out against the repository: tag v26.19.33 has 4,897 commits in its history, which is 19×256 + 33. The minor number therefore rises roughly every 256 commits, and it does not mean a feature release.

| When | Version | What landed |
|---|---|---|
| 2026-01-12 | STT repo created | Separate Python speech-to-text server repo (`ChurchPresenter/STT`, Faster-Whisper) created first. |
| 2026-01-25 | repo created | First commit "Demo setup" on `ChurchPresenter/ChurchPresenter` (21:57 UTC). |
| 2026-01-31 | (commit) | "Added Song import UI". The history before the first public release is only visible as commits. |
| 2026-03-01 | mobile repo | `ChurchPresenter-Mobile` (Kotlin Multiplatform) created. |
| 2026-04-08 | mobile 1.0.0 | First tagged mobile release. The iOS history shows 1.0.4 on 04-10, 1.0.6 on 04-15, 1.0.8 on 04-16 (photo upload to desktop) and 1.0.9 on 04-20 (presentation control). 1.0.10 on 04-26 switched to WebSockets and needs desktop 26.2.52. |
| 2026-04-26 | v26.2.74 | Oldest listed desktop release. Expandable text editor for canvas text sources, dark-mode scrollbar fix, Bible dual-numbering cross-reference fix, tab state kept across tab switches. Installers: Windows x64 MSI, macOS arm64 and x64 DMG, Linux amd64 DEB. |
| 2026-05-03 | v26.2.102 | Audience Q&A (phone submission, admin moderation, public access via secure tunnel, key/fill output). Song selection synced with the mobile app. Statistics dialog with XLS export. New shared video pipeline that fixed squeezed aspect ratio and audio glitches. Tab visibility menu. More translations. Crash and leak fixes. Mobile 1.0.11 shipped the same day (single WebSocket, QR pairing, photo upload). |
| 2026-05-07 | v26.2.167 | Live captions tab (speech-to-text, word highlighting, translation). Q&A voting. Stacked 50/50 layout. CCLI usage report. Native Lottie lower-third generator replaces the browser one. Bible source in Canvas. Built-in format converter. |
| 2026-05-09 | blog | "Church Presenter is free and open source" announcement posted. |
| 2026-05-13 | v26.2.204 | OBS Studio WebSocket scene switching. Hidden crossword easter egg (Konami code). Right-click menus on songs and verses. Shift-drag reordering in the schedule. Picture reordering. |
| 2026-05-27 | v26.3.14 | Song favourites panel. Recents rows on the Pictures, Media and Presentations tabs. QR colour options. Media stop button. Bible split-browse mode. Per-screen output lock. Lower thirds auto-clear and GPU rendering. Settings caching. More languages. |
| 2026-06-04 | v26.3.36 | macOS startup crash fixed by pinning the render backend. Windows backend changed from Direct3D to OpenGL. Six new colour themes. Panel sizes remembered. "Specific Time" countdown. Song delete option. |
| 2026-06-07 | v26.3.57 | Strong's Dictionary tab. "Getting Started" setup wizard. Schedule undo/redo and per-item notes. Converter reads the Russian Synodal Bible. Czech, Romanian and Russian strings. |
| 2026-06-17 | v26.3.98 | Blackmagic ATEM media-pool upload and DSK control, Bitfocus Companion trigger support. Smart Bible search box. Schedule autosave and restore. Slide transition fixes. In-app update download and install. Launch at login. Native file pickers. EULA with licence acceptance. |
| 2026-06-24 | v26.3.151 | Scripture-reference detection from live captions (follow-along). Interlinear Bible view. Russian Strong's (8,674 Hebrew + 5,523 Greek entries). Per-screen language modes. Update checker offers only releases with a build for the user's OS. |
| 2026-06-28 | v26.3.161 | Detection engine persists across tabs. STT controls show only when connected. Crash-reporting user tracking enabled. |
| 2026-07-02 | v26.3.224 | Visual redesign across tabs, "Studio" theme. Configurable stage-monitor zones, stopwatch and clock modes. Analytics and crash-reporting opt-in/out. Google Analytics removed from the desktop app. Lottie lower thirds pre-rendered to in-memory frames. |
| 2026-07-04 | v26.4.13 | Presentation remote from a phone (thumbnails, go live, URL password, kiosk mode). Q&A switched from admin password to server API key. Stage-monitor "Next" preview and announcements. Visual metronome with per-song BPM. Crash reporting with a Contact Us dialog. |
| 2026-07-05 | v26.4.28 | Browser Source output for OBS and vMix. Embedded browser crash fix on some Windows installs. Estonian. |
| 2026-07-12 | v26.4.139, v26.4.142 | Instance Link (a second install follows a primary over the network). Bitfocus Companion Satellite. Stock photo and video search (Pexels, Pixabay). Animated PPTX and Keynote playback with embedded video. Default Bible. Update-check interval setting. Stable and pre-release update channels. Linux file-picker crash fix. |
| 2026-07-15 | v26.4.170 | Tag only, no release notes. |
| 2026-07-19 | v26.4.203 | Planning Center import. Memory Monitor developer tool. Redesigned dialogs. Mobile gets dictionary, announcements, web and media tabs (mobile 1.0.16, needs desktop 26.4.203 or later). |
| 2026-08-02 | v26.6.143 | Test and refactor release: roughly 100 per-pull-request bullets. Multi-translation Bible presentation. In-app Bible downloads. Schedule sidebar redesign with card zoom and drag. Song number on title slides. Settings versioning. A 75% coverage floor was turned on. The macOS x64 DMG is absent from this release's asset list. |
| 2026-08-09 | v26.8.37 | Song chord editor, transposer and stage chord charts. Multi-language song section headers. Visual-diff and screenshot tests in CI. Anonymous usage-event reporting. Release notes now have one bullet per pull request. |
| 2026-08-11 to 08-15 | v26.8.70, .74, .79 (tags), v26.8.212 | Bible download from a third source (Holy Bible XML archive), resumable downloads, cross references beside the verse list. Large files split into modules (`main.kt`, companion server). |
| 2026-08-17 | v26.9.37 | Converter fixes for Quelea imports. Statistics merged into the CCLI report. More detekt rules enabled. |
| 2026-08-22 to 08-31 | v26.10.48, .122, .172 (tags), v26.10.224 | NDI output and NDI input as a Canvas source. Renamable screens. Custom browser-source names. Per-output chord charts. Song Library Manager. VideoPsalm converter. Long Bible verses split in half. Advanced font picker. Timers in Canvas. Gradle modules extracted for settings, theme, Bible, ATEM, Planning Center, Lottie generator, converter and others. |
| 2026-09-02 to 09-14 | v26.11.23, .150 (tags), v26.11.161 | Camera backgrounds. ffmpeg bundled with the app. Per-song background opacity. Outline text. Customised displays. Media looping controls. Windows no longer forces OpenGL. Retries for macOS notarisation. |
| 2026-09-27 to 09-28 | v26.12.170 (tag), v26.12.171 | Output profiles (one named profile per output). Multi-language songs, secondary song colour. Song compare. Calendar Manager with phone enrolment and PDF export. Fit/Fill/Stretch per output. Subtitles in the Media tab. Keyboard shortcuts rebinding. Bible and song Lottie lower-third generator. 60 lower-third styles with an optional Detail line. Portrait output fixes. |
| 2026-09-29 | omt-libs-1.0.0.19 | Pre-release carrying Linux builds of the Open Media Transport libraries (libomt, libvmx). It is not an app release. |
| 2026-10-12 | v26.16.6 | Layer-model Phase 0 and 1 roadmap work (benchmark and soak tests, layer model, preview bus). Merged outputs for video walls. Songs, media, Bible, schedule, presentations and other tabs extracted into modules. MSIX packaging and Microsoft Store install handling. Live captions get RSVP, phrase chunking and bionic reading. Show-control phase 2 (messages, props, clear groups, cue actions, macros, MIDI/OSC), behind dev mode. "Wick" in-app helper (dev mode). Settings export without passwords. Dependency bumps: Kotlin 2.4, Compose 1.12, Sentry 8, Gradle 9.8. |
| 2026-10-26 | v26.17.29 | Signage tab (lobby screens that keep playing with the PC off). Second voice in songs and a per-song look. Profile sets. Output isolation phases 1–3 (release watchdog, output guard). Interface zoom with Ctrl + / Ctrl −. Linux .deb now loads on Ubuntu 22.04. Layered module architecture with a checked layer table. |
| 2026-11-02 | v26.17.137 | Choose which verses of a song are sung, per-song chorus repeat, song notes. Signage rotations, schedules, kiosk mode and machine controls. Remote drawing go-live from a phone. PPTX text outline, glow and shadow. |
| 2026-11-16 | v26.18.77 | Third voice in songs. Drag pictures and songs onto the schedule. Named Q&A sessions. Per-translation Bible book-name overrides. Tutorial videos in the Help menu. Software-rendering fallback on Windows. macOS runs on JetBrains Runtime 21. Signage SmugMug slideshows and idle screens. Android TV screens recognised. Microsoft Store submission workflow. |
| 2026-11-29 | nightly (26.19.20) | Rolling nightly pre-release, replaced every night. |
| 2026-11-30 | v26.19.33 | Latest release. Song counts. EasyWorship song section reassembly. Alias column. History-based Bible verse editor and Bible Verse Fixer. Stage monitor shows both Bible translations. Schedule thumbnails, schedule view page, captions on startup. Clear-slide-content shortcuts. Go Live on the Web tab counts Browser Source, NDI and OMT outputs. Damaged-install detection. Planning Center token fix. Out-of-memory fixes. |
| 2026-12-01 | test-pr1118 (since removed from the list) | Windows test build 26.19.39 from PR #1118: lower CPU load on OMT outputs while a verse is static, and a splash from launch to main window. Not for services. |
| 2026-12-02 | vtest-startup-1117 | Test build that writes `~/.churchpresenter/startup-report.txt` with timings of each startup step. Not for services. A pull request for advanced macros (#1116) was merged the same day. |

Mobile app timeline (iOS App Store history): 1.0.12 (05-03), 1.0.14 (05-14), 1.0.16 (07-19, adds web, dictionary, announcements, media tabs), 1.0.18 (08-02, connection reliability and dictionary filtering), 1.0.19 (09-05, **standalone mode**: the phone presents to a TV over AirPlay or Cast), 1.0.22 (09-14, tablet updates), 1.0.24 (09-28, calendar sync and standalone CCLI report), 1.0.25 (10-12, in-app Bible downloads, VPN such as Tailscale), 1.0.26 (11-02, Canvas whiteboard on iPad, song details with notes and play order), 1.0.28 (11-16, standalone mode redesign), 1.0.29 (about 2026-11-30, TV mode, video in standalone, live drawing with operator approval, calendar mode, built-in QR scanner, invite another phone).

### Patterns

- Cadence: 28 numbered stable releases from 26 April to 30 November 2026 (31 GitHub releases in total, counting the nightly, the OMT library pre-release and one test build), about one every 8 days on average, or roughly every two weeks if releases within the same few days are grouped. Gaps run from 1 day to about 3 weeks. Several tags exist without release notes (v26.4.170, v26.8.70/74/79, v26.10.48/122/172, v26.11.23/150, v26.12.170).
- Pre-release channels: a nightly pre-release rebuilt every night and throw-away test builds (`vtest-…`, `test-pr…`). The updater has a stable/pre-release opt-in (from v26.4.139) and labels its dialog with the channel.
- Direction: the first releases added Q&A, captions, Bible detection and broadcast output. From July to September it added integrations (ATEM, OBS, Companion, Planning Center, NDI, OMT, Instance Link). From August the notes are dominated by tests, modularisation, detekt rules and screenshot/visual-diff suites. October and November add output profiles, signage, a layer model and show-control work, with the unfinished parts hidden behind "dev mode".
- Quality themes in the fixes: macOS startup and focus crashes, Windows GPU backend problems (Direct3D to OpenGL in June, then "stop forcing OpenGL on Windows" in September and a software fallback in November), VLC load failures, out-of-memory problems in Lottie and slide caches, UI stalls on the event thread, and many Sentry-driven fixes.
- Ownership: the code lives under the `ChurchPresenter` GitHub organisation, created 2026-01-25. A fork named `churchstudioCP/ChurchPresenter` was created on 2026-10-08. The repository has 6 listed contributors (two account for nearly all commits, plus Dependabot, Seggan, YehorAltshuler and Copilot). About 4,940 commits exist on `main` as of 2026-12-02. The star count is small (26 stars, 17 forks and 4 open issues-plus-pull-requests as reported by the GitHub API on 2026-12-03).
- Pricing and licensing: free since the start, with no paid tier. No subscription or pricing change is recorded. A EULA was added in June 2026 (last updated June 2026). It says the GPLv3 controls if the two conflict. The EULA also names Firebase and Google Analytics among third-party services, while the release notes say desktop Google Analytics was removed in v26.3.224. This is not reconciled in the sources.
- Telemetry: crash reporting (Sentry) was enabled in June, an opt-out was added on 2026-07-02, and "anonymous usage-event reporting" was added in v26.8.37. The FAQ says the desktop app "collects no data and requires no account", while the changelog describes crash reporting and usage events with an opt-in/out setting. The two statements are not reconciled in the sources.
- Controversies: none found. Reviews are scarce. A UK directory (checked 2026-07-25) calls it "a recently published free open-source option" and cautions that supplier claims are not independent testing.

## Features (current version)

All items are free. The licence is GPLv3 and there is no Pro tier. The one third-party runtime that is not bundled is the NDI Runtime, a free separate download.

### Service planning / schedule
- Drag-and-drop schedule of songs, Bible verses, slides, pictures, media, lower thirds, announcements, websites and canvas scenes.
- Save and reopen schedules, with autosave and crash recovery. File → Export Schedule and Import Schedule move a schedule between computers and restore linked items.
- Colour-coded labels, per-item notes, quick reordering, shift-drag reorder, recents, and full undo/redo.
- Thumbnails of the first image, slide or frame, set from the schedule options menu.
- "Highlight live item" marks the live row with a red LIVE badge. A "Left off" bar appears once something else goes up. Rows that have been shown are greyed, and Reset progress clears it.
- A "Schedule view" page that others on the network can open in a browser (no controls, never served through the public tunnel).
- Calendar Manager (Help menu): planned services on a month grid, each with a run of show. It supports row timing, templates, automated runs that start and repeat, and cues that blank the outputs or go live at a time relative to the service start. A phone is paired with a QR code, and services sync end-to-end encrypted through a relay. A run of show exports as a PDF.
- Planning Center Online import: songs, media and order of service become schedule items, with songs matched to the library. Each church uses its own free PCO developer credentials (OAuth) and nothing is written back.
- Find-and-present from the keyboard, and go live from the schedule without a blank slide (v26.16.6).

### Songs and lyrics
- Library indexed from a folder, with any number of songbooks and no stated limit. Search by title or number (contains, starts-with, exact, phrase) and by category or songbook. A text search covers every language's titles and lyrics and reports where it matched. A leading-4-digit number match was added in v26.4.203, and digits-only input searches song numbers.
- Built-in editor with verse/chorus/bridge sections. Songs hold up to three or four languages (the website says four), shown side by side, stacked or in a grid. One language can have its own look, and a song can have a second and third voice (`2>` and `3>` lines).
- Choose which verses are sung, set per-song chorus repeat, and keep song notes.
- Song Library Manager: one editable grid for every song, with bulk edits and **Compare translations**.
- Display modes: one verse or one line at a time, optional title slides (animated Lottie title slides possible), look-ahead of the next section, a configurable end-of-song marker, song numbers in a chosen corner, and an alias shown in place of the number.
- A background per song or per section (colour, gradient, picture, video or camera), with dim, blur and opacity. Opacity is saved in the `.song` file.
- Favourites with play counts. Play count is recorded only when a song is actually shown live.
- Visual metronome with per-song BPM.
- Song counts, auto-fit slide sizing, "Auto fits each slide", and long verses split in half (configurable threshold).
- Import: the bundled converter reads SongBeamer `.sng`, OpenLP (`songs.sqlite` or OpenLyrics export), OpenSong, FreeShow `.show`, Free Worship, EasySlides `.xml`, Quelea `.qsp`, VideoPsalm `.json` and SoftProjector/SongPresenter `.sps`. It also pulls lyrics out of PDF, Word, PowerPoint and Keynote files, accepts several files or whole folders, and reassembles EasyWorship sections. Sample songs ship with the app.

### Chords and music
- Chords written inline as `[G]lyric` markup. Transpose by semitone for every language together, with a key palette and a chord picker. Chord types: major, minor, 7, maj7, m7, 6, m6, 9, add9, sus2, sus4, dim, dim7, m7♭5, aug.
- Chord-sheet paste import, and per-output chord charts. The stage monitor draws the live and next sections as a chord chart with key, capo and tempo.
- A Browser Source stage view for tablets has −1 / 0 / +1 transpose buttons that change only that output. It is enabled per profile, and each tablet is approved once on the desktop.
- Show-control work in progress (dev mode): macros, MIDI and OSC, and a documented control-in doc (`docs/CONTROL_IN.md`, `docs/SHOW_CONTROL.md`).

### Bible and scripture
- Browse 66 books and put a verse on screen, with a smart search box, whole-Bible or current-book search, Ctrl/Shift multi-verse selection, history, split browse mode, cross references next to the verse list, and per-translation book-name overrides.
- Up to six translations at once. The classic primary/secondary pair (side by side or stacked, with lower-third support and a swap) or an ordered stack of up to six, each in its own full-screen typography row. Translations can be sent to separate screens.
- Download translations inside the app: over 1,500 translations in more than 1,000 languages from eBible.org (USFX), the Zefania XML archive, Beblia, and a Holy Bible XML archive. They are converted to the app's `.spb` format, copyright is shown before install, and downloads resume. Other Zefania XML, USFX or Holy Bible XML files import through the converter, including the Russian Synodal format.
- Strong's dictionary tab: 14,000 Hebrew and Greek entries with transliteration, pronunciation, definitions and KJV usage, an interlinear view (Greek NT and Hebrew OT with word links), a Russian Strong's dictionary, filters, history, and a projected dictionary card.
- Follow-along: connect a speech-to-text feed and the app detects spoken references, or the next verse in a passage being read, and stages or goes live with it, tiered by match confidence. A "Next verse speed" chip sets balanced or fast pacing. Logs go to `~/.churchpresenter/bible-stt-logs/` and are deleted after 30 days.
- Bible verse editor with history, and a Bible Verse Fixer for verses with damaged ids.
- Animated Bible lower third (a Lottie band) with its own generator.

### Slides and presentations
- Opens `.pptx`, `.ppt`, `.key` and `.pdf` directly, with no Microsoft Office or Keynote needed (parsing is done in the JVM).
- Plays PowerPoint and Keynote entrance, emphasis and exit effects, per-paragraph builds, click-step sequencing, motion paths and slide transitions. Embedded video plays when VLC is installed, and the app warns when it is missing. PPTX text outline, glow, shadow and list numbers are drawn.
- Thumbnail grid, jump to any slide, auto-scroll with a timer, slideshow controls, speaker notes sent to the stage monitor, and shortcuts to clear slide content.
- Presentation remote: a phone or tablet shows thumbnails and goes live, with a URL password option and a kiosk "hide slides" mode.
- Hide any slide, and the choice is remembered per file.

### Media (images, video, audio, backgrounds)
- Pictures: point at a folder and get a thumbnail grid. Formats include jpg, png, gif, bmp and (through TwelveMonkeys ImageIO) PSD and other codecs. Slideshows have crossfade, fade and slide transitions, auto-advance from 1 to 30 seconds, looping, pinned folders, reordering and keyboard navigation. Hidden pictures are remembered per folder.
- Audio and video: local files or network streams (HTTP, RTSP and others) through VLC (VLC must be installed). It has play, pause, seek, volume, mute, audio-device choice, a stop button that rewinds, looping controls, background audio that continues across tabs, and SRT/WebVTT subtitles styled per output.
- Fit, Fill or Stretch per output profile.
- Backgrounds: solid colour, image, looping video, camera, gradient, or transparent. There are separate defaults for full screen, lower third, Bible and Songs, with per-output and per-song overrides, and a dim/blur/opacity look. Quick background tiles show video first-frame stills.
- Stock photo and video search with a free API key (Pexels, Pixabay) plus preloaded backgrounds for offline use.
- A media-bin style "Set as Background" action and drag onto the schedule.
- Companion Signage app for lobby screens (see Lobby signage below).

### Live input (cameras, NDI, capture)
- Cameras and capture cards open through a bundled ffmpeg, so nothing needs installing. A different ffmpeg can be chosen in Settings → Projection → Camera Capture. A camera can be a background or a Canvas layer.
- NDI source received as a Canvas layer, picked from a list or through the sender's low-bandwidth proxy. It needs the free NDI Runtime (SSE4.2 CPU).
- OMT (Open Media Transport) source received as a Canvas layer, from a list or an `omt://` address.
- Blackmagic DeckLink capture input.
- Screen capture and live web pages as Canvas layers.

### Text styling and themes/templates
- Per-output profile settings for Bible and song fonts, sizes, colours, alignment, shadows, outline, margins (up to nine tenths of the screen), auto-fit, and per-translation or per-language looks.
- Text boxes: drag and resize boxes for song titles, numbers, labels, language lines, Bible translations and references, captions, subtitles, Q&A text and stage zones. Text shrinks to fit, is cut off or spills over. Boxes snap to guides.
- Searchable font picker, an advanced font picker, and bundled Noto script fonts for Lottie lower thirds.
- Interface themes: 9 (FEATURES.md and the Theme README) or 12 (the wiki lists Light, Dark and ten accent palettes: Warm, Ocean, Rose, Midnight, Forest, Mocha, Studio, Slate, Sand, Plum) plus Auto. The sources disagree. View → Customize Theme builds a palette from one accent colour on a light or dark base, with font and list margin (Normal, Thin, Thinner).
- Output screens are never affected by interface theme or zoom.

### Transitions and animations
- Song and Bible crossfade, fade and slide transitions, with the outgoing slide kept whole.
- Announcement slide and scroll animations.
- Slide transitions inside presentations.
- Lottie lower thirds: 60 built-in template styles in the generator, an optional Detail line, text shaping for Tamil, Hindi, Arabic, Thai and similar scripts, and timing control (pause, hold, play through, fade in and out).
- An animated Lottie title slide for songs.

### Audience output and multiple screens
- Unlimited outputs: one window per connected display plus every DeckLink/SDI device. Outputs can be merged for video walls, started hidden, renamed, locked per screen (including a locked blank screen), or held on the last frame or black.
- Output profiles: every output follows a named, reusable profile with its content, Bible translations and song languages in its own order, and its own styling. Linked profiles follow a master and keep only their changes, with a Revert for each. "Profile sets" save which profile every output uses and apply them in one click.
- Display modes per profile: full screen, lower third, or stage monitor. Portrait and custom aspect ratios are supported, and a scene can have a second portrait layout.
- Adjust-on-preview: drag margins, position and text boxes on the picture.
- Live preview panel with a designable layout: templates, splits, named layouts and collapsible headers. A screen can be locked to one tab.
- Dev fallback window when only one monitor is present (for demos).

### Stage / confidence display
- A stage monitor with 2–5 zones (two arrangements at every count), routing of each content type to a zone with its own font, colour, alignment and shadow. It shows the current and next slide, clock, stopwatch, countdown, section labels, presenter notes, chord charts, and both Bible translations. Zones can be resized.
- It can also run as a Browser Source on a tablet.

### Remote control and mobile apps
- Built-in server (Ktor) with a REST and WebSocket API on default port 8765 (plain HTTP and `ws://` over the local network; a localhost-only port 8766 for an embedded view). The API is documented in `COMPANION_API.md` (about 2,200 lines).
- Companion apps for iOS (iOS 18.2 or later per the App Store; the website says iOS 16) and Android (Android 7.0, API 24 or later). They are free, use no account, and are in 35 languages. They pair by scanning a QR code or typing the address.
- Remote mode: browse songs and Scripture, build the schedule, go live, clear, upload photos and presentations, control presentations, view dictionary, announcements, web and media tabs, moderate Q&A, and draw on slides (operator approves).
- Standalone mode: the phone or tablet is the presenter. It copies songbooks and Bible translations over Wi-Fi once, then projects to a TV by AirPlay, Cast, HDMI/USB-C adapter or a browser, with no computer. It supports chords, themes, video, calendar planning, and a CCLI report.
- Control stays with the operator: actions ask for approval on the desktop, with per-device allow/block lists and per-device permissions (control the screen, add to schedule, remove from schedule, go live, upload files), plus an optional API key.
- A web remote page and a public Q&A page need no app.
- Bitfocus Companion: ready-made HTTP trigger buttons and a native Companion Satellite connection with live status in the app, so Stream Deck and other hardware can control it.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)
- NDI output: sends outputs as NDI sources with alpha (true per-pixel transparency), fill-only, or discrete fill + key. Needs the free NDI Runtime.
- OMT output (MIT-licensed libraries shipped inside the app), with alpha mode and quality choices. Receivers named include vMix, OBS (with the plugin) and FreeShow.
- Browser Source output: a transparent OBS/vMix-ready page with true alpha, per-output resolution and fps, custom names, and crossfaded mode switching.
- Fill + key signals for hardware keying, including SDI through Blackmagic DeckLink.
- Blackmagic ATEM: uploads animated lower thirds to the media pool (compressed, pre-rendered cache, quick-upload mode), shows pool capacity and reachability, and drives the upstream key (DSK) on go live.
- OBS Studio WebSocket: automatic scene switching with per-content-type mapping.

### Live captions, Q&A and other overlays
- Live captions and translation: connects to a separate STT server. A rolling transcript, pop-on blocks or a one-line ticker. A word-by-word or letter-by-letter reveal, silence fade, interleaved two-language layouts, per-screen styling, and captions on startup. The STT server (`ChurchPresenter/STT`, Python) runs locally on CPU or NVIDIA CUDA, using Faster-Whisper, with translation to 200+ languages (NLLB-200 or MADLAD-400). Apple Silicon runs on CPU.
- Audience Q&A: people scan a QR code and submit questions from phones with no app. Admin moderation (approve, deny, edit, queue, mark done), upvoting (undo allowed), named sessions, history export, optional public access over a Cloudflare tunnel, and key/fill output. A phone can also moderate. QR code colours and message are editable.
- Announcements: on-screen text with slide and scroll animations, colours, speed, looping, a set duration or until cleared. The next lyric line or verse takes an announcement down.
- Countdown timers: to a duration or a specific clock time, with colours and an end message.
- Lobby signage: a Raspberry Pi (Pi 5 4 GB reference), a mini PC (Debian/Ubuntu) or an Android TV runs the Signage player and plays playlists of pictures, videos, folders, streams, SmugMug slideshows and web pages on a weekly schedule with ChurchPresenter's PC off. It turns the TV on and off over HDMI-CEC, offers "touch pages" with an on-screen keyboard and a PIN, and is managed from the Signage tab. The player (`ChurchPresenter-Signage`) is "in development" per its README.

### Canvas / scene compositor
- Layered scenes from images, text, colour, video, shapes, gradients, clocks, QR codes (URL, WiFi, contact card, email, SMS), live cameras, screen capture, NDI and OMT sources, web pages, Bible verses and timers. Scenes have a size menu, duplicate button, portrait layouts, drawing tools and per-layer position, size and opacity. They can be added to the schedule.

### Web
- A Web tab presents any URL through an embedded Chromium (JCEF). It has bookmarks, back/forward, zoom, interactive mode, a QR code of the URL and a mobile-layout option. The web page can be rendered off-screen.

### Integrations (summary)
- Planning Center Online (import), Bitfocus Companion and Companion Satellite (Stream Deck), OBS Studio (WebSocket), Blackmagic ATEM, Blackmagic DeckLink, NDI, OMT, Pexels and Pixabay, eBible.org, Zefania archive, Beblia, Cloudflare tunnel (Q&A), and Sentry (crash reports). CCLI SongSelect lookup is not listed; CCLI reporting is local only. No MIDI/DMX is listed in the current feature list. MIDI/OSC and macros exist behind dev mode only.

### Cloud, sync and collaboration
- The product is offline-first and needs no account or cloud for the desktop app.
- Instance Link: a second ChurchPresenter instance (overflow room, other campus) follows a primary and mirrors Bible, songs, pictures, presentations, media, canvas, Q&A and dictionary. It has heartbeats, reconnect with backoff, command acknowledgement and a Controller mode.
- Calendar sync with phones through an end-to-end encrypted relay.
- A shared signage folder.
- The roadmap lists a shared library across a church's machines, roles and multi-operator control as future work.

### Reporting and licensing
- Statistics window: songs, Bible and activity over time for the last 3, 6 or 12 months, a calendar year, all time, or an exact range. Remove entries or clear all.
- CCLI usage report: date-filtered CSV and Excel export, CCLI numbers resolved from the song library.

### Import/export and backup
- Schedule export/import. Settings export and import (passwords excluded, import can keep the machine's own). Converter for songs and Bibles. Song and Bible files use app formats (`.song`, `.spb`). Exports include CCLI CSV/XLS, the Q&A session, a service PDF, and an SRT/HTML transcript from the STT server.
- External folders for Bibles and songs so data survives upgrades.

### App, settings and languages
- 35 interface languages per the website (34 in FEATURES.md and the "Why" page; the lists differ): English, Spanish, French, German, Portuguese, Dutch, Swedish, Norwegian, Finnish, Estonian, Latvian, Polish, Czech, Slovak, Croatian, Romanian, Ukrainian, Russian, Belarusian, Kazakh, Uzbek, Turkish, Arabic, Persian, Hindi, Nepali, Tamil, Thai, Lao, Japanese, Chinese, Indonesian, Malay, Tagalog and Swahili. Right-to-left layout for Arabic and Persian. Tahitian was added in v26.17.29.
- Interface zoom 80–200% (Ctrl =, Ctrl −), tab label styles, tab visibility menu, rebindable shortcuts (Help → Keyboard Shortcuts), the F11 shortcut for Lower Thirds, Escape to blank, and Ctrl+Tab to return to the live song.
- A first-run setup wizard for Bibles, VLC and display setup. Help-menu tutorial videos.
- "Wick", an in-app helper lamp that is off until started from Help → Show Helper. It gives tips and does simple jobs on request, and a small sentence model (all-MiniLM-L6-v2) runs locally.
- A hidden crossword tab.
- Updates: in-app download and install, an optional interval, and a stable/pre-release choice. Microsoft Store installs update through the Store. Launch at login.
- Crash reporting and anonymous usage reporting with an opt-in/out switch.

### Licensing and pricing
- GNU GPL v3 (GitHub's licence detector reports GPL-3.0). "$0 free forever", no subscription, no seat limits. An EULA is shown on first run. Bundled ffmpeg (GPL build), OMT libraries (MIT) and the Wick model (Apache 2.0) carry their own terms. The NDI Runtime is a separate download. Mobile apps are free.

## Tech stack

### Confirmed

- **Language and UI:** Kotlin 2.4.21 with Compose Multiplatform 1.12.2 and Material 3 (1.12.0-alpha03) in `gradle/libs.versions.toml`. The desktop app is a Compose Desktop (JVM) application, with the main class `org.churchpresenter.app.churchpresenter.MainKt` and all app code in `composeApp/src/jvmMain/kotlin`. GitHub reports about 36.6 MB of Kotlin, 116 KB of Python, 62 KB of C++, and small amounts of HTML, shell and Java. The repository topics are `compose-multiplatform`, `kotlin-multiplatform`, `desktop`.
- **Rendering of output:** Skiko (Skia) through Compose, with a render API chosen at runtime (`MainLogic.preferredRenderApi`). `GRAPHICS_BACKEND.md` says Metal is pinned on macOS, OpenGL on Linux, and Windows is left to Skiko (Direct3D); `CHURCHPRESENTER_RENDER_API` or `-Dchurchpresenter.renderApi` accepts DIRECT3D, OPENGL, METAL or SOFTWARE. Release notes show Windows moved from Direct3D to OpenGL in v26.3.36, then back to "stop forcing OpenGL" in v26.11.161, and gained a software fallback in v26.18.77. Lottie animation uses Compottie 2.3.3. Off-screen rendering (`ComposeScenePump`, `OffscreenOutputContent`) feeds NDI, OMT, Browser Source and DeckLink outputs.
- **Video playback:** vlcj 4.8.3 over a user-installed VLC (system requirements: "VLC must be installed"). Cameras and capture cards run through a bundled ffmpeg (SHA-256-pinned builds from `gradle/ffmpeg-builds.properties`, GPL-enabled). DeckLink is accessed through JNI/JNA code in the app (the v26.6.143 notes mention "DeckLink parsing logic and fix JNI error handling"). JNA 5.19.1 is used for NDI and OMT native libraries.
- **Embedded browser:** JCEF through `me.friwi:jcefmaven` 143.0.14 (Chromium). It drives the Web tab, the browser-source rendering, and CDP-based page capture.
- **Presentations:** Apache POI 5.5.1 (poi, ooxml, scratchpad) and Apache PDFBox 2.0.37, with a custom in-JVM engine (`:presentation-engine`) for PPTX/PPT/Keynote animation. TwelveMonkeys ImageIO 3.15.3 handles extra image formats. Keynote parsing needs `aircompressor` (Snappy).
- **Networking:** Ktor 3.6.1 server (Netty, WebSockets, CORS, content negotiation, partial content) and CIO client; JmDNS 3.6.5 for mDNS discovery; BouncyCastle 1.87 for self-signed certificates (`SslCertificateManager`); `socket.io-client` 2.1.2 and OkHttp 4.12.1; a `cloudflared` tunnel process (`TunnelManager`) for public Q&A; ZXing 3.5.4 for QR codes; a pure-Kotlin ATEM UDP client (`:atem`) and a pure-Kotlin Bitfocus Companion Satellite client.
- **Storage:** `settings.json` handled by `:settings` (`SettingsManager`) with versioned migration. Bibles are stored in the app's `.spb` format, and songs in `.song` files (older `.sps` files are converted). Statistics and the converter use SQLite through `sqlite-jdbc` 3.54.1.0. User data lives under `~/.churchpresenter/` (crash reports, logs, caches). The STT server stores sessions in SQLite.
- **Serialisation and async:** kotlinx.serialization 1.13.0 and kotlinx.coroutines 1.11.0, with AndroidX lifecycle ViewModels (`org.jetbrains.androidx.lifecycle`).
- **Speech-to-text and detection:** a separate Python STT server using Faster-Whisper, optional OpenAI Whisper and HuggingFace models, Silero VAD, PANNs, NLLB-200 and MADLAD-400 (its README). The "Bible Lookup Engine" (`:bible-engine`, formerly a `ChurchPresenter-BLE` submodule) detects references. The helper "Wick" loads all-MiniLM-L6-v2 weights in plain Kotlin.
- **Telemetry and crash reporting:** Sentry 8.66.0 with Logback 1.6.8 (`:diagnostics`, with PII scrubbing). The mobile app uses Firebase Analytics, Crashlytics and Sentry (website FAQ).
- **Module structure:** a single Gradle build with about 80 modules, including `:settings`, `:theme`, `:core-models`, `:bible`, `:bible-formats`, `:bible-engine`, `:song-chords`, `:songlibrary`, `:calendar`, `:presentation-engine`, `:lottieGenerator`, `:converter`, `:planning-center`, `:companion-satellite`, `:atem`, `:ndi`, `:omt`, `:obs`, `:signage`, `:server`, `:updater` and `:diagnostics`. The build uses Gradle 9.x, detekt 1.23.8, Roborazzi screenshot tests, JUnit 4 on the JUnit Platform, MockK, Kotest property tests and PIT mutation testing. A layered module table is checked in the build (`build-logic`).
- **Packaging and updates:** Compose Desktop `nativeDistributions` with formats `Dmg`, `Msi`, `Exe` and `Deb`, package name `ChurchPresenter`, vendor "Church Presenter", `includeAllModules = true`, and a bundled JRE (JDK 21 toolchain). `jpackage` needs JDK 21 (Java 24 breaks jlink). macOS builds use the JetBrains Runtime 21 and are signed and notarised. Windows is also packaged as MSIX and submitted to the Microsoft Store (`store-submit.yml`). Releases are published on GitHub with CI workflows `build.yml`, `nightly.yml`, `test.yml`, `screenshots.yml`, `soak.yml`, `render-benchmark.yml`, `mutation-test.yml`, `monkey.yml`. The in-app `UpdateChecker` reads the GitHub releases API for the newest release with an installer for the OS and CPU. A count-only download beacon is sent to churchpresenter.org.
- **JVM settings:** `-Xms512m -Xmx3072m`, G1 GC, and `--add-opens` flags for POI, PDFBox, JavaFX and JCEF. JavaFX 21.0.12 is in the version catalogue.
- **OS requirements (official page):** Windows 10 (1809+) or 11, x86_64; macOS 11 Big Sur or later (arm64 and x86_64); Linux Ubuntu 20.04 or later per the website (glibc 2.31+), x86_64, with arm64 and armhf "also supported" per the website, though the README and release notes list Ubuntu 22.04, Debian 12 and Linux Mint 21 or newer and only an `amd64` `.deb`. Linux needs X11 or XWayland and DBus (native file chooser). CPU: 64-bit dual core. RAM: 512 MB free heap, 1.5 GB recommended, 2+ GB system RAM. Disk: about 300–500 MB. Display: 1280×720 or higher. NDI needs SSE4.2.
- **Mobile app:** Kotlin Multiplatform with Compose Multiplatform for Android and iOS (targets Android, iOS and Web per its README), Firebase, fastlane, GitHub Actions signing. App Store size is 93.3 MB. The seller is Andrei Chernyshev, and the Android package id is `com.church.presenter.churchpresentermobile`. The mobile app embeds the `signage-core` module.

### Inferred

- The desktop app is not a native-widget or Electron app: it is a JVM process that draws all UI and output in one Skia canvas per window. Running outputs as windows on each display and as off-screen Skia scenes explains why virtual outputs (NDI, OMT, Browser Source, DeckLink) share one render path. This follows from `OffscreenOutputContent` and `ComposeScenePump` in the module list.
- Using one embedded Chromium for both the Web tab and OBS browser-source output suggests the Browser Source page is served by the Ktor server and consumed by an external browser, while JCEF renders live sites. The `BrowserSourceRoutes` and `CdpPages` file names support this but no document spells it out.
- The "Instance Link" and Calendar relay need a server run by the project. The Calendar feature says it is "end-to-end encrypted through a relay" and the release notes mention "LiveMap" pings and a download counter on churchpresenter.org, so the project appears to run at least a small cloud service for these. Its provider and stack are not documented.
- The `.song` and `.spb` formats are project-specific. The `.spb` extension suggests a descendant of SoftProjector's Bible format, since `.sps` songs are converted, but no source states this.
- The project appears to use AI coding assistants. `CLAUDE.md`, `AGENT.md` files per module, and a roadmap note (`ROADMAP.md`) are checked in, and the repository's `.gitignore` contains an `.impeccable` entry. This is an inference from file names only.
- Version numbers do not follow SemVer; the minor and patch numbers are a commit count split to fit the MSI limit (confirmed above), so a larger minor number does not signal larger changes.

## Sources

- https://github.com/ChurchPresenter/ChurchPresenter (repository, README, FEATURES.md, ROADMAP.md, AGENT.md, DEVELOPMENT_GUIDE.md, BUILD_INSTALLERS.md, GRAPHICS_BACKEND.md, COMPANION_API.md, THIRD_PARTY_*.md, LICENSE.txt, `gradle/libs.versions.toml`, `composeApp/build.gradle.kts`, `docs/LAYER_MODEL.md`, `updater/AGENT.md`)
- https://github.com/ChurchPresenter/ChurchPresenter/releases (all 31 releases and pre-releases listed on 2026-12-03, read through the GitHub API)
- https://github.com/ChurchPresenter/ChurchPresenter/tags, https://github.com/ChurchPresenter/ChurchPresenter/graphs/contributors (via API)
- https://github.com/ChurchPresenter (organisation and repository list)
- https://github.com/ChurchPresenter/ChurchPresenter-Mobile (README, releases, tags)
- https://github.com/ChurchPresenter/ChurchPresenter-Signage (README)
- https://github.com/ChurchPresenter/STT (README)
- https://github.com/churchstudioCP/ChurchPresenter (fork metadata)
- https://www.churchpresenter.org/ (home)
- https://www.churchpresenter.org/about/
- https://www.churchpresenter.org/why/
- https://www.churchpresenter.org/features/ and https://www.churchpresenter.org/features/live-captions/
- https://www.churchpresenter.org/wiki/
- https://www.churchpresenter.org/faq/
- https://www.churchpresenter.org/system-requirements/
- https://www.churchpresenter.org/changelog/
- https://www.churchpresenter.org/eula/ and https://www.churchpresenter.org/privacy/
- https://www.churchpresenter.org/blog/church-presenter-is-free-and-open-source/
- https://www.churchpresenter.org/sitemap.xml
- https://apps.apple.com/app/id6761505183 (iOS app listing and version history)
- https://play.google.com/store/apps/details?id=com.church.presenter.churchpresentermobile (Android listing, link found on the home page; the page content was not usable)
- https://churchsoftware.co.uk/software/church-presenter/ (third-party directory profile, checked 2026-07-25 per the page)
- https://sourceforge.net/projects/church-presenter/ (not readable: Cloudflare returned 403; only a search-result snippet was seen)
- https://www.producthunt.com/p/church-presenter/church-presenter (returned 403; only a search-result snippet was seen)
