# Quelea

Quelea is a free, open-source church presentation and projection application for displaying song lyrics, Bible passages, presentations, PDFs, images, videos, web pages, timers, and scrolling notices during worship services. It was founded and is led by Michael Berry (`berry120`) in the United Kingdom, with long-time core contributions from Ben Goodwin (UK, joined 2010), Arvid Nyström (Sweden, documentation, Swedish translation, audio recording, and mobile apps), and volunteer developers and translators worldwide. Quelea is distributed at no cost under the GNU General Public License v3.0 or later (GPL-3.0-or-later) with no paid tiers, subscriptions, or commercial add-ons, and its documentation is licensed under CC-BY-SA 4.0. It runs on Windows (64-bit x64), macOS, and Linux (Snap, Flatpak, and cross-platform Java installer). Public development began around 2010–2011 (earliest archived changelog: v0.4.2 on 19 December 2011). The current stable release is **2024.0** (released 2 February 2024, with a refreshed Windows installer `quelea-2024.0.1-x64-windows-install.exe`), while the current pre-release is **2027.0 Beta 1** (released 28 November 2026).

*Researched on 2 December 2026 from the official website (`quelea.org`), the primary GitHub repository (`quelea-projection/Quelea`) including `build.gradle`, Java source files, changelogs, packaging manifests, and releases, companion repositories (`quelea-projection.github.io`, `quelea-android-remote`, `planning-center-java-api`, `libAVPlayerJava`), Snapcraft/Flathub listings, mobile store listings, SourceForge archives, and the official Quelea Discourse community forum.*

---

## Development history

| When | Version | What landed |
| --- | --- | --- |
| 2010 – Dec 2011 | 0.1 – 0.4.2 | Initial Java project founded by Michael Berry (Ben Goodwin joined in 2010); hosted initially on Google Code (`code.google.com/p/quelea-projection`). By 0.4.2 (19 Dec 2011): custom projector coordinates, externalized language files, Kingsway song importer, single-line song panel mode, and RSV Bible support. |
| Feb – Sep 2012 | 0.5 – 0.5.3 | Reworked UI removing the early ribbon layout; added Stage View, video volume/status/time bar, PPTX presentation support, drag-and-drop image backgrounds onto songs/passages, text shadows, live monitor count reload, Ctrl-click Quick Edit, and schedule corruption warnings. |
| Jan – Oct 2014 | 2014.0 (Genesis / 0.6) & 2014.1 (Exodus) | Complete UI rewrite in JavaFX and rewritten video engine; new database format; bundled JRE; video backgrounds; fading clear/black/logo screens; projector test patterns; song translations; Mobile Remote control server; PDF export; DVD/Blu-ray, YouTube, and `.vlcarg` support; importers for OpenSong, OpenLP, EasySlides, Plain Text, ZionWorx, EasyWorship, and OpenLyrics (import/export). |
| Jan – May 2015 | 2015.0 – 2015.3 | Upgraded to Java 8 (8u40 bundled on Windows) with Modena UI skin; countdown timers with save/library tab; Video Library tab; Mobile Lyrics QR code generator; schedule auto-advance and video auto-play; non-breaking lines; European chord notation (`H`, Unicode sharps/flats, `is`); overflow traversal across schedule items; importers for MediaShout, EpicWorship, SongPro, and Songs of Fellowship (SoF); expanded Remote Control API for Android apps. |
| Dec 2015 – Oct 2016 | 2016.0 – 2016.2 | Labelled section titles with keyboard jump keys (`1`–`9`, `C`, `B`, `P`, `T`); `+` key to append next Bible verse live; experimental audio recording (WAV + VLC MP3 conversion); PDF display; native PowerPoint control; live Website display; Image Groups; audio file schedule items; Live Text feed to Mobile Lyrics; Planning Center Online (PCO) import; drag-and-drop media into schedules; importers for Presentation Manager, Mission Praise, VideoPsalm, and FreeWorship. |
| Feb – Sep 2017 | 2017.0 – 2017.1 | Separate 32-bit and 64-bit Windows installers; YouTube UI disabled by default due to upstream API/encryption changes; ScreenMonkey import; countdown-to-clock-time syntax (`##:##am/pm`); PDF and Image Group slide previews in Mobile Remote; startup and video-panel memory fixes; macOS video playback and deadlock fixes. |
| May – Jun 2018 | 2018.0 – 2018.1 | Migration of releases and issue tracking to GitHub (`quelea-projection/Quelea` created 23 May 2018); experimental CCLI-compliant small text; Worship Him importer; Java 9/10 compatibility; Linux VLC/drag-and-drop/resize fixes; CP1252 EasyWorship parsing; `.deb` installer icon fix. |
| Mar – Jul 2019 | 2019.0 – 2019.1 | Dedicated macOS `.app` release (`mac.zip`) and Linux Snap package (`snap install quelea`); dark UI theme option; separate persistent global themes for songs vs. Bibles; custom song theme override of global theme; removed Paradox requirement for EasyWorship import; removed schedule email feature; video looping; diacritic-insensitive Bible and song search; extended chord symbols; song preview in database list; CCLI numbers in schedule PDF export. |
| Aug 2020 | 2020.0 | Rebuilt Options dialog using PreferencesFX; song sequences (verse order); slide-to-slide fade transitions; live item indicator; ProPresenter 4/5/6 importer; song list CSV export; removed deprecated SongSelect USR import; ZIP archive support in importers; updated SoF 6 parser; fixed Planning Center integration; raised max thumbnail size from 500 to 1000 px. |
| Sep 2021 | 2021.0 | OSIS XML and Beblia XML Bible support plus 66-book Bibles without explicit book names; auto-detected character sets on Bible/song imports; configurable church CCLI number in Options; customizable keyboard shortcuts; option to hide Stage View clock; background color highlight box behind lyrics text; independent Preview/Live divider toggle; macOS schedule-open and dialog-switch crash fixes. |
| Apr 2022 | 2022.0 | Base runtime upgraded to Java 11 and OpenJFX 17; global default song translation option; CORS (`Access-Control-Allow-Origin: *`) enabled on Mobile Lyrics HTTP endpoints; OS global file-open handler for `.qsch` schedules; auto-unchecking black/logo when autoplaying videos; OpenLyrics verse-order import and QSP song-sequence export fixes; Revelation schedule bugfix. |
| Dec 2023 – Feb 2024 | 2024.0 Beta 1/2 & **2024.0** (2 Feb 2024) | Major video architecture shift from VLC/VLCJ to **GStreamer** (`gst1-java-core` / `gst1-java-fx`); live video playback and animated video backgrounds inside Preview panels; video files supported as Logo displays; drag-and-drop videos onto schedules; song info placement on first, last, or all slides; option to prevent blacking Stage View with Main display; all schedule item types included in printed schedules; image group renaming; multi-selection in song database; French-locale Options crash fix. **Regression:** `.vlcarg` files stopped working due to VLC removal. A refreshed Windows installer (`quelea-2024.0.1-x64-windows-install.exe`) was later attached to the v2024.0 release to bump the bundled JRE. |
| 2024 – 2026 | CI-RELEASE & Community Activity | Master branch remained active via automated GitHub Actions `CI-RELEASE` builds (adding Flatpak bundles alongside Windows, macOS, Cross-platform JAR, and Snap `--edge` builds) and Windows code signing via SignPath.io. During the multi-year gap between 2024.0 and the next stable release, community contributor builds (notably the unofficial "QueleaJP" expansion pack discussed on Discourse) circulated experimental UI and plugin-manager additions. |
| 28 Nov 2026 | **2027.0 Beta 1** | Major modernization: upgraded to **Java 25 and OpenJFX 25**; refreshed modern UI theme; **Universal Search** (`Ctrl`/`Cmd+K`) across songs, Bible passages, images, videos, timers, and notices with preview; song search by CCLI number; **multi-version Bible display** (multiple translations on one slide in chosen order with optional separator) and redesigned Bibles tab with book/chapter/verse grid; **SVG vector logos** plus configurable logo size, anchor position, and X/Y offsets with preview; **Picture-in-Picture (PiP)** floating control/preview widget while using other apps; floating live slide preview inside the Song Editor; **print preview dialog** and schedule printing with optional lyrics/chords; save notices without showing live and show notices in main live preview; time-of-day countdown timers; opaque black letterboxing for non-filling images/PDFs/slides; major performance gains for large song databases and duplicate checks; HSQLDB immediate disk commit (`SET FILES WRITE DELAY FALSE`) fixing data loss on exit; macOS GStreamer freeze/crash fixes and muted background/logo videos. |

