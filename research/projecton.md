# ProjectOn

ProjectOn is a free, open-source multimedia projection program for building and running church services. It stores songs and hymns, Bible passages, custom text slides, images, videos and web pages, arranges them into an order of service, and shows them on a second screen, with a browser-based remote control and stage view served from the same computer. It is written by a single developer, Jeremy Wilson (GitHub handle `pastorjeremywilson`, SourceForge user `jwilson98`, installer publisher string "Wilson's Widgets"). No country is stated in any source read. It is licensed GPL, version 3 or later, and is free of charge with no paid tier. It is distributed as a Windows installer, and the README and help state Windows only. The source contains some Linux code paths, but none are documented. The first public release was v.1.3.0 on 25 August 2024; the SourceForge project was registered the same day (2024-08-25). The current version is v.1.11.2, released 9 September 2026. Research date: 3 December 2026. Sources: the SourceForge project, wiki, files and support pages, the GitHub repository (README, 30 releases, tags, commit lists, source files, help pages and build scripts), all listed under Sources. No independent reviews, forum threads, app store listings or press were found. Google and Reddit could not be queried.

## Development history

The project has a short history (about 27 months from first public release to the research date). The developer's own release notes are the main source. Dates are the GitHub release dates; a few tags differ by a day because of time zones (noted below).

| When | Version | What landed |
|---|---|---|
| 2024-08-25 | 1.3.0 ("First External Release") | First release made available to the public. No further notes. Commit b311471. Not present in the SourceForge files list. The year in the GitHub listing was inferred; it matches the SourceForge registration date. |
| 2024-08-27 | 1.3.1 | Extra space in the Bible chapter in preview and live panes fixed; minor appearance changes. Not in the SourceForge files list. |
| 2024-08-27 | 1.3.2 | The program now fully closes when updating; the update download moved to the temp folder. Shares a commit (e6ec573) with 1.3.1. |
| 2024-09-04 | 1.3.3 | Leading and trailing blank lines stripped from song lyrics; no stray blank lines when saving a song; videos show in the Live panel preview while playing. |
| 2024-09-24 | 1.4.0 | Separate global fonts for song slides and Bible slides; "Shade Behind Text" option (translucent box behind text); font preview in the toolbar font dropdowns; dropdowns close on outside click; backup of all data to a zip file (File menu). |
| 2024-10-11 | 1.4.1 | Critical crash on CCLI SongSelect import fixed. |
| 2024-11-12 | 1.5.0 | Audio file playback with custom slides; custom slides can be split into several slides with optional auto-play; a background fix; word display improvements. |
| 2025-01-03 | 1.5.2 | Reverted from PyQt6 to PyQt5 because audio and video broke; text editor fixes; context menu theming; web remote auto-scroll fixes. (No 1.5.1 release exists on GitHub or SourceForge.) |
| 2025-01-08 | 1.5.3 | Chorus tag bug on songs fixed; displayed lyrics and custom slide text respect empty lines. |
| 2025-01-14 | 1.5.4 | Lyrics bug when reloading the web remote page. |
| 2025-01-21 | 1.5.5 | Minor release: bug fixes and better text handling in the edit window. |
| 2025-01-23 | 1.5.6 | Song tags created without numbers showed empty text; fixed. |
| 2025-03-05 | 1.5.7 | Custom font in custom slides fixed; song search now includes lyrics; custom slides split only at blank lines; CCLI import login button bug fixed. |
| 2025-03-25 | 1.6.0 | Countdown timer setting that shows "Service is starting in..." on the main display; settings window and font widget reorganised; faster font and settings loading. |
| 2025-04-03 | 1.6.1 | Selecting formatted text misreported formatting; song and custom slide list did not return to the selected item after editing. |
| 2025-05-17 | 1.7.0 | "Important fixes as well as some design changes"; details left to the README. |
| 2025-06-05 | 1.7.1 | Print song lyrics from the editor; better order-of-service printing; song list updates after add, delete and search; custom slide icons follow global backgrounds; font combo boxes switched to Qt's native `QFontComboBox`. |
| 2025-09-26 | 1.8.0 | Bible books without chapters no longer added as `custom_scripture`; passages with verse numbers over two digits now send to preview; order-of-service items update after an edit; audio attached to custom slides is imported into the database; UI updates. |
| 2025-10-09 | 1.8.1 | Saving and loading of edited Bible verses fixed. |
| 2025-10-14 | 1.8.2 | SongSelect login no longer works inside the built-in browser, so import now uses already-downloaded SongSelect lyrics files; song data missing after an OpenLyrics import fixed. |
| 2025-12-05 | 1.8.3 | Crash on AMD graphics when rendering web pages fixed; new "Force Software Rendering" checkbox (Settings > Screen Settings > Rendering); web page console messages viewable (Tools > View Web Page Messages). |
| 2026-01-22 | 1.9.1 | Main display can be mirrored to the stage display (Settings > Screen Settings); adding a single-verse Bible passage to a service fixed; minor UI changes. (Tag dated Jan 21.) There is no 1.9.0 release. |
| 2026-04-09 | 1.9.2 | Crash when deleting from the media library fixed; better image delivery to the stage view; FPS option for the preview widget and stage view; faster video from web pages; reload button for web pages; "Slide # of #" on the stage view. |
| 2026-05-11 | 1.10.0 | Redesigned song and custom slide editor; help screens updated; more accurate slide text positioning; faster web remote; more reliable song imports; Tools menu gains "Move Data Folder" and "Select Existing Data Folder"; data storage reworked per slide type; GUI and under-the-hood fixes. |
| 2026-06-03 | 1.10.1 | Black screen and logo screen buttons fixed. |
| 2026-06-03 | 1.10.2 | Black/logo buttons fixed again; titles of new custom slides were not saving. |
| 2026-06-03 (tag Jun 4) | 1.10.3 | Three 1.10.0 bugs fixed: black/logo buttons, the slide editor keeping data across new slides, new custom slide titles not saving. |
| 2026-07-14 | 1.11.0 | Media items can be sorted into folders; background stretch/fit/fill modes; bold font option; combined progress and seek bar for video and audio; other fixes. |
| 2026-09-08 | 1.11.1 | Seven fixes: long parse time when sending songs and Bible verses to preview; the "Countdown to service" bar not attached to the main display; a custom slide with no words not sent to preview; the media player not stopping on slide change; occasional scripture parsing problems across chapters; display not positioning correctly on dual-monitor setups; rare crash on exporting songs. |
| 2026-09-09 | 1.11.2 | Fixes a last-minute bug where songs and scripture readings were parsed and displayed wrongly in the preview. Current release. |

