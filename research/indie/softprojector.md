# SoftProjector

SoftProjector (written "softProjector" on its site and project page) is a free, open-source desktop program for projecting Bible verses, song lyrics, picture slideshows, media files and text announcements during church services. It is made by a small volunteer team: Vladislav Kobzar (SourceForge user `vladozar`, the main maintainer), Matvey Adzhigirey (`matvey83`), Ilya Spivakov (`xaker007`) and David Maksimov (`dmaksimov`). The team's country is not stated in the sources; SourceForge download statistics show the largest user groups in Ukraine and Russia, then the United States, and the site offers songbooks in Russian, Czech, German, Slovak and English. License: GPL-3.0 (code headers and the GitHub licence field). Price: free, with a PayPal donate button in the app and on the site. Platforms: Windows, macOS and Linux (Linux only as source builds). The SourceForge project was created on 2009-07-05; the earliest dated 1.x download is 1.0 on 2010-10-10; the last published binary release is 2.2 (GitHub release v2.2, 2017-11-08). A Qt 6 port was merged into the `master` branch on 2025-09-16 but has no tagged release, and the version string in `master` still reads "2.2". Researched on 2026-12-03 from the SourceForge REST API, file listings and SVN repository, the official site softprojector.org (including its bundled help), the GitHub repository (releases, commits, pull requests, issues, file tree), the 2.2 Windows download (file list only) and a few third-party pages.

## Development history

Sources disagree or are silent on some early dates. The SourceForge file listing dates files by upload time, and several 1.x files were uploaded together on 2011-04-07, so their upload dates are not release dates.