### Patterns

- **Release cadence:** Historically aimed at roughly one to two stable releases per year (2014–2019), slowing to an annual cadence (2020–2022) and then multi-year intervals (2022 → 2024 → 2027 cycle), reflecting a volunteer spare-time maintenance model led by Michael Berry.
- **Beta and CI channels:** Every major release goes through numbered `beta-1`, `beta-2` (and occasionally `beta-3`) pre-releases on GitHub and the Snap `--beta` channel before stable promotion. Continuous integration builds (`CI-RELEASE` tag on GitHub and `snap install --edge quelea`) are automatically published on every push to `master` and explicitly marked unsuitable for production.
- **Direction of development:** Steady progression from a Swing-era Java lyric projector (0.x) to a JavaFX multimedia suite (2014–2022), followed by runtime modernization (Java 8 → Java 11/OpenJFX 17 → Java 25/OpenJFX 25), replacing external VLC/AVFoundation playback with unified GStreamer pipelines (2024–2026), and UX modernization (Universal Search, multi-version Bibles, SVG logos, PiP mode, and print preview in 2027.0 Beta 1).
- **Recurring fix themes:** Cross-platform video playback stability and memory leaks (especially macOS deadlocks and Linux/Windows codec handling), display scaling and multi-monitor/projector window positioning across OSes, character encoding and font rendering in PDF exports and third-party song importers, and database/startup performance on large song libraries.
- **Ownership and governance:** Remains independently led by founder Michael Berry (`berry120`) under the `quelea-projection` GitHub organization with no corporate acquisition, foundation transfer, or commercialization. The project FAQ explicitly states that donations are not solicited to accelerate development because progress is constrained by volunteer spare time rather than funding.
- **Notable trade-offs and community friction:**
  - **VLC to GStreamer regression (2024.0):** Migrating away from VLC broke `.vlcarg` files, which power users relied on for live camera/capture-device backgrounds and custom VLC arguments; no built-in replacement for live video capture was shipped in 2024.0.
  - **YouTube integration removal/disabling (2017.0 onward):** YouTube buttons were disabled by default after upstream YouTube changes broke playback reliability.
  - **Long gap after 2024.0:** The nearly three-year span between 2024.0 (Feb 2024) and 2027.0 Beta 1 (Nov 2026) led some users to adopt unofficial community builds (such as QueleaJP) until upstream development accelerated sharply in late 2026 toward Java 25 / 2027.0.

---

## Features (current version)

Features below reflect **Quelea 2024.0** (current stable release), with features introduced in **2027.0 Beta 1** explicitly noted in brackets.