Patterns:

- Cadence: 30 GitHub releases over about 25 months (Aug 2024 to Sep 2026), a little more than one a month on average. Releases cluster: six in the first two months (1.3.0 to 1.4.1), a burst of seven between Jan and Mar 2025 (1.5.2 to 1.6.0), a gap from June to September 2025, and a gap from late January to April 2026. Several releases land within a day or two of each other (1.3.1 and 1.3.2; 1.10.1, 1.10.2 and 1.10.3; 1.11.1 and 1.11.2), usually to correct a bug from the previous one.
- Version scheme: 1.MINOR.PATCH. The sources never show a 1.0 to 1.2 public release; those numbers were presumably internal. The first public tag is 1.3.0.
- Channels: there is a `development` branch next to `master`. The program's own update dialog shows release notes from GitHub release events and also lists unreleased commits from the `development` branch under "IN DEVELOPMENT". There is no separate beta download channel. An early tag name, `v.1.2.8.23rc`, shows a release-candidate naming style in the SourceForge repository.
- Direction: song and Bible handling and import first (OpenLP, SongSelect, OpenLyrics, ChordPro), then fonts and backgrounds, then audio and video, then the web remote and stage view, then editor, library folders and data folder management in 2026. The `ToDo` file lists "video backgrounds" under future releases.
- Recurring fixes: parsing and layout of lyrics and scripture (blank lines, tags, verse numbers, chapter spans); the web remote; video and audio playback (the PyQt6 to PyQt5 reversal); display placement on multi-monitor setups; and crashes on specific hardware (AMD graphics) or on import.
- Platform: the README and wiki say Windows only throughout. The 1.8.2 note records that SongSelect's login (a Cloudflare check) stopped working in the built-in browser.
- Ownership: one developer throughout. All visible GitHub commits are by `pastorjeremywilson`. The README thanks the developer's wife for dealing with crashes and updates. No company, sponsor, subscription or pricing change appears.
- Hosting: the SourceForge Git repository is stale. Its code browser shows tag v.1.3.3 (commit afef1e, 4 Sep 2024) while SourceForge Files lists releases up to 1.11.2. GitHub (385 commits on `master`) is the live repository, and each GitHub release links to SourceForge installers. The GitHub status badge reads "active".
- Pull requests: merge commits for PRs #40 to #43 appear in the May to June 2026 history, apparently the developer merging his own feature branches. The GitHub issue list shows no issues, and the SourceForge ticket tracker has no open tickets.
- Adoption signals: GitHub shows 0 stars, 0 forks and 1 watcher. SourceForge shows 53 downloads in the week of the snapshot, with small all-time counts per old release (for example 28 for 1.7.1, 16 for 1.8.3). There are no SourceForge reviews.