| When | Version | What landed |
|---|---|---|
| about 2007 | BibleProjector | Predecessor by Ilya Spivakov: a very simple program that showed Bible verses in church, later also songs (About page in the bundled help). |
| early 2009 | (rewrite) | Vladislav Kobzar joined; the program was rewritten under the name softProject(or). First development release in spring 2009. Matvey Adzhigirey joined in summer 2009; first alpha released that autumn, first beta in spring 2010 (About page). SourceForge project created 2009-07-05. |
| 2010-06-07 | songbook | `Zvuki_neba 2010.sps` (a youth songbook) is the oldest file in the SourceForge file area. |
| 2010-10-10 | 1.0 | First stable release files on SourceForge (installer, Windows zip, source). SourceForge status: "Production/Stable". |
| 2010-11-13 | 1.03 | Installer, portable zip and source. A Linux tarball (`softprojector_1.03_linux.tar.lzma`) followed on 2011-01-21. Mac DMGs for 1.01 to 1.04 exist but were uploaded 2011-04-07. 1.01 to 1.03 have no release notes. |
| 2011-04-07 | 1.04 | Bible information dialog; display screen can sit left or right of the primary monitor (previously only right); faster Bible search with unlimited results (was 280); smaller database; "always on top" without restart; crash fixes; cleaner layout on Mac OS X. |
| 2011-11-23 | 1.05 | Song categories; toolbar; save and open projects (Bible history, playlist songs, announcements); Ukrainian, German and Czech stanza titles; faster song table refresh; only one song editable at a time. |
| 2011-12 | 1.06 | Display multiple Bible verses at once. Notes say December 30, 2011; files were uploaded December 26 to 27. |
| 2012-11-09 | 1.07 | New settings dialog with separate background, font, colour and alignment for Bible, songs and announcements; up to 3 Bible versions at once; separate version for the operator; screen share setting; Bible version abbreviations; song copyright as song ending; song number and date in the song counter; song comments; dynamic UI translation; option to remove shadows and song endings. Windows installer 2012-11-21; Mac build 2013-05-21. |
| 2012-11-28 to 2013-03-19 | 2.0 development builds 1 to 5 | 2db1: new songbook format, private song settings, full-text song search, printing, display screen controls, slide shortcuts. 2db2 (2012-12-05): two separate display screens. 2db3 (2012-12-06): better full-text song search. 2db4 (2013-01-02): themes, USB presenter shortcuts, database version check. 2db5 (2013-03-19): picture slideshow, video/music player, faster Bible search and chapter lookup, multi-slide announcements stored in the database. |
| 2014-02-20 | 2.0 alpha | Service schedule replaces the song playlist; separate caption/info/ending text settings; themes moved from XML to SQLite; download and import of online Bibles, songs and themes. |
| 2014-04-17 | 2.0 beta | Tune column; screen on/off control; "@$" and "@%" characters removed from song text; auto-play removed from media; Linux Phonon and screen-geometry fixes. |
| 2014-05-30 to 2014-06-07 | 2.0 | Release notes dated June 6, 2014. Windows installer and zip, Mac zip, source zip. Database format changed to SQLite "version 2" and is not compatible with 1.07 databases; songbooks must be exported first and re-imported. |
| 2015-05-01 | SVN r647 | Last commit in the SourceForge SVN repository (r646 "Settings code clean up and refactoring" by `vladozar`). |
| 2017-01-20 | GitHub | Repository `SoftProjector/softprojector` created; files copied from SVN on 2017-01-22; headers renamed `.h` to `.hpp` on 2017-01-24. |
| 2017-03-21 | 2.1 | Qt backend upgraded from 4.8 to 5.x; new flag to show the projector screen on start-up; fix for excessive CPU use with the display screen on (display screen reworked); fix for random Bible verse cut-off. Media playback temporarily disabled because the old backend does not exist in Qt 5. |
| 2017-11-08 | 2.2 | Media player reintroduced (QML based, with a media controls widget); Armenian translation; Bible book search accepts "1 Peter" with a space; F6/F7 focus the search field; scroll to the latest history item; logical song sorting; image scaling cap of 1280x1280 removed; passive image fix; fix for edit of existing songs; Bible text cut-off fix. Last tagged release. |
| 2017-11 to 2021-02 | master | Community fixes only: media playback from history (2017-11-28), F9 selects the Bible search field (2018-03), spelling and column-width fixes (2018-04), sleep function on Windows/POSIX and crash on empty book search (2019-07), notes more prominent (2019-12), songbook-selection crash (2020-02), media no longer replays after hide or exit (2021-02). |
| 2021-12-29 (merged 2024-03-13) | master | Pull request #67 from `ItsSK`: two additional display screens, a coloured rectangle behind the text (for chroma key), and a dark theme via an INI file and the Windows registry. An earlier version of this (PR #60, 2021-03) was closed without merging. |
| 2024-03-13 to 2024-03-16 | `vk/Qt6` branch | Project directory restructured (`src/headers`, `src/sources`, `src/ui`, `src/qml`, `3rdparty`); Qt 6 migration of printing, QRegExp, text parsing, media player and the display widget. |
| 2025-09-16 | master | Pull request #73 "Migration to Qt6" merged. No release, installer or tag followed in the sources found. |
| 2026-03 to 2026-11 | open pull requests | #79 (2026-03-28) Qt 6 fixes in the Media tab and Settings dialog (audio/video stuttering, seek bar, audio in live mode); #80 (2026-04-30) built-in web server for Bible and songs using Qt WebSockets, with a verse split feature and parallel song translations; #82 (2026-07-26) Linux build and packaging on Qt 6 (build guide, per-user data directory, desktop entry, RPM spec, CI). #81 and #84 were opened and closed within seconds by accounts with no description. None of the open pull requests had been merged on 2026-12-03. |