### Service planning / playlist
- **Order of Service (Schedule):** Left-hand panel holding an ordered list of songs, Bible passages, single images, image groups, videos, audio files, DVDs, presentations (`.ppt`/`.pptx`/OpenOffice), PDFs, live websites, and countdown timers.
- **Drag-and-drop & reordering:** Reorder items by dragging or using up/down/remove buttons; drag images, videos, PDFs, or presentations directly from the OS file manager or library tabs into the schedule.
- **Preview vs. Live workflow:** Three-column control layout (Schedule + Library tabs on left, Preview panel in center, Live panel on right). Items can be previewed without going live (`Ctrl+Click` or drag to preview pane) and sent live via `Space` or the Go Live button.
- **Schedule automation options:** Optional auto-advance preview to next schedule item on Go Live, overflow traversal (`Page Down` advances from the last slide of one item to the next schedule item), copy-song-to-schedule-by-default (edits stay local to the schedule without modifying the database), and clear-live-on-removal toggle.
- **Live item indicator:** Visual highlight distinguishing the currently live item and previewed item in the schedule.
- **Universal Search [2027.0 Beta 1]:** `Ctrl+K` / `Cmd+K` search modal spanning songs, Bible passages, images, videos, timers, and notices with inline preview and one-step addition to the schedule.
- **Schedule files (`.qsch`):** Self-contained schedule files with optional media embedding enabled by default; double-click OS file association supported.
- **Schedule printing & PDF export:** Print or export the order of service to PDF (including CCLI numbers and all item types). **[2027.0 Beta 1]:** Adds an interactive print preview dialog and an option to include full song lyrics (with or without chords) in printed schedules.

### Songs and lyrics
- **Song database:** Local searchable library supporting search by title, lyrics phrase, author, and **[2027.0 Beta 1]** CCLI number, with diacritic-insensitive matching and title-priority ranking. Supports multi-selection for bulk actions.
- **Song metadata:** Title, author, CCLI number, copyright, year, publisher, key, capo, info/notes, default theme, and song sequence.
- **Section titles:** Built-in recognized headers (`Verse` with optional number, `Chorus`, `Pre-chorus`, `Bridge`, `Tag`, `Interlude`, `Ending`, `Intro`, `Outro`, `Coda`) color-coded in Preview/Live panels and jumpable via single-key shortcuts (`1`–`9`, `C`, `B`, `P`, `T`, `I`, `O`).
- **Line-type overrides:** Explicit suffixes (`//chords`, `//lyrics`, `//title`) override automatic line classification; non-breaking lines are also supported.
- **Song sequences:** Custom slide playback order defined via drag-and-drop dialog or shorthand abbreviations so repeated sections (e.g., choruses) do not need to be typed twice.
- **Multi-language song translations:** Store multiple named translations per song and display one secondary translation interleaved line-by-line (with separate font/style controls in themes) on the projector, or let congregants choose their own language on Mobile Lyrics. Supports setting a global default translation and optional automatic machine translation (via Microsoft Translator API).
- **Quick Edit:** `Shift+Click` (or `Ctrl/Shift` hover pencil) on a slide opens a lightweight dialog to fix typos live without opening the full song editor.
- **Spell check:** Integrated dictionary spell checker (`F7` in song editor) with bundled wordlists for 7 locales (`cs`, `de`, `gb`, `nl`, `sk`, `sv`, `us`), plus Add-to-dictionary and Ignore actions.
- **Song editor live preview [2027.0 Beta 1]:** Toggleable floating panel inside the song editor showing the slide currently being edited as it will render live.
- **Small song text (CCLI compliance):** Configurable corner overlay (top/bottom, left/right, configurable screen-height percentage) showing title, author, copyright, and church/song CCLI numbers on the first, last, or all slides.

### Chords and music
- **Inline chord entry:** Enter chords on lines directly above lyrics; Quelea automatically detects chord lines (including European notation: `H`, Unicode `♯`/`♭`, `is` suffix, and extended chord symbols) and hides them from the main congregation screen while rendering them on Stage View and Mobile Lyrics/Stage Mode.
- **Transposition:** Built-in chord transpose tool in the song editor and via the Remote Control HTTP API (`/transpose`).
- **Chord printing & PDF export:** Exporting or printing an individual song (or full schedule in 2027.0 Beta 1) prompts whether to include chords and translations.
- **Audio playback:** Standalone audio files (`.mp3`, `.wav`, `.wma`) can be added directly as schedule items.
- **No sheet music / multitrack / DAW playback:** Quelea does not include notation rendering, MusicXML/ChordPro native multi-track stem playback, or click-track engines.

### Bible / Scripture
- **Bundled translations:** Ships with 4 XML Bibles (`asv.xml`, `kjv.xml`, `net.xml`, `rsv.xml`).
- **Supported import formats:** Zefania XML (`.xml`), OpenSong XMM (`.xmm`), OSIS XML, Beblia XML, and 66-book XML Bibles without explicit book names; automatic charset detection on import. **[2027.0 Beta 1]:** Supports book names inside chapter tags in Zefania XML.
- **Passage entry & live extension:** Filterable book selection with chapter:verse ranges (`3:16-17`), open-ended ranges (`3:16-` adds remainder of chapter), and comma/semicolon-separated multi-passages (`3:16-17;3:21`). Press `+` while a passage is live to append the next verse on the fly; right-click any schedule passage to switch translations.
- **Bible Search & Bible Browser:** Full-text Lucene-indexed search across one or all installed translations (triggers at 4+ characters, diacritic-insensitive) plus a full-book Bible Browser under Tools.
- **Slide layout controls:** Toggle verse numbers, keep verses whole across slides vs. split by character count (default 80 chars), or enforce a maximum number of verses per slide (default 5); configurable small reference text (book/chapter/verse) position and size.
- **Multi-version display & redesigned Bibles tab [2027.0 Beta 1]:** Display a Bible passage in multiple versions simultaneously in a user-chosen order with an optional separator line between versions; new Bibles tab allows typing references or picking book/chapter/verses from a grid with live multi-version preview.