## Features (current version)

All features below are in the single free build (1.11.2). There are no paid tiers.

### Service planning / playlist

- Four areas on the main screen: Order of Service, Media Storage (the media library), Preview Panel and Live Panel.
- The Order of Service is built by dragging items from the library, by double-clicking them, or with the add-to-service button; items are reordered by drag or with arrow buttons.
- Save, open, new service; "Open Recent Service" (the code keeps the last five). Services are JSON `.pro` files.
- "Save Fixed Service" writes a `.proj` file that embeds base64 PNG thumbnails and does not reflect later edits to the library.
- Print the order of service (Ctrl-P).
- Service countdown (since 1.6.0): off by default; when on, a bar on the main display counts down to the service start, labelled "Service is starting in...". Options: font and size, top or bottom of the display, start time and the time the countdown begins (defaults 10:00 start, 9:55 display), bar background colour and text colour.
- "Send to Live" bypasses the service for a one-off slide (media library button).

### Songs and lyrics

- Song record fields: title, author, copyright, CCLI number, lyrics, verse order, footer, and per-song font, colour, background and shadow/outline/shade overrides.
- Lyrics are stored as tagged blocks: Verse, Chorus, Bridge, Pre-Chorus, Tag, Ending, each with a number (for example `[V1]`, `[C1]`). The editor adds blocks with "Add Lyrics", edits a block by double-click, and offers bold, italic and underline formatting. A known issue on the SourceForge wiki says that bolding one word in a song or custom slide shows the whole line in bold on the display.
- Song Order: the playing sequence is set by drag and drop (stored as a string like "v1 c1 v2"); a segment can be deleted from the order.
- "Edit All Lyrics" mode edits the whole song as one text block with tags inserted by hand.
- Long segments that do not fit the slide are split in half automatically (measured by rendering).
- Footer: songs show title, composer, copyright and CCLI number by default; "Use Footer for this song" can be turned off per song. Footers are not available on custom slides.
- Song search covers titles and, since 1.5.7, lyrics.
- Songs can be placed in folders in the library (since 1.11.0).
- Print song lyrics from the editor (since 1.7.1).
- Verse/chorus tagging and ordering is listed as a headline feature on SourceForge.

### Chords and music

- No chord display or chord editing. ChordPro files can be imported (see Import/export), but the importer takes titles, authors, CCLI number, copyright and section tags; chords are not presented as a feature.
- No transposition, no setlist key tools.

### Bible/Scripture

- Import any Bible in Zefania XML format (Tools > Import XML Bible). The help page spells this "Zephaniah XML". One Bible, KJV (`KJV.xml`), is bundled in the default data.
- A default Bible is chosen in settings; passages are looked up from an "Enter Passage" box with a reference parser covering 66 books and abbreviations.
- Verses are packed onto slides by measuring their rendered height. Passages can span chapters (fixed in 1.11.1).
- Another version can be shown by pasting its text into the lower box; the pasted text must include verse numbers.
- Global Bible font and Bible background are separate from the song ones (since 1.4.0).
- Edited Bible verses can be saved and reloaded (1.8.1).
- Bible passages are added to the order of service like any other item.

