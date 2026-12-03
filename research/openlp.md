# OpenLP

OpenLP ("Open Lyrics Projection") is free, open-source worship presentation software for displaying songs, Bible verses, custom slides, images, video, audio and presentations during a church service. It is made by a volunteer team that signs as "OpenLP Developers"; there is no company behind it, and the sources I read name no legal entity or country. The project was started by Tim Ebenezer in 2004 and has been led since 2006 by Raoul Snyman, and later by a wider team. It is licensed under the GNU GPL (GPL-3.0-or-later in the current `pyproject.toml`), costs nothing, has no paid tier, and is funded by developers' own money plus donations. Platforms: Windows 10 and later, macOS, Linux and FreeBSD. The first public release was 0.1 on 28 February 2004 (the original Delphi-era 0.x and openlp.org 1.x lines were Windows-only; the cross-platform Python/Qt rewrite began as the 1.9.x alphas in 2010). The current stable release is **3.1.7 "Pondering Perez"** (tagged 2025-02-13, announced 2025-02-16). The 4.0 line (Qt 6, no VLC) has two alpha tags, **4.0a1 and 4.0a2, both dated 2026-08-20** on GitLab; at the time of research the openlp.org download button still offered 3.1.7. *Researched on 2026-12-03 from openlp.org, manual.openlp.org, the GitLab repositories under gitlab.com/openlp (source tree, tags, releases, CHANGELOG.rst, pyproject.toml), the OpenLP forum, Wikipedia and search results; the iOS App Store page and Google Play pages could not be fetched directly.*

## Development history

Dates come from GitLab tag commit dates, GitLab release entries and blog posts; where they differ the blog or release date is noted.