### Slides and presentations (PowerPoint / PDF / OpenOffice / Web)
- **Microsoft PowerPoint (`.ppt`, `.pptx`):** Two modes—built-in static slide rendering via Apache POI (cross-platform, no Office required) or native PowerPoint slideshow control preserving animations/transitions (via VBScript / PowerPoint Viewer key events on Windows, and AppleScript / `osascript` with macOS Automation + Accessibility permissions on macOS).
- **OpenOffice / LibreOffice Impress:** Experimental native presentation integration via the OpenOffice UNO Java API (`jurt`/`juh`/`unoil`/`bootstrap-connector`).
- **PDF display:** Native PDF rendering via Apache PDFBox with thumbnail grid navigation and optional automatic slide looping at a configurable interval (seconds).
- **Keynote:** Not natively supported (must be exported to PDF or PowerPoint).
- **Live Web display:** Embed and project live web pages using JavaFX `WebView`, with back/forward/refresh/URL bar/zoom controls and click-forwarding from the operator preview screenshot (subject to JavaFX WebKit limitations and Windows DPI scaling caveats).
- **Letterboxing [2027.0 Beta 1]:** Non-screen-filling images, PDF pages, and presentation slides now display opaque black bars instead of transparent margins.

### Media (images, video, audio, backgrounds)
- **Supported image formats:** `.png`, `.jpg`, `.jpeg`, `.gif`, `.bmp`, `.tiff` (plus `.svg`/`.svgz` for logos in 2027.0 Beta 1).
- **Image library & Image Groups:** Built-in Image Library tab (drag onto schedule or directly onto a song/Bible item to set its background) plus multi-image **Image Groups** navigated and looped like slide decks and renameable in the schedule.
- **Supported video formats:** `.mkv`, `.mp4`, `.m4v`, `.flv`, `.avi`, `.mov`, `.rm`, `.mpg`, `.mpeg`, `.wmv`, `.ogm`, `.ogg`, `.mrl`, `.asx`, `.m2ts`, `.ts` (decoded via GStreamer).
- **Video playback features:** Play/pause/stop, seek bar, elapsed/total time display, volume slider, loop toggle, autoplay on Go Live (auto-unchecks Black/Logo), optional Video Library tab, and live video playback/animated backgrounds inside Preview panes (2024.0+). Clear "unsupported video" placeholder image for undecodable files.
- **Logo screen:** Dedicated toggle (`F5`) fading to a church logo image or video (2024.0+). **[2027.0 Beta 1]:** Adds SVG/SVGZ vector logo support (transcoded via Apache Batik at projector resolution) and configurable size (`5%`–`100%`), anchor position, and X/Y offsets (`-50%` to `+50%`) with preview.
- **DVD / Blu-ray:** Menu item supported on Windows/Linux (hidden on macOS); reliant on underlying media backend.
- **Audio recording:** Built-in sermon/service audio recorder capturing 44.1 kHz, 16-bit stereo WAV via Java Sound API (`javax.sound.sampled`), with editable filename, elapsed timer, exit warning, and optional MP3 conversion (historically via VLC; note `RecordingEncoder.java` still references VLC).

### Live input (cameras, NDI, capture)
- **No native camera/capture or NDI input in current versions:** Prior to 2024.0, users could pass capture-device MRLs (webcams, capture cards) to VLC via `.vlcarg` text files for live video backgrounds. The 2024.0 migration to GStreamer explicitly dropped `.vlcarg` support as a known regression, leaving no built-in webcam, capture-card, or NDI input feature.

### Text styling and themes / templates
- **Global and per-item themes:** Separate persistent global themes for Songs and Bible passages (plus a non-editable default black/white theme and sample themes), alongside per-song or per-schedule-item custom themes. Global options control whether individual item themes override the active global theme.
- **Typography:** Curated quick-select font list (default: Arial, Liberation Sans, Noto Sans, Oxygen, Roboto, Vegur, Roboto Mono, Ubuntu Mono) expandable to any system font; bold, italic, color, left/center/right alignment, separate styling for song translations, text outline thickness, configurable drop shadow (color, offset, radius, spread), and optional solid background highlight color behind lyric text.
- **Layout & auto-sizing:** 9-zone text anchor grid on canvas, configurable screen margins (`lyric.width.bound` / `lyric.height.bound`, default `0.9`), uniform font size across all slides of an item vs. per-slide auto-fit, maximum font size cap (default `1000`), maximum characters per line (default `30`–`35`), additional line spacing, and optional auto-capitalization of every line.
- **Backgrounds:** Solid color (with low-contrast warning against font color), static image, or looping video (with stretch-to-fit and hue adjustment; theme background and logo videos play muted as of 2027.0 Beta 1).

### Transitions and animations
- **Overlay fades:** Configurable fade-in/out durations (default `1000 ms`) for Logo (`F5`), Black (`F6`), and Clear text (`F7`), tunable in `quelea.properties` (`logo.fade.duration`, `black.fade.duration`, `clear.fade.duration`).
- **Slide-to-slide fade transitions:** Optional cross-fade between text slides, with configurable fade-in (`750 ms` default) and fade-out (`400 ms` default) durations via `quelea.properties`.
- **No keyframe/motion slide animations:** Complex element animations are only available indirectly when delegating slides to native PowerPoint or OpenOffice/LibreOffice.