### Slides and presentations (PowerPoint/PDF/Keynote)

- No PowerPoint, PDF or Keynote import or display is mentioned in any source.
- Custom slides: a title and free text; a blank line splits text into separate slides when "Split Slides" is used.
- Custom slide options: override the default background and font (face, size, colour, shadow, outline, background colour); attach an audio file that plays when the slide shows, with a Loop option; "Auto-Play Slide Text" with "Secs. Between Slides" to advance split slides automatically.
- The program can be driven by a PowerPoint-style clicker: the remote's previous/next buttons act as Up/Down (the code maps keys 16777239/16777238 to next/previous, 46 to blank and 16777268 to play).

### Media (images, video, audio, backgrounds)

- Library tabs: Song Lyrics, Bible Verses, Custom Slides, Images, Videos, Web Slides.
- Images: shown full-screen on the display; resize mode Fill (default, crops), Fit (letterbox) or Stretch (distorts) (since 1.11.0). Accepted background/thumbnail extensions: jpg, png, svg, bmp. The help recommends 1920x1080 images.
- Videos: played in the live display; the Live panel has a seek slider, play/pause, stop and go-to-start, with an H:MM:SS time label; since 1.11.0 a combined progress and seek bar covers video and audio. Playback stops when the slide changes (1.11.1). Preview shows the video while it plays (1.3.3). Video thumbnails come from same-named `.jpg` snapshots.
- Audio: attached to custom slides only, with a loop option; stored in the database as a blob.
- Backgrounds: five bundled PNGs (Blue Wave, Cross Cloud, Gold Arcs, Green Clouds, Pastel Blobs); any image can be imported as a background. Global song background and global Bible background are chosen from toolbar dropdowns. Video backgrounds are listed as a future item in `ToDo`.
- Logo screen: a custom image shown when nothing else is on screen (Ctrl-L).
- Web slides: a title and URL, rendered in an embedded Chromium view with transparent background, JavaScript, local storage and WebGL enabled. A reload button, a frame-rate option for preview and stage, and a "View Web Page Messages" console viewer are provided.
- Media items (songs, custom slides, images, web slides, videos) can be sorted into folders (1.11.0). Search boxes have a clear button.

### Live input (cameras, NDI, capture)

- None found. Web slides and local files are the only inputs.

### Text styling and themes/templates

- Any font installed on the computer; font face and size set globally for songs (default Arial, 60) and Bible (default Arial, 75), plus a stage text size (default 60).
- Colour: white, black, hex or `rgb()` values; a custom colour picker.
- Shadow: on/off, greyness slider, offset in pixels (default 3).
- Outline: on/off, greyness slider, width in pixels (default 2).
- "Shade Behind Text": a translucent box behind text (default opacity 75).
- Bold option added to fonts in 1.11.0; font preview in toolbar dropdowns.
- Per-song and per-custom-slide overrides of the global style ("override global").
- App theme: Light (default) or Dark, applied through Qt style sheets (`projecton-light.qss`, `projecton-dark.qss`).
- No template or theme-pack system beyond global fonts and backgrounds.

### Transitions and animations

- None documented. The display switches slides directly. A Qt blur effect class is imported in the widgets module, but no transition feature is described.

### Audience output and multiple screens

- Output goes to a frameless display window on a chosen monitor. By default it is the secondary monitor; with one monitor the display is hidden by default (Show/Hide Display, Ctrl-D, shows the desktop).
- The output monitor is chosen in Settings > Screen Settings with "Set as display screen" (saved per computer in `localConfig.json`).
- Blank screen (all black, Ctrl-B) and logo screen (Ctrl-L).
- Rendering: a "Force Software Rendering" checkbox for AMD Radeon crashes (since 1.8.3).
- Preview Update: an FPS setting for the preview and stage view when a web page or video is showing (default 10).
- Window fonts drop from 12 pt to 10 pt on primary screens narrower than 1920 px.