| When | Version | What landed |
|---|---|---|
| Feb 2004 | 0.1 | First release by Tim Ebenezer (registered on SourceForge Feb 2004); bare basics. 0.4 (16 Mar 2004) added multi-monitor support; 0.5 (18 Mar 2004) entered beta; 0.994 (11 Oct 2004) was the last 0.x. |
| Oct 2005 – 1 Feb 2008 | openlp.org 1.0 | Rewrite after Raoul Snyman joined mid-2004; renamed "openlp.org"; 1.0 beta 1 on 3 Oct 2005, Raoul took over in early 2006, 1.0 final on 1 Feb 2008. Delphi, Windows only. |
| Oct 2009 | openlp.org 1.2 | Derek Scotney's release adding backing tracks; 1.2.9 was the last 1.x release. |
| Mar 2010 – 2012 | 1.9.x (2.0 alphas/betas) | Python + Qt4 cross-platform rewrite. 1.9.1 (Alpha 1) 28 Mar 2010 after ~18 months of work; name returned to "OpenLP". Tags: 1.9.4 (Jan 2011), 1.9.5 (Mar 2011), 1.9.6 (Jun 2011), 1.9.7 (Sep 2011), 1.9.8 (Dec 2011), 1.9.9 (Mar 2012), 1.9.10 (Jun 2012), 1.9.11 (Jul 2012), 1.9.12 (Sep 2012). First 2.0 beta 27 Mar 2011; ~quarterly releases. |
| 29 Nov 2012 | 2.0 | First stable cross-platform release (Windows, Linux, macOS). |
| Dec 2012 – Jun 2014 | 2.0.1 – 2.0.5 | Bug-fix series (2.0.1 Jan 2013, 2.0.2 Aug 2013, 2.0.3 Sep 2013, 2.0.4 Feb 2014, 2.0.5 Jun 2014). 2.0.5 remained the required stepping stone for upgrading old data to 3.0. |
| Nov 2014 – Aug 2015 | 2.1.1 – 2.1.6 | Development series leading to 2.2 (tags 2.1.1 Nov 2014, 2.1.2 Jan 2015, 2.1.3 Feb 2015, 2.1.4 Apr 2015, 2.1.5 May 2015, 2.1.6 Aug 2015). |
| 18 Oct 2015 (tag 17 Oct) | 2.2 | After almost three years: Python 3 port, unit-test suite, CCLI SongSelect integration, new importers (ProPresenter 4, Worship Assistant, PowerPraise, PresentationManager, EasyWorship .ews, WorshipCenter Pro), Zefania Bible import, OSIS importer rewrite, duplicate-song finder, PDF presentations, LibreOffice 4/5 support, PJLink projector control, image groups, SSL and authentication for the remote, DVD/CD playback (VLC), services saved without embedded media. Not backwards compatible with 2.0.5 data. |
| Oct 2015 – Feb 2016 | 2.2.1, 2.3.1 – 2.3.3 | Fixes and betas while moving to PyQt5. |
| 14 Feb 2016 | 2.4 | Move from PyQt4 to PyQt5, forced by Linux distributions dropping a Qt4 component. Known transparent-theme and webkit-player issues on Windows/macOS. |
| Apr 2016 – Mar 2017 | 2.4.1 – 2.4.6 | Bug-fix series; 2.4.6 (31 Mar 2017) was the last 2.4 release and the last before the long 2.9/3.0 development gap. A "2.5" tag (15 Feb 2016) also exists in the repo. |
| 21 Dec 2019 | 2.9.0 (3.0 alpha 1, "Refactored Rebecca") | New renderer (web-engine based), transitions in themes, VLC as the only media player, Planning Center plugin, new screen-selection widget, new icons and logo, dark theme, new internal API server, Zeroconf service, PJLink2 support, chords in ChordPro format, search by song number, Impress on macOS via Pyro4, SWORD and WordProject Bible importers, importers for Singing The Faith, LiveWorship, ProPresenter 5/6, EasyWorship 6; looping and streaming video; GPL "v3 or later"; minimum Python 3.6. |
| 30 May 2020 | 2.9.1 | New service file format, theme API, web-remote download as part of the First Time Wizard, version checking for the web remote, spacebar as show-screen shortcut, live toolbar changed to radio buttons. |
| 21 Dec 2020 | 2.9.2 | Web remote becomes part of the core program; Windows 10 dark-mode support; song details and Bible version API; many PowerPoint, PDF and theme fixes. |
| 2 Sep 2021 | 2.9.3 (3.0 beta 2) | Better dark mode and UI theme support, slide numbers in footers, folders in media/presentations, standardised plugin search, chapter-count and CCLI SongSelect fixes. |
| 17 Jan 2022 | 2.9.4 (3.0 RC1) | Dark-mode fixes, presentations after media, DVD fixes, formatting tag fixes. |
| 14 Aug 2022 | 2.9.5 (3.0 RC2) | Web remote download fixes, service saving, Crosswalk importer, PJLink fixes, icons-to-folders in Images plugin, confirm deleting service items. |
| 31 Dec 2022 | 3.0.0 "Steadfast Simeon" | Rewritten renderer with slide transitions as part of themes; new consolidated web remote (Angular, updated separately from the app; old Android/iOS APIs deprecated); presentations on macOS (LibreOffice, PowerPoint for Mac, Keynote); PowerPoint Viewer support removed; VLC bundled on Windows/macOS; motion (video) backgrounds in themes; scalable icon fonts; dark UI; media/presentations grouped by folders; chords; PlanningCenter service import. Known issues: Wayland, Ubuntu 22.04 websockets, video background + background audio, unsigned macOS app. |
| 13 Jan 2023 / 8 Feb 2023 | 3.0.1, 3.0.2 | Fixes (theme loading of presentations, song ordering for certain languages needing PyICU on Linux, print service newlines, video volume/repeat settings; transpose endpoint without login, SQLAlchemy 1.4 pin, 2.9.x service loading). |
| 9–17 Sep 2023 | 3.1.0 RC1/RC2 | RC1 withdrawn (packaging problems); RC2 added file lock for shared data folder, Datasoul importer, footer content as extra first slide, Apple Silicon builds, letter spacing in themes, Material Design Icons replacing FontAwesome 4. Windows 7 dropped. |
| 8–17 Dec 2023 | 3.1.0 RC3/RC4 | RC3 never fully released; RC4 fixed SongSelect browsing, upgrade of 2.9.x databases, High-DPI, alerts, external DB settings, missing-VLC handling. |
| 29 Feb 2024 | 3.1.0 "Superb Seth" | Community plugin support, data-folder file lock for multi-user sharing, Datasoul importer, footer as extra first slide, fractional High-DPI scaling, new message websocket endpoint, grid view in theme manager, Windows 7 and 8 no longer supported. Known: macOS app unsigned ("damaged" warning), VLC not bundled on macOS in this release, Wayland. |
| 10 Mar 2024 | 3.1.1 "Beaming Bartimaeus" | Experimental Flatpak build, QtWebEngineProcess path fix on macOS, SongSelect downloads opened as UTF-8. |
| 17–19 May 2024 | 3.1.2 "Exemplary Eleazar" | "Apply UPPERCASE globally" in songs plugin, EasyWorship .ewsx importer, web API endpoints for language and shortcut keys, more Planning Center data, slide height affects thumbnails. |
| 24 Aug 2024 | 3.1.3 "Noble Nahum" | Media autostart fix, API endpoint to delete service items, setting for live preview showing blank screen, SongBeamer chord parsing fix. Expected to be the last 3.1.x. |
| 10–17 Nov 2024 | 3.1.4 (yanked), 3.1.5 "Legendary Lazarus" | Fixed a deadlock that caused long delays with several web-remote clients; handled websockets 14 and werkzeug 3.1.3. 3.1.4 was re-released as 3.1.5 because a dependency changed on release day. |
| 9–12 Jan 2025 | 3.1.6 "Reliable Reuel" | Media autostart for video items, fewer false antivirus warnings on Windows, version number fix. Announced as the last 3.1.x ("pinky promise"). |
| 13–16 Feb 2025 | 3.1.7 "Pondering Perez" | PDF presentations re-enabled (accidentally disabled in 3.1.6); VLC pinned to 3.0.18 (issue 1733). Current stable. (Wikipedia's infobox gives 16 Feb 2026, which conflicts with the GitLab and blog dates in 2025.) |
| 24 Mar 2025 | Web Remote 1.2.0–1.2.3 | Wake-lock setting to stop mobile display sleep, "search all" button, Angular 19 upgrade and icon fix. Repository `package.json` now shows 1.3.1 and Angular 22. |
| 24 Dec 2025 | 3.1.8 (tag only) | Tag with message "Test 3.1.8 tag." containing a MessageListener `is_active` attribute and two exception fixes; no GitLab release, no blog post and the website does not offer it. |
| 20 Aug 2026 | 4.0a1 "Anticipating Abijah", 4.0a2 "Phenomenal Phinehas" | Alpha releases (a2 "to fix some issues in the build pipeline"). Qt 6 / PySide6 (native Wayland, better multi-monitor), media playback rewritten on Qt multimedia with no VLC requirement, OBS Studio plugin, favourite flag for songs, background videos with separate song audio, per-output (live/preview) audio device selection, preview of next song section, verse order in the Planning Center plugin, web API v1 removed, web-remote media-folder view, faster song search, switch to hatch/uv/pnpm tooling, many Planning Center, PowerPoint and crash fixes. |

### Patterns

- **Cadence:** Roughly quarterly during the 1.9.x/2.0 alpha–beta era (2010–2012), then slowing: 2.2 took almost three years (2012–2015), 2.4.6 (Mar 2017) to 2.9.0 (Dec 2019) was a 2¾-year gap, and 2.9.x betas ran 2019–2022 before 3.0. In 2024–2025 the cadence was a patch release every 1–3 months. The authors said repeatedly that they intended "faster releases" after 3.0 and that each 3.1.x would be the last; they then released more.
- **Pre-release channels:** Alphas/betas/RCs published as numbered tags (1.9.x, 2.9.x for the 3.0 betas, `3.1.0rc1`–`rc4`, `4.0a1/a2`); several RCs were withdrawn ("never fully released"). Nightly/dev builds exist in the packaging repo scripts (`nightly_build.sh`, `build_dev_deb.sh`).
- **Direction:** Cross-platform rewrite (Delphi → Python/Qt4 → Python 3 → PyQt5 → web-engine renderer → PySide6/Qt 6). Increasing weight on the browser-based remote/stage/chord/main views, the REST + WebSocket API, importers for competing programs, and integrations (SongSelect, Planning Center, OBS). 3.1 added community plugins; 4.0 drops VLC.
- **Recurring fix themes:** media/VLC problems (missing VLC, macOS, autostart, audio with video backgrounds), PowerPoint/Impress control on Windows and macOS, multi-monitor/screen change crashes, Wayland/X11, High-DPI, upgrading old databases, importer edge cases, SongSelect web scraping changes, dependency-version breakages (websockets, werkzeug, SQLAlchemy, PyMuPDF).
- **Ownership:** Volunteer-run; founder Tim Ebenezer (2004–2005), Raoul Snyman leader from 2006, with Derek Scotney, Tim Bentley, Tomas Groth, Jonathan Springer and later contributors named in blog posts. Moved from SourceForge/Launchpad (Bazaar) to GitLab (`gitlab.com/openlp`, project created there 2019-09-16). Described as a "tiny development team" in the 3.1.0 notes. Linux packages are built by distribution maintainers and "typically trail" Windows/macOS releases by a couple of weeks.
- **Platform support changes:** Windows 7 dropped for 3.1 (Python 3.9+ requirement), Windows 8 also dropped; PowerPoint Viewer dropped in 3.0; macOS builds unsigned (no Apple developer certificate, manual's stated reason is lack of funds); Apple Silicon builds from 3.1.
- **Controversies:** No pricing or subscription changes (always free). Notable community friction points visible in release notes and forums: slow Wayland support, the macOS "damaged app" warning, SongSelect integration breaking when CCLI changes its site, and long gaps between major versions.

## Features (current version)

Features below are from the 3.1.7 manual and release notes unless marked "4.0 alpha". All features are free; there is no paid tier.

### Service planning / playlist
- Left **Library** panel (media manager per plugin) and right **Service Manager**; drag items from Library into the service or click "Add to Service".
- Service files: `.osz` (zip containing `service_data.osj` JSON plus embedded media) and `.oszl` ("lite", media not embedded, saved when original files are not all available). Drag-and-drop a service file into the Service Manager to open it. Services from 2.x are loaded; 3.0 can import 2.9.x/2.4.x services.
- Default service name with day-of-week/time or "now" pattern; recent files list; "automatically open the previous service" option.
- Move items to top/up/down/bottom, expand/collapse all or single items, rename items, per-item notes, per-item theme override, edit items in the service (songs, custom slides), "automatically preview next item".
- Service-level **timed loop** (default delay 5 s) for slide groups, images, verses or song text; service item wrapping modes: Remain on Slide, Wrap Around, Next Slide.
- Songs missing from a service file are imported on load ("Import missing songs from service files"); same for custom slides.
- Print Service (Ctrl+P): title and footer text, include slide text, page break per item, include notes, include media play length; Copy text/HTML.
- Import of Planning Center Online service plans (see Integrations).

### Songs and lyrics
- Songs database with title, alternate title, authors (typed: words, music, etc.), copyright, CCLI number, topics, song books and numbers, verse order, comments, linked audio, theme per song.
- Search by title, lyrics, author, topic, copyright, CCLI number, song number or "entire song"; natural sorting for song books; search-as-you-type.
- Verse tagging (Verse, Chorus, Bridge, Pre-chorus, Intro, Ending, Other), custom verse order, split slides, "Go to verse" button and typed jump; keyboard jump `v`/`c`/`b`/`p`/`i`/`e`/`o` followed by a number within 350 ms.
- Song maintenance dialog for authors, topics and song books; duplicate-song finder (2.2); "Apply UPPERCASE globally"; song book name as first slide; footer content as extra first slide; footer template with placeholders.
- Backing/linked audio per song (one audio file per song), background audio auto-play; 4.0 alpha: background video with a separate song audio file, favourite flag, preview of next section.
- **Song import** (File > Import > Song): OpenLyrics/OpenLP 2 exports, generic documents/presentations (needs LibreOffice), CCLI SongSelect files (.usr/.txt), DreamBeam, EasySlides, EasyWorship 2009 database and service files (.ews, .ewsx), Foilpresenter, LiveWorship dump, LyriX, MediaShout (Windows only), PowerPraise, PowerSong 1.0, PresentationManager, ProPresenter 4/5/6, SongBeamer, SongPro, SongShow Plus, Songs of Fellowship (needs LibreOffice), SundayPlus, VideoPsalm, Words of Worship, Worship Assistant (CSV), WorshipCenter Pro (Windows only), ZionWorx (CSV), OpenSong, Singing The Faith, Datasoul, ChordPro, OPS Pro and OpenLP's own database format (importer modules present in `openlp/plugins/songs/lib/importers`; the manual lists only some of them).
- **Song export**: OpenLyrics only, one file per song.
- Song usage tracking (below).

### Chords and music
- Chords in ChordPro style inside song text: any text between `[` and `]` is a chord. Enabled in Songs settings; option to ignore chords on import and to warn when no key (`[=G]`) precedes the first chord.
- Chord notation: English, German or Neo-Latin. Transposition via the **Chords view** (web) with an up/down control; transpose API endpoint.
- Chords appear on the Chord/Stage views, not on the main audience display.
- Audio playback of linked backing tracks (see Media).

### Bible / Scripture
- Bible plugin with Quick Search (text or scripture reference, e.g. `Gen 1:1-12`, search as you type after 8 characters or a space) and Advanced Search (book/chapter/verse dropdowns), a second Bible shown alongside the first, a lock to combine multiple search results into one group.
- **Import formats**: OSIS, OpenSong, CSV (books file + verses file), Zefania, SWORD (folders/zip, with `pysword`), WordProject, and Web Download from Crosswalk, BibleServer and BibleGateway (verses fetched on demand; online). 2.4: German web Bible "Neue evangelistische Übersetzung".
- Layout styles: Verse per slide, Verse per line, Continuous, Continuous (whole verses); option to show verse numbers, show new chapter numbers only, and bracket styles; "display second Bible" shows both versions with one verse per slide; separate Bible theme (used at Song theme level).
- Editable Bible metadata (version name, copyright, permissions) and custom book names per Bible; Book-name language: Bible / Application / English; custom reference separators (verse, range, list, end mark).
- Bibles can be stored in SQLite (default) or external databases (settings key `bibles/db type`).

### Slides and presentations (PowerPoint/PDF/Keynote)
- Presentation plugin controls external applications: **Microsoft PowerPoint** (Windows; COM via pywin32; PowerPoint XP or later per manual), **LibreOffice Impress** (Windows, Linux, macOS; UNO server process), **PDF** (bundled on Windows/macOS; on Linux needs mupdf or ghostscript; also epub/cbz/fb2 via the PDF controller; 4.0 alpha uses Qt's QtPdf), **PowerPoint for Mac** and **Keynote** on macOS (AppleScript). PowerPoint Viewer was removed in 3.0.
- Option "Allow presentation application to be overridden" adds a "Present using" dropdown; PowerPoint options include advancing effects on slide click and letting PowerPoint control window size/position; Impress options for slide show settings.
- Thumbnails, slide notes parsing, presentations grouped in folders, thumbnails shown in the web remote.
- **Custom Slides** plugin: free-text slides with title, theme, credits (footer), split-slide marker, edit/edit-all, loop option; titles in `<>` are hidden.
- Formatting tags (HTML/CSS shortcuts): built-ins `{r} {b} {bl} {y} {g} {pk} {o} {pp} {w}` (colours), `{su}` superscript, `{sb}` subscript, `{p}` paragraph, `{st}` bold, `{it}` italics, `{u}` underline, `{br}` break; user-defined tags in Settings > Configure Formatting Tags; tags cannot span a slide break.

### Media (images, video, audio, backgrounds)
- Images plugin: folders, multiple selection added as an image group, auto-forwarding slide shows, image can override the theme background (blank theme or a chosen theme as the frame; JPG vs PNG preview-speed note).
- Media plugin: audio and video files, DVD/CD with title/chapter and clip selection, network streams and device streams (cameras) entered as `networkstream:` / `devicestream:` items; loop; guide marks showing position in the clip; volume saved per live/preview (default live 50, preview 0); autostart option for live items; separate preview sound.
- 3.x playback uses VLC (bundled on Windows and macOS since 3.0; macOS bundling reported missing in 3.1.0, with VLC 3.0.18 pinned in 3.1.7); extra VLC command-line arguments setting. 4.0 alpha: native Qt 6 `QMediaPlayer`/`QAudioOutput`, separate live/preview audio output device, camera classes (`QCamera`, `QMediaCaptureSession`) imported.
- Media files can be grouped by folders (3.0).
- Motion (video) theme backgrounds, with looping; limitation noted in 3.0: video backgrounds and background audio in songs did not work together.
- Display logo (custom startup logo image or colour; default OpenLP logo), background colour, option to hide the logo at startup.

### Live input (cameras, NDI, capture)
- Camera/device streams and network streams via the Media plugin (VLC in 3.x, Qt multimedia in 4.0 alpha). No NDI, SDI or capture-card-specific support found in the manual, release notes or source tree.

### Text styling and themes/templates
- **Theme Manager** with Theme Wizard: backgrounds Solid Color, Gradient (direction selectable), Image (with border colour) or Transparent (desktop shows through), plus video backgrounds.
- Main-area font (family, colour, size, line spacing, outline colour/size, shadow colour/size, bold, italic, letter spacing from 3.1), footer font (including line and letter spacing), horizontal alignment (left, right, centre, justify) and vertical alignment (top, middle, bottom), positions and sizes of main and footer areas by X/Y/width/height with "Layout Preview".
- Create, edit, delete (not the global default), rename, copy, import and export themes (themes from OpenLP 1 can be imported); theme manager list and grid view; community themes via the add-ons repository (`addons-repo`, "Themes and Plugins").
- **Theme level**: Song, Service or Global; service-level theme dropdown; per-item theme change from the context menu; option "Reload live theme when changed".
- Footer template placeholders (title, authors, copyright, CCLI number and so on); CCLI licence number shown in the footer.
- Text fitting handled in the display page (`textFit.js`); lines per slide depends on font size and line spacing.

### Transitions and animations
- Slide transitions are a property of the theme (3.0+). Types in `display.js`: Fade, Slide, Convex, Concave, Zoom; speeds Normal, Fast, Slow; directions Horizontal, Vertical. The manual's theme wizard documents a fade on/off checkbox; the display code supports the richer set above (reveal.js based).
- "Transition between service items" option applies the theme transition when switching between items.
- Alerts can scroll (below).

### Audience output and multiple screens
- Screens settings: choose monitor, full screen or custom geometry (X, Y, width, height override), display on a single screen as a window (closed with Esc), Identify Screens button, live screen change handling (live is hidden when screen setup changes).
- Blank modes: blank to black (blank screen), blank to theme, hide to desktop; "Show blank screen warning" at startup; spacebar as show-screen shortcut (2.9.1); unblank on sending items live / on slide change options.
- Display workarounds: ignore aspect ratio, bypass X11 window manager (Linux), disable display transparency.
- Footer slide numbers (setting "Include slide number in footer").
- Wayland: 3.x recommended running under X11/XWayland (`QT_QPA_PLATFORM=xcb`); a developer said 4.0 on Qt 6 "should work fine on Wayland".
- Projector control via PJLink (below).

### Stage/confidence display
- **Stage View** at `http://<ip>:4316/stage`: text-only, large font on black, clock (12 or 24 hour), verse numbers with the current one highlighted, current and next item titles, service notes; thumbnails for images and presentations when enabled; any device on the network with a browser can act as a stage monitor (no limit on the number of monitors).
- **Custom stage views**: folder `stages/<name>` in the data folder with `stage.html`, `stage.css`, `stages.js`, opened at `/stage/<name>`.
- **Chord View** `/chords` (stage view with chords and transpose control) and **Main/Live View** `/main` (screenshots of the projector output in a browser; no audio/video).

### Remote control and mobile apps
- Built-in HTTP server (default port **4316**, listen address 0.0.0.0) and WebSocket server (default port **4317**); QR code in settings to open the remote on a phone. Optional user authentication for update actions (defaults `openlp` / `password`, disabled by default); SSL supported since 2.2 (certificates created outside OpenLP).
- **Web Remote** (Angular app downloaded/updated from Settings > Remote Interface, versioned separately; version 1.3.1 in the repo): service list, slide controller, blank/theme/desktop controls, alerts, search across songs/Bibles/images/etc., themes page, Fast Switch menu setting, wake-lock setting for phones, translated UI. Remote can add items and go live; transposing chords; live state pushed over WebSocket.
- REST API v2 (Flask + waitress) and WebSocket messages; API v1 deprecated in 3.0 and removed in 4.0 alpha. 4.0 alpha adds a media-folder view endpoint.
- Mobile apps: an iOS app "OpenLP Remote" (listed on the App Store with © 2016 OpenLP Developers, free) and an Android client whose repositories are marked "No further development will happen on this Project" (`openlp/android`) and a stalled Flutter template (`openlp-mobile-remote`). The 3.0 announcement said the old Android/iOS APIs would be removed in favour of the web remote. The homepage still mentions Google Play and App Store apps.
- Keyboard remotes/presenter clickers work via the "Next Slide" wrapping option.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)
- **OBS Studio plugin** (listed as new in the 4.0 alphas; present as `openlp/plugins/obs_studio` on `master` and in the current manual's plugin list): connects to OBS via obs-websocket (default `localhost:4455`, password) to control scenes/sources; included in the First Time Wizard.
- Transparent theme backgrounds expose the desktop (chroma/alpha capture by third-party software is up to the user). No NDI or SDI output was found.

### Timers and messages
- **Alerts plugin**: text with `<>` parameter placeholder, saved alerts, display or display & close, scrolling alerts with repeat count, timeout (seconds), vertical position (top/middle/bottom), font, colours; sendable from the web remote.
- Timed slide interval for loops; media timer/guide marks. No countdown-to-service timer found.

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)
- **CCLI SongSelect**: in-app web browser (QtWebEngine) to log in, search and import `.usr`/`.txt` song files; optional stored username/password; requires a CCLI SongSelect subscription. Song usage tracking supports reporting.
- **Planning Center Online** plugin (v2 API): import service plans, import more data (3.1.2), longer application IDs and verse order (4.0 alpha).
- **PJLink** projector control (PJLink 1 and PJLink2): add projectors by IP/port/PIN, power on/off, blank/show, input source selection, status polling, listening for PJLink2 broadcast/LINKUP.
- **OBS Studio** (above); web-remote integration with phones.
- **Community plugins** (3.1+) via add-ons repository.
- No MIDI, DMX or Stream Deck integration found in the source or docs (the web API allows third-party tools to send commands).

### Cloud, sync and collaboration
- Shared data folder with a file lock so only one user at a time runs against it (3.1.0).
- A separate repository `web-sync` ("web-based backend for the remote sync plugin in OpenLP", Quart + PostgreSQL/SQLite, MIT licence, Beta status) and `storehouse` (S3 web UI) exist; no sync plugin is listed in the 3.1.7 manual or in `openlp/plugins`, so the sync feature appears unreleased.
- Songs, Bibles and media databases can use external SQLite/MySQL/PostgreSQL/ODBC databases (extras `mysql`, `postgresql`, `odbc`).

### Import/export and backup
- Songs: see above; export as OpenLyrics. Themes: export/import theme files. Settings: File > Export/Import > Settings (config file on Linux/macOS, registry on Windows).
- Backup: Tools > Open Data Folder and copy folders; automatic backup prompt on upgrade; new versions are not backwards compatible with older data.
- Song usage report text file `usage_detail_<start>_<end>.txt` with date/time, title, copyright, CCLI number, author, displayed vs printed.
- Print service and copy HTML.

### App, settings and languages
- First Time Wizard (downloads plugins/themes/Bibles list from `ftw-data`), settings tabs (14 with all plugins on), Manage Plugins (Alt+F7), shortcut customisation, interface theme (light/dark, restart required), 12/24 hour time, proxy settings (none/system/manual), data location override, update check against `https://get.openlp.org/versions/`.
- Keyboard: Ctrl+P print, F4 toggle song usage, arrows/PageUp/PageDown navigation, Esc closes single-screen display window, F11 fullscreen in remote browsers.
- Interface languages: translations in `resources/i18n` (35 files); `pyproject.toml` classifiers list Afrikaans, Dutch, English, French, German, Hungarian, Indonesian, Japanese, Norwegian, Portuguese (Brazilian), Russian and Swedish; completeness varies.
- Bug reporting dialog on serious errors; portable Windows build (PortableApps launcher in packaging repo).

### Licensing and pricing
- GPL-3.0-or-later; free to use, copy and install on any number of machines; source on GitLab. No subscriptions, no feature tiers.
- Donations via PayPal (preferred), Bitcoin or card; donated money mostly covers server hosting and domain costs, and the project says it is otherwise funded by the developers.

## Tech stack

### Confirmed
- **Language and UI:** Python, 95.87 % of the repository by GitLab language statistics; UI in **Qt for Python (PySide6)** on `master` (`pyproject.toml` pins `PySide6 == 6.10.3` on Windows/macOS, unpinned on Linux; imports such as `from PySide6 import QtCore, QtWidgets`). Earlier releases used PyQt4 (2.0–2.2), PyQt5 (2.4–3.1; FAQ says "Python 3 ... Qt5 toolkit via PyQt5"). `requires-python >= 3.10`; CI uses Python 3.13.2 for Windows/macOS builds. Dark mode via QDarkStyle (extra) and OS theme; icons via `QtAwesome` (Material Design Icons, formerly FontAwesome 4).
- **Output rendering:** audience display is a `QWebEngineView` (`openlp/core/display/webengine.py`) loading `display.html`, `display.js`, `display.css`, `reveal.js`, `reveal.css` and `textFit.js` from `openlp/core/display/html/`; slides are HTML/CSS/JS with themes converted to CSS (gradients use CSS standard gradients). The manual says the most constraining dependency is "PyQt5-WebEngine" (Chromium).
- **Video/audio:** VLC (python-vlc/libvlc) through 3.x ("Drop all media players other than VLC" in 2.9.0; bundled on Windows/macOS in 3.0; pinned to VLC 3.0.18 in 3.1.7); 4.0 alpha uses `QtMultimedia` (`QMediaPlayer`, `QAudioOutput`, `QAudioInput`, `QCamera`, `QMediaCaptureSession`, `QVideoWidget`) in `openlp/core/ui/media/mediaplayer.py`. Media info via pymediainfo (hook file in packaging repo).
- **Presentations:** PowerPoint through `win32com` (`pywin32`), Impress through a LibreOffice server module (`libreofficeserver.py`; Pyro5 on macOS), Keynote/PowerPoint Mac through AppleScript controller files, PDF through PyMuPDF (optional `agpl-pdf` extra), mupdf/ghostscript on Linux in 3.x and `QtPdf` in the current `pdfcontroller.py`.
- **Storage:** SQLAlchemy ≥ 1.4 plus Alembic migrations (`openlp/core/db/upgrades.py`, plugin `upgrade.py` files); SQLite by default with optional MySQL (PyMySQL), PostgreSQL (psycopg2) or ODBC (pyodbc) via settings keys such as `bibles/db type`; service files are zip archives with JSON (`service_data.osj`); settings via Qt's QSettings (registry on Windows); `platformdirs` for data folders.
- **Networking for remotes:** Flask + flask-cors served by waitress on port 4316, `websockets` (asyncio) server on 4317, zeroconf discovery (2.9.0), QR codes by `qrcode`; OBS control through `websocket-client` to obs-websocket port 4455.
- **Web remote:** separate repo `openlp/web-remote`, Angular (v22 in `package.json`), Angular Material, ngx-translate, nosleep.js, tests with Vitest and Playwright. Display JavaScript linted with ESLint, tested with Karma/Jasmine; `pnpm` for packages (4.0 alpha replaced yarn).
- **Other dependencies:** `beautifulsoup4`, `chardet`, `lxml`, `Mako`, `pillow`, `PyICU` (non-Windows), `pyobjc` (macOS), `pyodbc` (Windows MediaShout import), `requests`, optional `pyenchant` (spellcheck), `pysword` (SWORD Bibles).
- **Packaging and updates:** `gitlab.com/openlp/packaging` builds with PyInstaller (hook files for ssl, websockets, media, presentations), a Windows installer definition file (`windows/OpenLP-base.wxs`, WiX format), a PortableApps launcher, a macOS `.dmg`/app builder (unsigned), a Flatpak manifest (`org.openlp.OpenLP.yml`) and Debian package scripts; PyPI package `OpenLP` built with hatch/hatch-vcs. Update check reads `https://get.openlp.org/versions/version.txt`; the web remote is downloaded separately.
- **OS requirements (manual, partly dated):** Windows 10/11, Linux, macOS (manual says 10.8 or later; the website download lists macOS 10.15 or higher and Windows 10 or higher), 2 GHz CPU, 2 GiB RAM, 100 MB disk, a second monitor recommended. Windows 7 and 8 were dropped in 3.1. Ubuntu 23.04 or later is documented. Linux, FreeBSD and Flatpak packages are maintained by volunteers.
- **CI:** GitLab CI with flake8, ESLint, pytest and pytest-qt runs on Debian, Ubuntu, Fedora, Arch, Windows and macOS runners (xvfb on Linux).

### Inferred
- Windows and macOS downloads are PyInstaller-style bundles that include their own Python and Qt (the packaging repo has PyInstaller hook files); the manual's install walkthrough (language picker, licence page, start-menu folder) shows a wizard-style installer, but the exact installer technology of the downloaded `.exe` is not stated, and `OpenLP-base.wxs` only suggests WiX may be involved.
- Rendering performance is bounded by QtWebEngine/Chromium startup and memory use; this follows from the architecture, and the 2 GiB RAM recommendation points the same way, but no benchmark was found.
- The 4.0 target Python is 3.13/3.14 (CI variable 3.13.2 and a 4.0a2 note about Python 3.14).
- NDI/SDI output is not present: nothing in the source tree or the docs refers to them.

## Sources

- https://openlp.org/
- https://openlp.org/donate
- https://openlp.org/blog/
- https://openlp.org/blog/2024/02/29/openlp-310-superb-seth-released
- https://openlp.org/blog/2022/12/31/openlp-30-steadfast-simeon-released
- https://openlp.org/blog/2016/02/14/openlp-24-released
- https://openlp.org/blog/2015/10/18/openlp-22-released
- https://openlp.org/blog/2025/03/24/web-remote-v123-has-been-released
- https://openlp.org/blog/2025/02/16/openlp-317-pondering-perez-released
- https://manual.openlp.org/ (introduction, system_requirements, plugin_list, service, songs, bibles, themes, configure, web_remote, stage_view, projector, dualmonitors, alert, display_tags, backing_up, export_songs, song_usage, print_service, custom_slides, install_linux, install_mac, install_windows, faq, troubleshooting)
- https://gitlab.com/openlp/openlp (project API, tags, releases, tree, `CHANGELOG.rst`, `pyproject.toml`, `package.json`, `.gitlab-ci.yml`, `openlp/core/display/webengine.py`, `openlp/core/display/html/display.js`, `openlp/core/ui/media/mediaplayer.py`, `openlp/core/ui/media/__init__.py`, `openlp/core/ui/servicemanager.py`, `openlp/core/api/websockets.py`, `openlp/core/common/settings.py`, `openlp/core/version.py`, `openlp/plugins/presentations/lib/*`, `openlp/plugins/obs_studio/lib/*`)
- https://gitlab.com/openlp/openlp/-/releases
- https://gitlab.com/openlp/web-remote
- https://gitlab.com/openlp/web-sync
- https://gitlab.com/openlp/addons-repo
- https://gitlab.com/openlp/storehouse
- https://gitlab.com/openlp/packaging
- https://gitlab.com/openlp/android
- https://gitlab.com/openlp/openlp-mobile-remote
- https://en.wikipedia.org/wiki/OpenLP
- https://discuss.openlp.org/d/7180-upcoming-version-4-wayland-ahead
- https://apps.apple.com/us/app/openlp-remote/id1096218725 (via search result summary only)
- https://launchpad.net/openlp/android2 (via search result summary only)
- https://www.capterra.com/p/170167/OpenLP/reviews/ (via search result summary only)