### Audience output and multiple screens
- **Display routing:** Independent monitor assignment for Control Screen, Projector (Main) Screen, and Stage Screen (supports 2-monitor or 3-monitor setups), plus an option (`use.auto.extend=true`) to automatically route projection to a newly plugged-in display.
- **Custom Position output:** Pixel-exact `(X, Y, W, H)` window placement for single-monitor previewing, partial-screen mapping, or LED/aspect-ratio workarounds.
- **Output controls:** Instant toggle buttons and shortcuts for Logo (`F5`), Black (`F6`), Clear text while keeping background (`F7`), and Hide projection window completely (`F8`, optional toolbar `x` button).
- **Projector Test Patterns:** Built-in calibration test-pattern images under Tools → Test Patterns.
- **Picture-in-Picture mode [2027.0 Beta 1]:** Compact floating Quelea logo overlay when working in other desktop applications; hovering expands a live preview (which can be pinned open), with optional toggle to keep the main projection visible while Stage View stays active.

### Stage / confidence display
- **Dedicated Stage View output:** Assignable to a third display (or custom coordinates) tailored for worship leaders and musicians.
- **Stage content:** Displays current lyrics, chord charts (toggleable), and an optional clock (12-hour or 24-hour format; hideable since 2021.0), intentionally omitting notices, videos, and presentations to reduce clutter.
- **Stage styling & behavior:** Customizable font, text alignment, background color, lyric color, and chord color; options to disable lyric fading on Stage View, decouple Clear from main display (`clear.stageview.with.main`), and prevent blacking Stage View when Main is blacked (2024.0+).
- **Mobile Stage Mode:** Companion Android app (`org.quelea.stagemode`) and Mobile Lyrics chord mode (`/chords`, `/chordsv2`) allow tablets/phones on stage to function as wireless confidence monitors.

### Remote control and mobile apps
- **Built-in HTTP servers (LAN):** Three local servers enabled in Server Settings:
  - **Mobile Lyrics server** (default TCP port `1111`): Serves live lyrics, chords (`/chords`, `/chordsv2`), title, song translations, and Live Text to any web browser on the local Wi-Fi network, with per-user color customization (`jscolor`), QR code generator (via ZXing), and `Access-Control-Allow-Origin: *` CORS headers (2022.0+) for custom web overlays.
  - **Mobile Remote server** (default TCP port `1112`): Password-protected (IP-session login) web control UI and HTTP API exposing slide/item navigation, logo/black/clear toggles, video play/pause, audio recording toggle, schedule viewing/reordering/removal, song/Bible search and live adding, presentation/PDF/image-group slide previews, global theme switching with thumbnails (including video thumbnails in 2027.0 Beta 1), and chord transposition.
  - **Auto-Detect server** (default TCP port `50015`): Lightweight HTTP endpoint returning active Mobile Lyrics and Mobile Remote URLs so mobile apps can auto-discover Quelea on the LAN.
- **Companion mobile apps:**
  - **Quelea Mobile Remote** (Android on Google Play `org.quelea.mobileremote`, open source at `quelea-projection/quelea-android-remote`; iOS/iPadOS on Apple App Store by Arvid Nyström): Full remote control with schedule drawer, swipe navigation, Android volume-rocker slide/action controls, and keyboard shortcuts.
  - **Quelea Mobile Lyrics** (Android on Google Play `org.quelea.mobilelyrics`): Native lyrics/chords viewer; iOS/other devices use the browser interface.
  - **Quelea Stage Mode** (Android on Google Play `org.quelea.stagemode`): Stage-oriented mobile display and control app.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)
- **No native NDI, Syphon/Spout, SDI, or alpha-key output:** Quelea does not ship built-in NDI, Blackmagic DeckLink/SDI, or hardware key/fill output.
- **Community / indirect workflows:** Broadcast users integrate Quelea with OBS Studio or hardware switchers either by capturing the Custom Position / Projector output window, or by consuming the CORS-enabled Mobile Lyrics HTTP endpoints (`/lyrics`, `/title`) via custom browser-source pages or third-party middleware (e.g., community *Quelea2OBS* scripts discussed on the Quelea Discourse forum).

### Timers and messages
- **Countdown Timers:** Schedule items supporting fixed durations (`MM:SS`) or countdown-to-time-of-day (`##:##am/pm`, expanded in 2027.0 Beta 1), custom message templates with `#` placeholder (e.g., `Service begins in #`), custom themes, play/pause/stop controls, auto-start on Go Live, and reusable saved timers (`.cdt` files) in a dedicated Timer tab.
- **Scrolling Notices (`Ctrl+M`):** Banner messages overlaid at the top or bottom of the projection screen across any live item; configurable text, font, font size (default `50`), text color, bar background color, scroll speed, repeat count or infinite loop, and reusable saved notices. **[2027.0 Beta 1]:** Notices can be saved without going live immediately and are also rendered on the operator's Live preview pane.
- **Live Text (`Ctrl+Shift+L`):** Real-time typing window that pushes words/sentences on each space or punctuation mark exclusively to Mobile Lyrics clients (not the main projector) for live translation, hearing-assistance summaries, or band messaging.

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)
- **Planning Center Online (PCO):** Built-in OAuth2 integration (`org.quelea:planning-center:0.3.1` using PCO Services API v2, shortcut `Ctrl+Alt+P`) to import service plans, songs, and downloadable attachments into a configured folder.
- **Elvanto:** Built-in plan and song importer (`ElevantoImportDialog`, requires setting `elevanto.client.id` in `quelea.properties`; default client ID `91955`).
- **CCLI SongSelect:** Direct `.usr` import was removed in 2020.0 when SongSelect discontinued USR files; SongSelect lyrics/chords can still be imported via Plain Text / copy-paste or third-party formats, and Quelea tracks song CCLI numbers and church CCLI license numbers for on-screen display and CSV/PDF reporting.
- **Microsoft Translator:** Optional automatic song translation via `microsoft-translator-java-api`.
- **MIDI, DMX, OSC, Stream Deck, Companion:** No native MIDI, DMX lighting, OSC, or Elgato Stream Deck integration exists in upstream Quelea (community members occasionally bridge MIDI/DAWs like Ableton Live or Stream Deck buttons via external scripts calling the HTTP Remote Control API on port `1112`).