### Stage/confidence display

- A stage view page at `/stage` shows the current slide as text on a black background (white bold Arial, centred in the left 80% of the screen), with a right-hand column holding a 24-hour clock and a slide number ("Slide # of #" since 1.9.2). Text starts at 120 px and shrinks in 6 px steps until it fits.
- Two modes: text only (more responsive on slow Wi-Fi or old computers) or mirroring the projector output as a JPEG (quality 70) drawn on a canvas.
- No separate stage layouts, timers or messages.

### Remote control and mobile apps

- A built-in web server (Flask) starts with the program on port 15171 and is reachable from any browser on the same network. Pages: `/remote` (computer), `/mremote` (mobile-friendly, 96 px touch buttons) and `/stage`. The addresses are shown in Help > About.
- Remote controls: previous item, previous slide, next slide, next item, black screen toggle and logo screen toggle. Two lists show the order of service and the current item's slides; clicking either sends it live. The current item and slide are highlighted.
- "Block Remote Inputs" (Tools menu) disables remote control.
- No authentication on the web pages. There is no native mobile app.
- Remote pages and the stage view load Socket.IO from `cdnjs.cloudflare.com`, so the browser needs internet access.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)

- None found. No NDI, alpha key, OBS or SDI output. The only streaming-related data is the JPEG mirror sent to the stage view.

### Timers and messages

- The service countdown bar (see above) is the only timer. No on-screen messages or alerts to the audience.

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)