Patterns:
- Cadence: irregular. 1.0 to 1.07 (2010 to 2012) shipped about once a year after 1.04; 2.0 took a year and a half of numbered development builds; 2.1 and 2.2 came in 2017; there has been no binary release since 2017-11-08.
- Beta channel: a "DevelopeAndTest" folder on SourceForge held development builds, alpha and beta of 2.0 as Windows zips, installers and source; nothing like this exists now.
- Direction: from a Bible-and-song viewer (1.x) to a small service tool (2.0: themes, schedule, slideshows, media, two screens, online modules). After 2.2 the work is maintenance, a Qt 6 port, and third-party contributions (web server, extra displays, Linux packaging).
- Recurring fix themes: text cut off or mis-fitted on screen (Bible verses, images), crashes when editing song tables or switching songbooks, multi-screen behaviour, media playback and codecs, and spelling in the interface and translations.
- Ownership: no company; the same few people since 2009. The maintainer wrote on GitHub (issue #43, 2019-09) that they had little time and hoped for an update that winter. Source hosting moved from SourceForge SVN (last commit 2015) to GitHub (2017).
- Migration: 1.07 to 2.0 and Qt 4 to 5 each required exporting songbooks and re-importing them. 2.0 databases are `spData.sqlite` with `PRAGMA user_version = 2`.
- Reliability complaints in the tracker: Windows 11 crashes with the Qt 5.9.1 build (issue #71, 2023-02), Windows 7 crashes (#38), macOS display window shown under the main window (#70). One commenter recommended a different program; another user rewrote their own replacement (#83, 2026-11-04, linked to a Go/React project called "wordprojector").
- Controversies or pricing changes: none found. The program has always been free.

## Features (current version)

"Current version" is 2.2 (last release) with notes where `master` (Qt 6 port, unreleased) or open pull requests differ. The official feature page (softprojector.org/features.html, last modified 2014-09-24) and the 2.0 release notes describe 2.0; 2.1 and 2.2 add the changes listed above. The bundled help in SVN is older (written for 1.x) and some of its numbers are out of date; where a number comes from it, that is stated.

### Service planning / playlist
- Service Schedule: one list that holds Bible verses, songs, picture slideshows, media items and announcements. It replaced the 1.x song playlist.
- Items can be reordered up and down, one item removed, or the whole schedule cleared.
- The schedule can be saved and reopened (file extension `.spsc` appears in the save/open code) and printed.
- Bible history: verses sent live are added to a history list automatically (Bible tab, F2/F3 add and remove). History can be cleared. The list scrolls to the newest entry (2.2).
- A GitHub issue (#46) asks for a detailed schedule print; it is open.

### Songs and lyrics
- Unlimited songbooks; work with one songbook or all at once. Song counter (number of times shown, plus date).
- Add, edit, copy and delete songs. Fields: songbook, number (next number suggested automatically), title, words by, music by, tune/key, category, song text, notes (shown more prominently since 2019-12), private settings.
- Song text format is plain text with stanza titles at the start of a line. Verse blocks: `Verse`, `&Verse`, `Куплет`, `&Куплет`. Refrain blocks: `Chorus`, `Refrain`, `Припев` (and `&` forms). Slide blocks: `Slide`, `Insert`, `Intro`, `Ending`, `Вставка`, `Вступление`, `Окончание`. A refrain is shown automatically after each verse and not after a slide block; a new refrain replaces the old one. `&` marks a block that continues the one above it, so a long verse or refrain can span several slides. The help warns that bad formatting can crash the program.
- Automatic chorus repeat after each verse; automatic song ending; 8 song-ending options plus none (feature page).
- Can show song number, tune/key and stanza title on screen (stanza title top left; key and number top right according to the help).
- Fast search by title or number; "Contains", "Begins" and "Exact match" filters on titles and numbers; full-text song search since 2.0 (2db1). The song number box only works with a specific songbook selected.
- Song categories (1.05).
- Per-song private settings: alignment (vertical and horizontal), colour, font, info font and colour, ending font and colour, own background (stored in the database).
- Printing of the current preview song or a song being edited.
- Multi-language song display (parallel translations) is an open request (#19); the open PR #80 implements parallel verses with `=` in the song text.
- Songbook export and import in `.sps` files; download of songbooks from the site (see Cloud).
- No chords, no CCLI SongSelect integration and no PowerPoint import were found; PowerPoint (#29) and songbook-to-PDF (#14) are open requests.

### Chords and music
- No chord display or transposition. The "tune" field is a text label only.

### Bible / Scripture
- Unlimited Bible versions. Three Bibles ship by default (the 1.x help says Russian Synodal, English KJV and Ukrainian). The site says more than 270 Bibles are available, and its Bible module page lists 300+ in many languages from unboundbible.org, churchsw.org and CrossWire Sword; the site's `bibles/` folder holds zip files in Czech, Dutch, Spanish, Russian, Slovak and Ukrainian.
- Three "softProjector Bibles" (KJV, Russian Synodal, Ukrainian by I. Ogienko) are maintained by the team with verse correspondence so that parallel display matches verses between versions. Other Bibles may not match.
- Show up to 6 Bible versions at the same time, up to 3 on one screen (feature page, 2.0). The help for 1.x says one or two. A different version can be shown to the operator.
- Browse by book, chapter and verse; type a book name in the filter; book search accepts "1 Peter" with a space (2.2).
- Full Bible search with "Begins" and "Contains", scope of entire Bible, current book or current chapter; results highlighted in red. The 1.x help says results are capped at 281; the 1.04 notes say the limit of 280 was removed, so the help text is stale.
- Send one or multiple verses to the screen (multiple verses since 1.06); history list.
- Separate font, colour and alignment for the verse text and the caption (reference).
- Print the current Bible chapter.
- Import from SoftProjector `.spb` Bible files and Unbound Bible files (select the `*_utf8.txt` file); export Bibles. Right-to-left flag exists per Bible version in the database.
- Open request: have book search look through every Bible in use (#57).

### Slides and presentations (PowerPoint/PDF/Keynote)
- No PowerPoint, PDF or Keynote import. Open request #29 for `.ppt`/`.pptx`.
- Picture slideshows: add, edit and delete slideshows; stored in the database or shown without saving; move slides to set order; formats include `.jpg`, `.png`, `.tiff`, `.gif`, `.svg` and others via Qt image plugins (Windows build ships plugins for GIF, ICO, JPEG, MNG, SVG, TIFF, TGA, WBMP, WebP, DDS, ICNS, JPEG 2000).
- Announcements: multi-slide announcements stored in the database with title, text, per-announcement private font, colour, alignment and background, automatic advance with a slide timer and loop.

### Media (images, video, audio, backgrounds)
- Video and audio playback from a media tab; "Media Library" saves links to files in the database; drag and drop into the media player. Codec support depends on the system (the notes mention DivX, FFDShow as examples).
- 2.1 temporarily disabled media. 2.2 reintroduced it with a QML player on the projector screen, media controls (seek, play/pause) and error messages for unsupported files.
- Backgrounds: solid colour, picture or video, per content type. Two backgrounds: "active" (while showing text) and "passive" (when nothing is shown, e.g. after Hide). The installer ships 20 sample backgrounds (`Back1Active.jpeg` ... `Back20Active.jpeg`, with matching passive images in the 1.07 installer); more backgrounds are offered for download.
- Pictures can be loaded as backgrounds in any format Qt supports.

### Live input (cameras, NDI, capture)
- None. No camera, NDI or capture-card input.

### Text styling and themes/templates
- Themes (2.0): separate theme settings for Bible, songs, announcements and "passive". Each theme also has separate settings for the second display. Themes are stored in SQLite and can be exported as `.spt` files and downloaded from the site.
- Per type settings: font, colour, shadow colour, vertical alignment (top, middle, bottom), horizontal alignment (left, centre, right), transition, text effect, background type/colour/picture/video, how much of the screen to use and whether it sits at the top or bottom of the screen.
- Text effects: none, shadow, blurred shadow. The "use same for display 2" option.
- Text is rendered as an image for each slide (`imagegenerator.cpp`) and fitted to the screen area; text shrinks to fit.
- "Apply to all backgrounds" button in the settings dialog (2.1).

### Transitions and animations
- Transition types from the settings enum: common, none, fade, fade out then in, move right, move left, move up, move down. The QML display uses a default transition time of 500 ms (`tranTime`), cross-fading two text images and two background images.
- The 1.x help only mentions static and fade transitions.

### Audience output and multiple screens
- Up to 2 display screens (2.0). Each display screen can have its own background, font, colour and text position. "Display screen" window is chosen from the available monitors; it can sit left or right of the primary monitor.
- One-monitor mode: the projection window appears over the desktop ("user friendly projection when only one monitor is available").
- Display screen control buttons: Show, Hide (passive background), Screen On/Off, and "Show no text" (active background without text). "Always on top" is an option; a flag controls whether the projector screen opens at start-up (2.1).
- Master adds two more display options and a coloured rectangle behind text that resizes with the text (green-screen style) via PR #67, plus a dark theme for the operator window on Windows.
- Known issues in tracker: display screen goes black when clicking outside (#64), black bars above and below a verse (#72), mismatched resolutions across screens cause flashing (PR #60 note).

### Stage/confidence display
- None. There is no separate stage display. The operator window has a preview and a live area.

### Remote control and mobile apps
- None built in. Slides can be controlled with keys and some USB presenter remotes (next/previous and hide buttons "may or may not work depending on the presenter").
- Shortcuts: PageUp/PageDown, Enter/Return, arrow keys for next and previous slide; Esc hides text and shows the passive background; F1 help; F4 resume showing the selected live item; F5 send to live (per tab); F2 add to playlist/history; F3 remove; F6 Bible tab; F7 Songs tab; F8 Announcements tab; F9 Bible search field (since 2018-03); Ctrl+M manage database; Ctrl+T settings; Ctrl+Q quit; Ctrl+N/E/C/D new, edit, copy, delete song; Ctrl+S save and Ctrl+Q cancel in the song editor; Ctrl+I import and Ctrl+X export in the database manager; Ctrl+Del removes a schedule item (2.0 beta, was F3); Ctrl+Shift+B and Shift+F5 are also registered shortcuts.
- Open PRs #63 (2021, XML over HTTP for vMix) and #80 (2026, web server with Qt WebSockets, `httpserver.html` page for OBS browser sources) add web output; neither is merged.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)
- No NDI, alpha key or SDI. The coloured rectangle option in `master` is aimed at chroma keying. The unmerged web-server PR targets OBS browser sources.

### Timers and messages
- No countdown timer or clock. "Show clock on the projector screen" is an open request (#44). Announcements act as free-text messages.

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)
- None found.

### Cloud, sync and collaboration
- No accounts or cloud sync. Online modules: from the Manage Database dialog the program downloads a list from `softprojector.org/bibles/bible.xml`, `songbooks/songbooks.xml` or `themes/themes.xml` and lets the user pick items to download and import. The site also offers the same items as manual zip/`.sps` downloads (songbook modules in Czech, English, German, Russian and Slovak; Bible modules; backgrounds).

### Import/export and backup
- Songbooks: `.sps` import and export; the help recommends exporting a copy before updating the program.
- Bibles: `.spb` import/export and Unbound Bible text import.
- Themes: `.spt` import/export.
- All data is one SQLite file, `spData.sqlite`, so backup is a file copy. On Windows installed under `C:\Program Files` the file goes to `C:\ProgramData\SoftProjector` (older systems: All Users Application Data); otherwise it sits next to the executable. The open PR #82 would use the per-user app data directory on Linux when the install directory is not writable. Request #55 asks to move it to the home folder.
- Import of EasyWorship, OpenSong or other formats: not found. An external tool (`cjb-tech/softprojector-to-holyrics`) converts `.sps` files for another program, mentioned in issue #71.
- Printing: current Bible chapter, song (preview or edited), announcement, and the schedule.

### App, settings and languages
- Interface languages (dynamic switch, no restart): English, Russian, German, Czech, Ukrainian, plus Armenian since 2.2. SourceForge lists English, Czech, German, Russian and Ukrainian. Help pages exist in English, German and Russian.
- Settings dialog: the source has separate settings widgets for general, common, Bible, songs, announcements, passive (no-text) and picture slideshow settings, with separate Bible settings per version shown.
- Windows installer (NSIS) with languages English, German, Romanian, Russian, Ukrainian; a portable zip; Mac DMG/zip; source zip. Splash screen at start.
- Single window with three prepare tabs (Bible, Songs, Announcements) plus Pictures and Media tabs, a preview area and a live area. The 1.x help describes it as a "prepare area" and a "live area".
- Requirements: no minimum stated ("successfully built and tested on Linux (Fedora), Mac and Windows XP, Vista, 7"). Dual-monitor use is recommended.

### Licensing and pricing
- GPL-3.0, free, no tiers, no registration. A donate link (PayPal) is in the app and on the site.

## Innovative ideas

1. **Bibles maintained for parallel display.** The team keeps three Bibles (KJV, Russian Synodal, Ukrainian) with verse correspondence so they line up side by side. Up to 6 versions can be active, 3 on one screen.
2. **Automatic chorus repeat and song endings.** The chorus is repeated after each verse automatically, with eight song-ending options.
3. **Per-song private styling.** A song can carry its own alignment, font, colours and background, overriding the theme.
4. **Song counter.** Each song records how many times it was shown and when.
5. **Bible history list.** Verses sent live are added to a history list automatically, for quick recall.

## Tech stack

### Confirmed
- Language and UI: C++ with Qt Widgets. `src/softProjector.pro` (SVN r647, 2014) lists `QT += core gui widgets network sql qml quick printsupport multimedia`; every dialog has a `.ui` file; the About page says "written in C++ with Qt libraries".
- Qt versions: 2.0 was built with Qt 4.8 ("You will need Qt 4.8.x" on the download page); 2.1 moved to Qt 5; the 2.2 Windows zip contains `Qt5Core.dll`, `Qt5Gui.dll`, `Qt5Widgets.dll`, `Qt5Quick.dll`, `Qt5Qml.dll`, `Qt5Multimedia.dll`, `Qt5Sql.dll`, `Qt5Network.dll`, `Qt5PrintSupport.dll`, `Qt5Svg.dll`, built with MinGW (`libgcc_s_dw2-1.dll`, `libstdc++-6.dll`, `libwinpthread-1.dll`; the Qt5Core string reads "Qt 5.9.1 ... GCC 5.3.0", 32-bit). A crash report in issue #71 also names Qt5Core 5.9.1.0.
- Output rendering: the audience window is a `QQuickView` (`projectordisplayscreen.cpp`) loading `DisplayArea.qml`. The QML stacks a `VideoOutput` fed by a `MediaPlayer`, two background `Image` items and two text `Image` items; transitions are `NumberAnimation`s on opacity or x/y with a 500 ms `tranTime`. Text is drawn to images by C++ (`imagegenerator.cpp`, `spimageprovider.cpp`) and handed to QML. The Windows build ships ANGLE and software OpenGL (`libEGL.dll`, `libGLESV2.dll`, `opengl32sw.dll`, `D3Dcompiler_47.dll`).
- Video playback: Qt Multimedia. 2.0 used `QMediaPlayer` and `QtMultimedia 5.0` QML types and relies on installed system codecs; the 2.2 Windows build includes `mediaservice/dsengine.dll` (DirectShow) and `qtmedia_audioengine.dll`. In the Qt 6 branch the media code uses `QMediaPlayer::PlaybackState` and a vendored copy of `QMediaPlaylist` in `3rdparty/` (removed from Qt 6), and `multimediawidgets` is added to the `.pro`.
- Storage: SQLite through `QSqlDatabase` ("QSQLITE"), a single file `spData.sqlite`. Tables created in `main.cpp`: Announcements, BibleBooks, BibleVerse, BibleVersions, Media, Settings, SlideShows, Slides (images stored as BLOBs: full, small, preview), Songbooks, Songs (including per-song settings and a background BLOB), ThemeData, Themes. Database version is `PRAGMA user_version = 2`; the program refuses to start with a different version. A unicode-patched SQLite (`sqlite3_unicode.c`, `sqlite3u.dll`) was built for 1.x so that case-insensitive search works for Cyrillic (SVN `sqlite/README.SQLITE.txt`).
- Networking: `QNetworkRequest` to fetch module lists and files from `softprojector.org` (HTTP, no TLS in the code). No remote control server in released code.
- Packaging and updates: NSIS installer script (`release/softProjector.nsi`, MUI2, multi-language, requires admin, installs to Program Files); portable zip; Mac DMG/zip; source zip. No auto-updater found.
- Translations: Qt Linguist `.ts`/`.qm` files for cs, de, hy, ru, ua.
- Source hosting and build: SVN on SourceForge to 2015 (647 revisions), then GitHub (`master`, `v2.1`, `v2.2` tags, 92 commits on the default branch, 8 contributors with `vladozar` at 74 commits). Build is qmake; the README gives only a `windeployqt` command. PR #82 adds Linux CI and an RPM spec (not merged).
- Repository facts on 2026-12-03: 64 stars, 46 forks, 39 open issues and PRs, language C++, latest push 2025-09-16.

### Inferred
- Qt 6 target: `master` includes Qt 6 migration commits and open PRs mention Qt 6.10 and 6.11.1 on Fedora and Ubuntu 24.04 CI, so the unreleased build targets Qt 6 on Windows, macOS and Linux. Whether the Qt 6 build is usable on all three is unclear: issues #76 and #78 (2026-03) report compile errors, and PR #79 fixes Qt 6 crashes in the Settings dialog and Media tab.
- Windows support floor: the shipped Qt 5.9.1 build runs on Windows 7 and later (Qt 5.9 supports Windows 7+). A user reported it ran on Windows 11 only in Windows 7 compatibility mode and crashed intermittently (issue #71).
- Rendering approach: because each slide is rasterised in C++ and animated as an image in QML, the output is a pixel-fixed bitmap scaled to the screen rather than live text layout. This explains the reported cut-off and black-bar bugs.
- Mobile/remote: none shipped, so no remote protocol exists.

## Usage and reach (SourceForge statistics)
- Total downloads on SourceForge from 2010-01-01 to 2026-12-01: 58,042. By OS: Windows 38,133; unknown 9,821; Macintosh 7,154; Linux 1,683; Android 1,204; BSD 1. Top countries: Ukraine 1,737, Russia 1,335, United States 808, India 783, Germany 427, Moldova 350, Belarus 245, Armenia 140.
- Recent rate: roughly 130 to 320 downloads per month between January 2024 and November 2026.
- GitHub release downloads (counts on 2026-12-03): v2.1 total 48,943 (installer 32,206, Windows zip 9,978, Mac DMG 6,759); v2.2 total 2,382 (installer 1,012, Windows zip 776, Mac zip 594).
- User comments on SourceForge are positive and informal ("lightweight, portable, multi-language"). A third-party page (ilovefreesoftware.com) describes it as a free Bible presenter for Linux, Windows and Mac and says only a Russian Bible ships by default.

## Sources
- https://sourceforge.net/p/softprojector
- https://sourceforge.net/rest/p/softprojector
- https://sourceforge.net/projects/softprojector/rss?path=/
- https://sourceforge.net/projects/softprojector/best_release.json
- https://sourceforge.net/projects/softprojector/files/stats/json?start_date=2010-01-01&end_date=2026-12-01&period=yearly
- https://sourceforge.net/projects/softprojector/files/version_2/releaseNotes.txt/download
- https://sourceforge.net/projects/softprojector/files/version_2/Readme.txt/download
- https://sourceforge.net/projects/softprojector/files/DevelopeAndTest/Readme.txt/download
- https://sourceforge.net/rest/p/softprojector/bugs/ and https://sourceforge.net/rest/p/softprojector/feature-requests/
- https://sourceforge.net/p/softprojector/code/ and https://sourceforge.net/p/softprojector/code/646/
- https://sourceforge.net/projects/softprojector/reviews
- https://svn.code.sf.net/p/softprojector/code/ (src/softProjector.pro, src/main.cpp, src/softprojector.h, src/settings.h, src/song.h, src/bible.h, src/schedule.h, src/theme.h, src/DisplayArea.qml, src/managedata.h, src/moduledownloaddialog.cpp, src/help/*.html, release/softProjector.nsi, release/Readme.txt, sqlite/README.SQLITE.txt)
- http://softprojector.org/ (index, features.html, download.html, devel.html, contact.html, download_mod_bible.html, download_mod_songbooks.html)
- https://web.archive.org/web/2014/http://softprojector.org/
- https://github.com/SoftProjector/softprojector (repository, releases v2.1 and v2.2, commits, tree, branches, README)
- https://github.com/SoftProjector/softprojector/pull/60, /67, /63, /73, /79, /80, /81, /82, /84
- https://github.com/SoftProjector/softprojector/issues/43, /71, /83 and the issue list (#1 to #83)
- https://github.com/SoftProjector/softprojector/releases/download/v2.2/SoftProjector_2.2_Win.zip (file list and Qt5Core version string only)
- https://ilovefreesoftware.com/?p=121821
- https://github.com/esraell/SoftPresenter (import notes, from the starting context)