### Cloud, sync and collaboration
- **No built-in cloud backend or real-time sync:** All data (HSQLDB song database, themes, Bibles, `quelea.properties`, timers, notices) is stored locally under the user's `.quelea` home directory (`~/.quelea` on Linux/macOS, `C:\Users\<user>\.quelea` on Windows).
- **Manual sharing/sync:** Schedules (`.qsch`) can be shared with embedded media; settings and databases can be copied across machines or pointed to a shared/synced folder via OS symlinks, with the official documentation explicitly warning that only one instance may access the database at a time.

### Import / export and backup
- **Song & service importers (25 sources in `ImportMenu.java`):**
  1. EasySlides (`.xml`)
  2. EasyWorship (`Songs.MB` / `Songs.db`, via ParadoxDriver/SQLite, no external Paradox install required)
  3. Elvanto (API)
  4. EpicWorship songpack (`.epc`)
  5. FreeWorship
  6. MediaShout
  7. Mission Praise (`.rtf`)
  8. OpenLP (`.sqlite`)
  9. OpenLyrics (`.xml`, via `jopenlyrics`)
  10. OpenSong
  11. Planning Center Online (Services API v2)
  12. Plain Text (`.txt`)
  13. Presentation Manager (`.sng`)
  14. ProPresenter 4, 5, and 6 (`.pro4`, `.pro5`, `.pro6`)
  15. Quelea Song Pack (`.qsp`)
  16. ScreenMonkey
  17. SongBeamer (`.sng`)
  18. SongPro (`.sdb`, `.spdb`)
  19. Songs of Fellowship (SoF, up to SoF 6)
  20. Sunday Plus (`.ptf`)
  21. Survivor Songbook (`acetates.pdf`)
  22. The Source
  23. VideoPsalm (`.json`)
  24. Worship Him (`.mdb` via Jackcess)
  25. ZionWorx (`MainTable.dat` via TurboDB CSV converter — Windows only)
  - Importers support duplicate checking, selective song picking, ZIP archives (including Windows-encoded ZIPs), and automatic character-set detection (`juniversalchardet`).
- **Exporters (`ExportMenu.java`):**
  1. Quelea Song Pack (`.qsp`)
  2. OpenLyrics XML (`.xml`)
  3. PDF (individual songs, batch ZIP of schedule songs, or schedule order of service, with optional chords and translations via Apache FOP)
  4. Song List (`.csv`, including CCLI numbers)
- **Backup:** No built-in automated cloud/scheduled backup tool; backup consists of exporting `.qsp` song packs or copying the `.quelea` user directory.

### App, settings and languages
- **UI themes:** Light and Dark application themes, with a refreshed modern theme in 2027.0 Beta 1.
- **Preferences:** Categorized PreferencesFX dialog covering General (Interface, User, Theme, Schedule, Text options), Display, Stage View, Notices, Presentations, Bible, Server Settings, Recordings, Import/Export, and customizable keyboard shortcuts; power-user properties editable in `~/.quelea/quelea.properties`.
- **Default keyboard shortcuts:** `Space` (Go Live), `Enter` (Add to Schedule), `Delete` (Remove from Schedule), `Ctrl/Cmd+K` (Universal Search, 2027.0 Beta 1), `Ctrl+L` (Song Search), `Ctrl+D` (Focus Schedule), `Ctrl+B` (Focus Bible), `Ctrl+Alt+L` (Add and Go Live), `Ctrl+Shift+N` / `Ctrl+Alt+N` (New Song), `Ctrl+N`/`O`/`S`/`P` (New/Open/Save/Print Schedule), `Ctrl+M` (Notices), `Ctrl+T` (Options), `Ctrl+Shift+L` (Live Text), `Ctrl+Alt+P` (Planning Center), `F5` (Logo), `F6` (Black), `F7` (Clear / Spell Check in editor), `F8` (Hide projection), `Page Up`/`Page Down`/Arrows (Navigate slides), `+` (Next Bible verse live), `1`–`9`/`C`/`B`/`P`/`T` (Section jumps), `Shift+Click` (Quick Edit).
- **UI localization (25 language files in `Quelea/languages/`):** British English (`gb.lang`, master), US English (`us.lang`), Bulgarian (`bg`), Simplified Chinese (`chs`), Traditional Chinese (`cht`), Czech (`cs`), German (`de`), Spanish (`es`), Finnish (`fi`), French (`fr`), Hungarian (`hu`), Indonesian (`id`), Italian (`it`), Lithuanian (`lt`), Dutch (`nl`), Norwegian (`no`), Punjabi (`pj`), Polish (`pl`), Portuguese (`pt`), Brazilian Portuguese (`ptbr`), Russian (`ru`), Slovenian (`si`), Slovak (`sk`), Swedish (`sv`), and Swahili (`sw`).

### Licensing and pricing
- **Price:** $0 / completely free for personal and church use, with no paid Pro tier, watermark, seat limit, or subscription (confirmed 2 December 2026).
- **License:** GNU General Public License v3.0 or later (`GPL-3.0-or-later`, `Quelea/licenses/gplv3.txt`). Official manual licensed under CC-BY-SA 4.0.
- **Sponsorships (non-commercial):** Free Windows code signing provided by SignPath.io / SignPath Foundation; IntelliJ licenses from JetBrains; cross-browser testing account from BrowserStack.

---

## Tech stack

### Confirmed