- CCLI SongSelect: the built-in browser login no longer works (SongSelect's Cloudflare check; stated in 1.8.2 and the help page). Import now takes a SongSelect lyrics `.txt` file downloaded in a normal browser ("Import SongSelect Lyrics File"). The code also holds a legacy path for logging in and fetching songs, with credentials saved in `ccli_data.dat`.
- CCLI licence number is entered in settings and printed in footers.
- GitHub: the update check and release-notes dialog use the GitHub API.
- No Planning Center, MIDI, DMX or Stream Deck support was found.

### Cloud, sync and collaboration

- None. The data folder (default `%APPDATA%\ProjectOn`) can be moved or pointed at an existing folder (Tools > Move Data Folder / Select Existing Data Folder, since 1.10.0), which allows a shared or cloud-synced folder; per-computer settings stay in `localConfig.json`. There is no built-in sync, accounts or collaboration.

### Import/export and backup

- Song import: OpenLP (reads the `songs.sqlite` file from `%appdata%\openlp\data\songs\` or a portable install), CCLI SongSelect lyrics `.txt`, ChordPro (`*.txt *.crd *.chopro *.pro`) and OpenLyrics (`*.xml`), as a single file or a whole folder. ChordPro needs a `{title: ...}` line and OpenLyrics needs `<titles><title>`; ChordPro has no verse order so it must be set after import. Duplicate titles prompt for a rename.
- Export: songs to OpenLyrics XML (one file per song, namespace `http://openlyrics.info/namespace/2009/song`, version 0.9).
- Bible import: Zefania XML.
- Backup: File > Backup saves all data to a zip file and restores from one; the program also backs up the database before schema migrations.
- Services are saved as JSON.

### App, settings and languages

- Settings tabs: CCLI licence, display and screen settings (display screen, stage display mode, rendering, preview FPS), global font settings, global background settings, service countdown. Save applies, Cancel discards.
- Keyboard shortcuts: Space = send to Live; Down/Up = next/previous slide (moving to the next or previous item at the ends); Right/Left = next/previous item; Ctrl-S save; Ctrl-O open; Ctrl-N new; Ctrl-P print; Ctrl-D show/hide display; Ctrl-B blank; Ctrl-L logo; Ctrl-Alt-S settings; F1 help; Ctrl-A about.
- Built-in help (F1) with topic pages (introduction, main screen, menu bar, editing, media box, import, remote, settings, file locations). A video tutorial (YouTube id `hUmMZhuyVJ8`) is linked; the help calls it outdated.
- Startup update check against GitHub releases, with a "skip update" option; accepting downloads the installer and runs it.
- Data location: `%APPDATA%\ProjectOn` holding `backgrounds/`, `bibles/`, `images/`, `videos/`, `projecton.db` and `settings.json`; `error.log` records errors.
- Interface language: English only; no localisation was found.

### Licensing and pricing

- GPL, version 3 or later. Free, no accounts, no subscriptions, no donation or paid tiers found. Source on GitHub and SourceForge. Installer: "Setup Projecton v.1.11.2", published by "Wilson's Widgets".

## Tech stack

### Confirmed

- Language: Python (README: "written primarily in Python"). A logged PyInstaller run (`compile_config_and_installers/compile.txt`) used Python 3.11.6 on Windows 10.
- UI framework: PyQt5 (Qt 5). Evidence: imports of `PyQt5.QtCore`, `QtGui`, `QtWidgets`, `QtMultimedia`, `QtMultimediaWidgets`, `QtWebEngineWidgets`, `QtWebEngineCore` and `QtPrintSupport`, plus `from PyQt5 import sip`. Release 1.5.2 notes that the project reverted to PyQt5 from PyQt6 to fix audio and video; a 2024 commit also reads "Switched from Qt6 to Qt5".
- Output rendering: the display is a `DisplayWidget` (a `QStackedWidget`) with pages for text/image slides (`LyricDisplayWidget`), a black screen, a logo `QLabel`, a `QWebEngineView` for web slides and a `QVideoWidget` for video. A `FontSample.paintEvent` draws text with `QPainterPath.addText`, `fillPath` and `drawPath`, giving fill, shadow and outline; the slide renderer likely uses the same approach (not confirmed).
- Video and audio: `QMediaPlayer` with `QMediaContent` and `QVideoWidget` / `QGraphicsVideoItem`. On Windows the code sets `QT_MULTIMEDIA_PREFERRED_PLUGINS=windowsmediafoundation`. Custom slide audio blobs are written to a temp file and played.
- Web slides: Qt WebEngine (Chromium). The code sets `QTWEBENGINE_DISABLE_SANDBOX=1` and Chromium GPU flags in `QTWEBENGINE_CHROMIUM_FLAGS`.
- Database and storage: SQLite file `projecton.db` with tables `songs`, `customSlides`, `imageThumbnails`, `backgroundThumbnails`, `web`, `audio` and (schema version 2, `PRAGMA user_version`) `videos`; BLOB columns hold thumbnails and audio. Settings are `settings.json` and per-computer `localConfig.json`; service files are JSON (`.pro`, `.proj`). Source file `dataHandling/databaseFunctions.py` builds many SQL statements by string concatenation.
- Bible format: Zefania XML parsed with `xml.etree.ElementTree` (`bname`, `cnumber`, `vnumber` attributes); a 66-book reference parser in `dataHandling/parsers.py`.
- Remote networking: Flask with Flask-SocketIO (threading async mode) on the Werkzeug development server, port 15171, bound to the LAN IP found through a UDP socket connect. Routes `/`, `/remote`, `/mremote`, `/stage`. Socket.IO events `update_stage`, `update_display` and `change_current_slide`. Client pages `web_remote.html`, `mobile_web_remote.html`, `stage_view.html` load Socket.IO from cdnjs.
- Other libraries: `requests` (update check, server self-check), `cryptography` (Fernet, for SongSelect credentials), Qt print support for printing. The README also credits Ghostscript for printing; the Ghostscript folder appeared in the SourceForge repository's root listing.
- Cloud backend: none beyond the GitHub API (`api.github.com/repos/pastorjeremywilson/ProjectOn/releases`, `/events`, `/commits`) used for updates and release notes.
- Packaging: PyInstaller 6.3.0 (`pyinstaller-projecton.bat`: `--noconfirm --clean --noconsole --hidden-import=PyQt5.sip --exclude-module PyQt5.QtQuick`) and Inno Setup (`projecton.iss`, LZMA solid compression, `.pro` file association, copies default data to `{userappdata}\ProjectOn\data` only if missing).
- Updater: on startup the program fetches the GitHub releases list, compares tag numbers, and on acceptance downloads the first asset to the temp folder, launches it and exits.
- OS requirements: Windows (README, wiki and help). Code paths for Linux data directories (`~/.config/Projecton`, `~/.config/ProjectOn`) exist, but no Linux or macOS build is offered. No minimum Windows version is documented.
- Repository layout: `src/` with `core/`, `dataHandling/`, `guiElements/`, `importExport/`, `resources/`, `tests/` (`tests.py`); `compile_config_and_installers/`; `README.md`/`README.html`. There is no `requirements.txt`, `pyproject.toml` or `setup.py` (the `requirements.txt` URL returns 404).
- Version string in code: `v.1.11.2` in `core/projectOn.py`.

### Inferred

- Python version: the current code uses same-type quotes inside f-strings, which requires Python 3.12 or later, so recent builds probably use a newer Python than the 3.11.6 in the old build log.
- Printing: the code appears to use `QPrinter` rather than Ghostscript, so the README credit may be a leftover (the print dialog code was not fully read).
- The embedded Chromium is Qt WebEngine for Qt 5 (Chromium 83 to 87 era). The SongSelect importer sends a Chrome 141 user agent string.
- Hardware targets: the AMD Radeon rendering fix and the "slow Wi-Fi or old computers" text-only stage mode suggest the author expects modest church PCs.
- Flask's dev server with no authentication means anyone on the network can use the remote.
- The SourceForge Git mirror is not kept in sync; GitHub is the working repository.

## Sources

- https://sourceforge.net/projects/projecton/
- https://sourceforge.net/p/projecton/profile
- https://sourceforge.net/p/projecton/wiki/
- https://sourceforge.net/p/projecton/wiki/browse_pages/
- https://sourceforge.net/p/projecton/code/
- https://sourceforge.net/projects/projecton/files/
- https://sourceforge.net/projects/projecton/reviews/
- https://sourceforge.net/projects/projecton/support
- https://sourceforge.net/p/projecton/tickets/
- https://sourceforge.net/p/projecton/news/
- https://projecton.sourceforge.io (redirects to the SourceForge project page)
- https://github.com/pastorjeremywilson/ProjectOn
- https://github.com/pastorjeremywilson/ProjectOn/releases (pages 1 to 3)
- https://github.com/pastorjeremywilson/ProjectOn/tags
- https://github.com/pastorjeremywilson/ProjectOn/commits/master
- https://github.com/pastorjeremywilson/ProjectOn/commits/development
- https://github.com/pastorjeremywilson/ProjectOn/issues?q=is%3Aissue
- https://github.com/pastorjeremywilson/ProjectOn/tree/master/src (and its subfolders core, dataHandling, guiElements, importExport, resources, tests)
- https://github.com/pastorjeremywilson/ProjectOn/tree/master/src/resources/defaults (and data, backgrounds, bibles)
- https://github.com/pastorjeremywilson/ProjectOn/tree/master/compile_config_and_installers
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/README.md
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/compile_config_and_installers/compile.txt
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/compile_config_and_installers/pyinstaller-projecton.bat
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/compile_config_and_installers/projecton.iss
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/__main__.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/ToDo
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/core/projectOn.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/core/webRemote.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/core/runnables.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/dataHandling/databaseFunctions.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/dataHandling/declarations.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/dataHandling/getScripture.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/dataHandling/parsers.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/dataHandling/getGithubEvents.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/importExport/importers.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/importExport/openlpImport.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/importExport/openlyricsExport.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/importExport/songselectImport.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/guiElements/gui.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/guiElements/widgets/liveWidget.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/guiElements/widgets/widgets.py
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/resources/stage_view.html
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/resources/web_remote.html
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/resources/mobile_web_remote.html
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/resources/help/intro.html
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/resources/help/main_screen.html
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/resources/help/menu_bar.html
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/resources/help/edit.html
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/resources/help/media_box.html
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/resources/help/import.html
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/resources/help/remote.html
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/resources/help/settings.html
- https://raw.githubusercontent.com/pastorjeremywilson/ProjectOn/master/src/resources/help/file_locations.html
- Attempted but not usable: https://www.reddit.com/search/?q=ProjectOn%20church%20projection (refused), a Google search page (returned no results).