- **Language & Runtime:** Java. Version **2024.0** targets Java 11 / OpenJFX 17; **2027.0 Beta 1** (`Quelea/build.gradle`) compiles with `sourceCompatibility = '25'` / `targetCompatibility = '25'` and bundles Azul Zulu FX JRE 25 (`zulu25.38.109-ca-fx-jre25.0.5.0.3` for Windows x64 and macOS x64 in `build.gradle`; `zulu25.28.85-ca-fx-jre25.0.0` for Linux x64/aarch64 in `snap/snapcraft.yaml` and `flatpak/org.quelea.Quelea.yml`). Built with Gradle (`9.9.1` in Snapcraft) and JUnit Jupiter 6.1.3 for tests.
- **UI Framework:** **OpenJFX / JavaFX** (`25.0.5.1` on master, `17` in 2024.0) using modules `javafx.base`, `javafx.controls`, `javafx.fxml`, `javafx.graphics`, `javafx.media`, `javafx.swing`, and `javafx.web`. Key UI libraries in `build.gradle`: `com.dlsc.preferencesfx:preferencesfx-core:11.19.0` (Options dialog) and `org.fxmisc.richtext:richtextfx:0.11.7` (song lyrics/chords editor).
- **Output Rendering Engine:** JavaFX scene graph (`DisplayStage` windows for Main Projection and Stage View) backed by JavaFX Prism hardware/software rendering (`-Dprism.dirtyopts=false` set in launchers). Vector SVG logos are rasterized at projector resolution using **Apache Batik** (`org.apache.xmlgraphics:batik-transcoder:1.20`). Web pages render via JavaFX `WebView`. `com.aparapi:aparapi:3.0.2` (OpenCL/GPU kernel library) is included in `build.gradle` for pixel/image processing kernels.
- **Video & Audio Playback:** **GStreamer 1.x** via `org.freedesktop.gstreamer:gst1-java-core:1.4.0`, `gst1-java-fx:0.9.0`, and JNA (`net.java.dev.jna:jna:5.19.1`), using `PlayBin` pipelines feeding decoded `BGRx`/`xRGB` frames through `AppSink` (`FXImageSink.java`, `VidDisplay.java`, `LatestFrameHandoff.java`) directly into a JavaFX `WritableImage` without extra pixel copies during playback. On Windows, the Inno Setup installer bundles and silently installs `gstreamer-1.0-msvc-x86_64-1.26.11.msi`; on Linux Snap, `gstreamer1.0-plugins-{base,good,bad,ugly}`, `gstreamer1.0-libav`, and `gstreamer1.0-gl` are staged. (Historical legacy: pre-2024.0 used VLCJ/VLC on Windows/Linux and Objective-C `AVFoundation` via `libAVPlayerJava.jnilib` on macOS; `osx/libAVPlayerJava.jnilib` is still copied by `grabNative` in `build.gradle` and `jflac-codec`/`jorbis` remain in dependencies.)
- **Audio Recording:** Java Sound API (`javax.sound.sampled.TargetDataLine`, `AudioSystem`, 44.1 kHz / 16-bit / stereo PCM WAV) in `RecordingsHandler.java`.
- **Document, Presentation & PDF Engines:**
  - **Apache PDFBox** (`3.0.8`) for displaying PDF schedule items and rendering print previews.
  - **Apache FOP** (`2.12`) with XSLT stylesheets (`songformat.xsl`, `scheduleformat.xsl`, `fopcfg.xml`) for exporting songs and schedules to PDF.
  - **Apache POI** (`6.0.0`, `poi`, `poi-ooxml`, `poi-scratchpad`) for built-in `.ppt`/`.pptx` rendering; **VBScript** (`WindowsPowerPointScripts`) on Windows, **AppleScript / `osascript`** (`MacPowerPointBackend`) on macOS, and **OpenOffice UNO** (`jurt`, `juh`, `unoil`, `bootstrap-connector` 4.1.2) for native slideshow control.
- **Database, ORM & Full-Text Search:**
  - **HSQLDB** (`org.hsqldb:hsqldb:2.7.4`) embedded relational database stored in `~/.quelea/database_new/database_new`, accessed via **Hibernate** (`5.6.15.Final`, `HibernateUtil.java`) with entities `Song`, `Theme`, and `TextShadow` and `SET FILES WRITE DELAY FALSE` for immediate commit durability.
  - **Apache Lucene** (`8.11.4`: `lucene-core`, `lucene-queryparser`, `lucene-analyzers-common`) using `MMapDirectory` and `ASCIIFoldingFilterFactory` (`SongSearchIndex`, `BibleSearchIndex`) for fast, diacritic-insensitive search.
  - **Importer database drivers:** `org.xerial:sqlite-jdbc:3.54.1.0` (OpenLP, EasyWorship 6+), `com.googlecode.paradoxdriver:paradoxdriver:1.6.3` (legacy EasyWorship `Songs.MB`), `com.healthmarketscience.jackcess:jackcess:5.0.4` (Worship Him `.mdb`), `com.github.berry120.jopenlyrics:jopenlyrics:2.0`, `com.github.albfernandez:juniversalchardet:2.5.2`, `com.google.code.gson:gson:2.15.0`, `json-simple`, and Jakarta JAXB (`4.0.5`/`4.0.9`).
- **Networking for Remotes & Integrations:**
  - Embedded JDK HTTP server (`com.sun.net.httpserver.HttpServer`) powering `MobileLyricsServer` (port `1111`), `RemoteControlServer` (port `1112`), and `AutoDetectServer` (port `50015`), with ZXing (`com.google.zxing:core`/`javase:3.5.4`) for QR code generation.
  - **Apache HttpClient** (`4.5.14`), custom `org.quelea:planning-center:0.3.1` (OAuth2 + Services API v2), and `com.memetix:microsoft-translator-java-api:0.6.2`.
  - Companion Android remote app (`quelea-android-remote`): native Java Android client communicating over HTTP against `RemoteControlServer` and `AutoDetectServer`.
- **Cloud Backend:** None. Quelea is fully local/offline except for optional user-triggered update checks (plain HTTP GET to `https://quelea-projection.github.io/changelog`), Planning Center/Elvanto imports, Microsoft Translator auto-translate, and web-page display.
- **Packaging, Distribution & Updater:**
  - **Windows:** `Launch4j` (`4.0.0`, generates `Quelea64.exe` with single-instance mutex `queleamutex`) packaged via **Inno Setup 7.1.1** (`quelea64.iss`, run under Wine on Ubuntu GitHub Actions runners) bundling Azul Zulu JRE and the GStreamer MSI, signed via **SignPath.io**.
  - **macOS:** **libGDX Packr** (`packr.json` / `packr.jar`) creating `Quelea.app` bundled with Azul Zulu JRE (`x64`) and zipped as `quelea-<ver>-mac.zip` with `NSAppleEventsUsageDescription` injected into `Info.plist`.
  - **Linux:** **Snap** (`snap/snapcraft.yaml`, `core26`, strict confinement, `amd64`), **Flatpak** (`flatpak/org.quelea.Quelea.yml`, `org.freedesktop.Platform` 24.08, `x86_64` and `aarch64`, published on Flathub as `org.quelea.Quelea`), and standalone tarball (`java-app.tar.gz`).
  - **Cross-platform:** **IzPack** (`5.2.7`, `izpack/config.xml`) generating `quelea-<ver>-crossplatform-install.jar`.
  - **Updater:** Passive version check only (`UpdateChecker.java` + `VersionChecker.java` scraping `Latest version:` from `https://quelea-projection.github.io/changelog` with a 5-second timeout) that prompts to open the download URL in the system browser; no automatic in-app binary updater (Linux users receive updates via Snap/Flathub).
- **OS & Hardware Requirements:** Official minimum recommendations from `Installation_Instructions.md`: Windows (64-bit x64 for native installer), macOS (x64 bundle; runs on Apple Silicon via Rosetta 2), or Linux (x86_64 Snap/Flatpak, aarch64 Flatpak, or any OS with Java + OpenJFX via cross-platform JAR); at least 4 GB RAM, 5 GB free disk space, SSD recommended, dual display outputs (triple display outputs for hardware Stage View). macOS users require GStreamer installed at `/Library/Frameworks/GStreamer.framework/Libraries/` (or configured via `-Dgstreamer.path`) for video playback.

### Inferred

- **macOS Apple Silicon execution:** `build.gradle` downloads `zulu25.38.109-ca-fx-jre25.0.5.0.3-macosx_x64.zip` and `packr.json` builds a single `mac.zip` artifact, so Apple Silicon Macs running the official `.app` bundle rely on Rosetta 2 translation rather than a native `arm64` macOS bundle (unlike the Flatpak manifest, which explicitly fetches both `x86_64` and `aarch64` Linux JREs).
- **Remote protocol architecture:** Because `RemoteControlServer` and `MobileLyricsServer` are built strictly on `com.sun.net.httpserver.HttpServer` with no WebSocket server library in `build.gradle`, live updates to browser and mobile clients rely on HTTP polling ("continuous refresh requests" in `Remote_Control_Information.md`).
- **Privacy / telemetry posture:** `SIGNING_POLICY.md` commits that Quelea does not transfer data to networked systems unless requested by the user; although a `phonehome` property key exists in `QueleaPropertyKeys.java`, normal operation has no analytics or cloud telemetry backend.

---

## Sources

- https://quelea.org/
- https://quelea.org/contributors
- https://github.com/quelea-projection/Quelea
- https://github.com/quelea-projection/Quelea/releases
- https://github.com/quelea-projection/Quelea/blob/master/README.md
- https://github.com/quelea-projection/Quelea/blob/master/SIGNING_POLICY.md
- https://github.com/quelea-projection/Quelea/blob/master/.github/workflows/build.yml
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/build.gradle
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/gradle.properties
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/quelea.properties
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/quelea64.iss
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/packr.json
- https://github.com/quelea-projection/Quelea/blob/master/snap/snapcraft.yaml
- https://github.com/quelea-projection/Quelea/blob/master/flatpak/org.quelea.Quelea.yml
- https://github.com/quelea-projection/Quelea/tree/master/Quelea/changelogs
- https://github.com/quelea-projection/Quelea/tree/master/Quelea/languages
- https://github.com/quelea-projection/Quelea/tree/master/Quelea/bibles
- https://github.com/quelea-projection/Quelea/tree/master/Quelea/dictionaries
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/services/utils/QueleaProperties.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/services/utils/FileFilters.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/services/utils/Utils.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/services/utils/UpdateChecker.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/services/utils/VersionChecker.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/server/RemoteControlServer.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/server/MobileLyricsServer.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/server/AutoDetectServer.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/data/db/HibernateUtil.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/data/db/SongManager.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/data/logo/LogoSettings.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/windows/video/FXImageSink.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/windows/video/VidDisplay.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/windows/main/menus/ImportMenu.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/windows/main/menus/ExportMenu.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/windows/main/actionhandlers/RecordingsHandler.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/windows/presentation/powerpoint/WindowsPowerPointBackend.java
- https://github.com/quelea-projection/Quelea/blob/master/Quelea/src/main/java/org/quelea/windows/presentation/powerpoint/MacPowerPointBackend.java
- https://quelea-projection.github.io/docs/
- https://quelea-projection.github.io/changelog.html
- https://github.com/quelea-projection/quelea-android-remote
- https://github.com/quelea-projection/planning-center-java-api
- https://github.com/quelea-projection/libAVPlayerJava
- https://snapcraft.io/quelea
- https://flathub.org/en/apps/org.quelea.Quelea
- https://sourceforge.net/projects/quelea/
- https://quelea.discourse.group/
