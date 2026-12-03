# OpenSong

OpenSong is a free, open-source desktop application for managing song lyrics and chords (lead sheets) and for projecting songs, Bible passages, custom slides, images and external presentations in church and similar services. It was started by Sean Lickfold (the first-listed SourceForge admin, "sklic", is apparently the same person) and is now maintained by a small volunteer team (SourceForge admins `sklic`, `sva-de`, `swampcat`, `vwout`; earlier contributors include `atuin2`, `joshcoley2000`, `ngoonee`, `pvbeem`). It is not a company product; the country of the developers is not stated in the sources used. It is licensed under the GNU General Public License v2 (GPLv2) and is free of charge (donations accepted). It runs on Windows (32-bit application, Windows 7 and later per the website), macOS (10.13 and later; Intel and Apple Silicon), and Linux (amd64 and 32-bit Raspberry Pi/armhf). The SourceForge project was created on 2004-05-05 and the first file release listed there is 0.9.5 (2004-05-11); the changelog records earlier 0.7.x/0.8.x builds. The latest published installer is **V3.4.8 Beta, released 2021-06-01**; the source repository is still active (trunk revision r1851, 2026-11-24) and carries an unreleased changelog block with newer features, and the project page warns that 3.4.8 and earlier do not run on macOS 26 (Tahoe). Researched on 2026-12-03 from opensong.org, SourceForge (project page, file listing, news, ticket REST API, SVN source tree and changelog), the opensong.org GitHub site repository, an archived copy of the old manual, and third-party pages listed under Sources.

## Development history

Release dates come from the SourceForge Files area (folder "Modified" dates). Feature text comes from the project's `changelog.txt` (SVN trunk), the V3.0.1 `Readme.txt`, and the V3.4.8 `README.md` release notes. Version names after V3.4.8 exist only in the changelog; no installers for them are in the Files area.

| When | Version | What landed |
|---|---|---|
| 2004-05-05 | SourceForge project created | Project registered on SourceForge (REST metadata: creation date 2004-05-05). Source copyright headers in the file-format specs read "2003-2009 Sean Lickfold". |
| 2004 (undated builds) | 0.7.3 – 0.8.1 | Printing of categorized and alphabetical tables of contents (0.7.3); presenter preview in the helper window (0.7.4); scripture support (0.7.5); timed loops (0.7.6); per-song background override by file name and "strip footer" setting (0.8.0); the `A` key opens an alert shown bottom-right, a default background image is bundled (0.8.1). |
| 2004-05-11 – 2004-05-26 | 0.9.5, 0.9.6, 0.9.6b, 0.9.7 | Slide styles (body/title alignment, per-song/slide/scripture styles with background and fonts), thumbnail picture chooser, Song/Set/list formats moved to XML (0.9.5); startup version check, blank slides between set items, choose control vs presentation monitor, drag-to-reorder set items (0.9.6). |
| 2004-07-27 | 0.9.8 | Rewritten scripture module (XML Bibles, paraphrases, NLT and MSG added); Logo mode; **import from CCLI SongSelect** via the Import button; Freeze mode; `c` jumps to chorus and `1`–`9` to verses; `k` black screen; full-screen option in the helper; subtitle can show copyright instead of author. |
| 2005-08-28 | 0.9.9 | Set list printing, proxy settings, Settings > Load Module for downloaded Bibles, configurable documents folder (for example a network share), image chooser with folders and thumbnail cache. |
| 2006-03-14 – 2007-05-08 | 1.0 Beta 2 through 1.0.2 (baselevels 8–17) | Seven builds from 1.0 Beta 2 (2006-03-14) to 1.0.2 (2007-05-08): scripture search and picker fixes, UTF-8 and non-ASCII fixes, HTML export tagged UTF-8, sticky song-folder selection, lead sheets print presentation order, scripture index creation on module install.  |
| 2007-08-06 – 2007-08-25 | 1.1.1, 1.1.2 (1.1.0 in changelog) | New FolderDB folder cache; set export that copies a set and its songs to another folder (contributed by `atuin2`); the CCLI import was disabled because CCLI's site had changed. |
| 2007-10-09 – 2007-10-11 | 1.2.0, 1.2.1 | New scripture picker and search windows, debug/logging preferences, set export creates `Songs` and `Sets` folders, Linux `.tgz` build (docs report it working on Kubuntu 6.10/7.04), elision macron character. |
| 2007-12-23 – 2008-02-10 | 1.3 Beta 1, 1.3 Beta 2 | Splitter in the song picker, folder column in the picker, citation format fixes ("Genesis 1:1", "Genesis 1"). |
| 2008-12-23 | 1.4 | Czech, Polish, Slovenian translations; song activity log export and merge; search ignores punctuation. |
| 2009-02-21 – 2009-12-12 | 1.5, 1.5.1 | Image slide type, max characters per slide when inserting scripture, copy/paste of set items, Hungarian translation (1.5); portable mode (`--portable`), Linux `.deb` creation script, more translations (1.5.1). |
| 2010-02-15 – 2011-02-04 | 1.6, 1.6.1, 1.6.2 | Scripture lookup from the File menu at any time, copy scripture to clipboard, partial book names and abbreviations, two Bible versions for the same verse, start presentation from a chosen set item, Russian/Italian/Portuguese-BR updates; corrupted-preferences repair dialog (1.6.2). |
| 2011-12-11 | 2.0 Beta 1 | New **External slide type**: live control of PowerPoint and OpenOffice/LibreOffice Impress, VideoLAN (VLC) media playback, and launching any application; import of presentation slides as images; colour coding of slide/verse types in set list and helper; `F1`–`F15` jump straight to songs. |
| 2012-07-15 | 2.0 Beta 2 | **Automation API**: REST over HTTP plus WebSocket for remote control and status; VLC integration reworked (RC interface); embedding of presentation and media items in sets; snapshotting moved to a low-priority thread. |
| 2012-11-03 | 1.7 | Tab-stop fixes, snapshot (image export) of presented slides, forced 4:3 preview, next-slide preview in the presentation helper, CCLI number reporting fix. (Maintenance release of the 1.x line published after 2.0 Beta 1.) |
| 2013-05-22 – 2014-03-30 | 2.1 RC1, 2.1, 2.1.1, 2.1.2 | Linked songs (adding one song adds its links), song search in the picker, API load/present actions for songs and sets, Linux rendering and UI fixes, Inno Setup based Windows installer; WebSocket handshake changed so write actions require the authenticated REST API. No "2.0" final folder exists on SourceForge; 2.1 (2014-01-28) is the first non-beta 2.x. |
| 2014 – 2017 | (no installers) | Development continued in SVN branches (for example `bi-lingual` 2016-12-18, `external-rendering` 2017-03-10). |
| 2018-08-17 – 2018-09-17 | 2.2 Beta 1, 2.2.7 | Nested custom styles ("Change style to this"/"Revert to previous style"), bilingual songs (second language in a different style when a section name ends with `L`), external renderers (a server can modify or render slides), configurable maximum API connections (default 25), memory-leak fix in the REST API, Windows installer 2.2.7 and a macOS DMG (V2.2.3-1075), Traditional Chinese translation, 16:9 preview option, scriptures in a `Scripture` folder inside the documents folder, close-by-double-click option. |
| 2019-10-04 – 2019-10-17 | 3.0.0, 3.0.1 | macOS-only interim release as a 64-bit app for macOS Catalina (support files moved inside the app bundle), HiDPI/Retina updates, GTK3 support code for Linux, empty lyric line as slide change option, negative top/bottom margins, restore presentation window position when a monitor is reconnected, `--profiler` command-line option, reload last set and song folder on startup, right-click menu in song list. 3.0.1 fixed storing the song location in a set. A 2019-12-07 news post gave a workaround for a hang in the Mac "Print to PDF" dialog. |
| 2020-12-28 (news dated 2020-12-31) | 3.4.0 Beta | **NDI output** (1920x1080 source mirroring the presentation), **slide text written to `VMixOpenSong.xml`** for vMix lower thirds, native 64-bit Linux build, first Raspberry Pi (32-bit) build, Apple Silicon build (without NDI), Bible handling changes (Bible name read from the file; indexes written to a `Scripture` folder in the user's storage folder). The "3.4" number was chosen because interim builds used by the developers' churches had already used 3.1–3.3. |
| 2021-01-15 – 2021-06-01 | 3.4.1 – 3.4.8 (all "Beta") | 3.4.1: faster menus, wider buttons, Swedish update, macOS releases as packages (revision 1426 of the `APIv2` branch). 3.4.2: Windows-only technical fix. 3.4.3: logo mask taken from PNG alpha, print fixes, optional no-hyphenation in HTML export. 3.4.4: word-wrap fix, presentation window reverted to a normal document window so Zoom screen sharing can see it. 3.4.5: crash when moving songs between folders. 3.4.6: macOS search hang and accented-character search. 3.4.7: custom slide editor controls, invalid-picture crash, macOS version display. 3.4.8 (2021-06-01, r1457): macOS universal binary (Intel and Apple Silicon); NDI runtime for macOS downloaded separately; NDI library V4.6.2; reworked verse-specific background UI. |
| 2021-09-02 | trunk reorganised | Old trunk tagged as `trunk_at_2021-09-02_r1468`; the Xojo "API 2" line (`branches/swampcat/APIv2`) became trunk by r1491 (2022-08-24). Changelog entries 3.4.9 (r1475), 3.4.10 (r1485) and 3.4.11 (r1490) exist but no installers were published. |
| 2021–2022 (changelog only) | 3.4.9 – 3.4.11 | Song and set list splitter with remembered width and double-click reset, preferences file moved to `~/Library/Application Support/org.opensong.opensong` on macOS, improved logo-mask handling, printing fixes (3.4.10); **print to PDF** from the Print window, regrouped Main Settings, text-only current-slide output (3.4.11). |
| 2022-08 – 2026-11 (changelog only, unreleased) | block after 3.4.11 | Dark-mode UI following the system theme; custom colour dialog with transparency and palettes; multi-select backgrounds list; NDI library updated to 5.6.0 and then **6.0.0** and loaded via `libndi.so` on Linux; NDI no longer enabled by default; speaker notes and animation steps from PowerPoint/Impress; background images in a separate configurable folder; Ctrl+Alt+1/2/3 to start a set in single/dual/preview mode; ICU locale-aware song search and sorting; REST fixes (`/set/present`, `/song/present` slide index, `countblanks`); macOS 26 start-up race condition fix; Linux storage-folder dialog fix; VLC parameter removal for Wayland; multi-language colouring in editors. |
| 2025-08 | Support tickets | Debian 13 install of the `.deb` fails because it depends on libraries (libsoup2.4, libwebkitgtk-3.0) that Debian 13 removed (bug #507, linked to #356); a developer replied they would check whether a new Linux package could be provided. |
| 2025-08-22 / 2026 | Notices | SourceForge Files `README.md` (2025-08-22) and the project page state that 3.4.8 and earlier are not compatible with macOS 26 (Tahoe) and ask users to wait for a new release. |
| 2026-10 – 2026-11 | trunk r1842 – r1851 | Latest commits: dark-mode `AppearanceChanged` handling (r1842), Linux `UnicodeModes.Codepoints` fix (r1843), bilingual separation-mark bugfix and time-signature translation in lead sheets (r1845–r1846), path-separator fix for file extensions (r1849, 2026-11-07, by `sva-de`), branch merge (r1851, 2026-11-24, by `swampcat`). The Xojo project file in trunk declares `RBProjectVersion=2026.03`. |

### Patterns

- **Cadence:** bursts of activity rather than a steady schedule. About 20 SourceForge release folders in 2004–2008, one to three a year through 2014, a gap of four years in published installers (2014-03 to 2018-08), then 3.0.x (2019), the 3.4 betas (Dec 2020 – Jun 2021), and no installer since 2021-06-01 despite continued commits through 2026-11.
- **Beta labels:** the SourceForge folders for 3.4.0–3.4.8 are all named "Beta"; the project never published a stable 3.4. The 3.0 line was an interim macOS-only release; 2.0 only exists as two betas, then 2.1.
- **Direction:** from lyric/chord printing and basic projection (2004–2008), to scripture, styles and external applications (2009–2012), to a remote-control API (2012), bilingual and external rendering (2016–2018), then OS compatibility (Catalina 64-bit, Apple Silicon, GTK3, Raspberry Pi) and broadcast integration (NDI, vMix XML, OBS text file) in 2020–2021. Later work is maintenance and OS adaptation: dark mode, macOS 26, Wayland, NDI 6.
- **Recurring fix themes:** non-ASCII/Unicode handling in file names, search and Bible indexes (UTF-8, macOS decomposed Unicode, Turkish characters); multi-monitor and full-screen behaviour on Linux and Windows; macOS code signing, notarisation and Gatekeeper; printing and print preview; Bible indexing speed and Zefania XML tolerance; crashes with missing folders or images.
- **Ownership:** founder Sean Lickfold wrote the original program (his 2008 blog post says he started it after trying other tools and wanted chords plus projection). Maintenance later passed to contributors (`swampcat`, `vwout`, `sva-de`, `JRC`/`joshcoley2000`, `pvbeem`, `atuin2`, `gerritp`, `timhowarduk`, etc.), all unpaid; a 2021 SourceForge reviewer noted that "no one is getting paid to work".
- **Toolchain change:** the code base was moved from REALbasic 5.5 (`trunk-V1.0-REALbasic5.5` branch), through Xojo/RB 2008–2013, to **Xojo API 2** from 3.4 onward (the downloads page says 3.4+ needs a compiler that supports API 2, Xojo 2020r1 or newer suggested).
- **Controversies:** none found. Two recurring user complaints in reviews and tickets are the age of the UI and gaps in documentation. The CCLI SongSelect import was disabled in 1.1.0 (2007) because CCLI's site changed, and the current docs again describe it as broken, with the repair "delayed for an indefinite amount of time".
- **Platform support limits:** Windows remains a 32-bit app; Linux packages track older Debian/Ubuntu libraries; macOS 26 is unsupported at the time of research.

## Features (current version)

"Current version" means the latest published build, V3.4.8 Beta (2021-06-01). Items that only exist in the source changelog (no installer) are marked **(trunk, unreleased)**. Everything is free; there are no paid tiers.

### Service planning / playlist (Sets)

- A **Set** is an ordered list of items stored as an XML file in the `Sets` folder: songs, scripture passages, custom slide groups, image slides, style changes, and external items.
- Set item types (Set File Format spec): `song`, `scripture`, `custom` (text, optional timed `seconds` and `loop`), plus image, style and external items in the editor.
- Items are added with a green "+" for a new set, then "New Items" > Song/Scripture/Slide; adding multiple songs in a row without the picker closing.
- Reorder by dragging, copy/paste items, rename, delete, export. Notes per item appear in the presentation helper.
- **Style items:** "Change style to this" and "Revert to previous style" can be nested to any depth.
- **Insert blank slides between set items** (option; blank takes the style of the previous or next slide).
- **Linked songs:** a song can list linked songs that are added automatically with it (optional prompt).
- **Set export:** copies the set file and all its songs to a folder (for example a USB stick) as `Sets` and `Songs` folders.
- **Set list printing** ("Order of Service" report): items drawn as simple text; custom slides printed with contents; per-slide checkbox to exclude from the set list.
- Options to reload the last used set and song folder at startup; start mode (Songs or Sets window).
- Start a presentation from a specific set item.
- Live insertion: during a presentation, `Q` adds a song and `S` adds a scripture on the fly (inserted after the current item).

### Songs and lyrics

- Songs are XML files in a folder hierarchy under `Songs`; "(All)" and "(Main)" virtual folders; folders can be created, deleted; songs can be copied, moved, renamed, deleted.
- Song fields: title, author, copyright, presentation order, hymn number, capo (with print flag), tempo, time signature, CCLI number, theme, alternate theme, three user-defined fields (renameable), key, "aka" (alternate title), key line, lyrics, linked songs, and a per-song style/background override.
- Lyrics editor markup: lines starting with a space are lyrics; lines starting with `.` are chords; `[V1]`, `[C]`, `[B]`, `[P]`, `[T]` (verse, chorus, bridge, pre-chorus, tag) section markers; comment lines (printed on lead sheets but not presented); `||` forces a slide break inside a section; column break and page break markers for printing; an optional empty lyric line as slide break. Helper buttons insert prefixes automatically.
- **Presentation order**: any sequence such as `V1 C V2 C B C`; repeated sections supported; section names are matched case-tolerantly.
- Search: song picker with live filter, "Find" across all song text (ignores punctuation), search by title/AKA, title, lyrics, author, catalog, theme and CCLI number; search and sort use ICU locale rules (settings in General > System).
- **Bilingual songs:** a section marker with `(L)` or a section name ending with `L` renders every second line in a separate style (colour, size 10–200%) (since 2.2).
- Hyphenation of long words is available in HTML export; elision macron character supported.
- Song activity log: records songs shown in presentations for CCLI-style reporting; view, filter by date, search, export to file and merge exported logs.
- Print: lead sheets with fonts for each element, page size and margins, columns, regular chords, capo chords, option to hide regular chords, print presentation order, print a whole set's songs, print to PDF (3.4.11, source), HTML export with style dialog, categorised and alphabetical table-of-contents reports.
- Song CCLI import: in-app "Import" from SongSelect exists but is documented as broken (CCLI changed its site); a separate Windows tool, **OpenSong Import v1.3** (Delphi source included), converts CCLI SongSelect export files and other formats.
- Song and set files created by OnSong can be read (UTF-16 byte mark handled since 2.1).

### Chords and music

- Chords are written on `.` lines above lyric lines; **automatic transposition** to any key in half-step amounts, choosing sharps or flats.
- **Capo:** a capo position per song; "Print capo chords" prints regular and capo-adjusted chords together; option to hide the regular chords.
- Key, tempo and time signature are stored per song; lead sheets print them in the header (time signature display translated in trunk).
- German-style chord names (`H` for B, `B` for Bb) available in the German language file (disabled by default).
- Chord display for the audience is possible by presenting with chord lines (the site says "chord and lyrics presentation for audience and musicians").
- No MIDI, tablature or Nashville number support (a Nashville Number System request has been open since 2024-06-12; the language file contains a `midi_img` icon only).

### Bible / Scripture

- Bibles are XML files in the **OpenSong Bible format** (`<bible><b n=""><c n=""><v n="">`), any W3C encoding, UTF-8 recommended. **Zefania XML** Bibles are also loaded (and a `bnames.xml` book-name table maps names; Zefania notes, grammar notes and cross references are suppressed in 3.4.x). Install by copying a file to `OpenSong Scripture` (or a `Scripture` folder in the storage folder) and let OpenSong index it; Bible full-text indexes are written next to the Bible or in the user's `Scripture` folder.
- Only the KJV ships with the application; others come from the downloads page (KJV, Chinese Union Version, Portuguese Almeida, Tagalog 1905, German translations, Spanish NVI/LBLA/RVR1960, Polish Nowe Przymierze NT, Turkish Kutsal Kitap 2001, plus Zefania collections of "over 200 Bibles and religious books in 63 languages"). Modern copyrighted translations (for example NIV 2011) must be obtained and converted by the user; SourceForge reviewers and a 2025 forum thread ask for such downloads.
- Scripture picker (Set mode) with book lists, free-text reference lookup (partial book names, abbreviations, `Ge 1:4b`, `2. Pet`, ranges with various dashes, separators `: , ; .`, verses over 100), full-text search, **two Bible versions for the same verse**, copy to clipboard, "verses per slide" and **maximum characters per slide**, verse paragraph or per-verse format; scripture lookup available from the File menu and during a presentation (`S`).
- Bible name identifier shown in version pop-up, references and slide subtitles.

### Slides and presentations (PowerPoint / PDF / Keynote)

- **External slide type** (since 2.0 Beta 1): runs Microsoft **PowerPoint** (or the PowerPoint Viewer) and **OpenOffice/LibreOffice Impress** under live control, with preview in the helper; step through animation clicks with `Space` / `Shift+Space` or mouse clicks on the current-slide preview; speaker notes shown in the helper (trunk, unreleased). Windows uses OLE/DCOM automation (a `MSOfficeAutomation` plug-in is needed to build).
- Presentation files can be **imported as images** into an Image slide (snapshots of each slide).
- Embedding of presentation files in the set; optional link instead of embedding images.
- No PDF import, no Keynote support found in the documentation or source tree.
- **Custom slides:** text slides with a slide group name, title, subtitle, notes, optional `seconds` and `loop`; transitions "Use transition" checkbox; per-slide style override.
- **Timed loops** (since 0.7.6) for announcements and Q&A slides, with per-slide seconds.
- **Image slides:** one or more images, resize to fit screen or fit body area, keep aspect ratio, JPEG quality/compression, background-only (show background instead of verse text).
- **Style/background per verse:** images can be assigned to individual song sections (multi-select list, red highlight when a section no longer exists).

### Media (images, video, audio, backgrounds)

- Backgrounds: colour or image (jpg, gif, bmp, png) per style; images in the `Backgrounds` folder (default `Documents\OpenSong\Backgrounds`), a separate configurable Backgrounds root, image chooser with folders, thumbnails and last-folder memory; per-song and per-verse backgrounds; "strip footer" setting to crop watermarks.
- Video and audio are not played inside OpenSong. A **VideoLAN (VLC)** External slide launches VLC with command-line presets: video as wallpaper background (Windows, Direct3D desktop), fullscreen video on the presentation screen, and fullscreen DirectShow capture input (`dshow://`); URLs and MRLs allowed; manual parameter field; "wait for external application to finish". VLC is controlled over its remote-control interface.
- Any application can be started as an External slide (for example `ffplay`, a DVD player, a DMX controller) with optional wait-for-exit behaviour.
- A feature request for in-app images/videos during live presentation (opened 2025-03-14) is still open; a maintainer explained the editors cannot be reached from presentation mode.

### Live input (cameras, NDI, capture)

- No built-in camera or capture-card input. Capture video can only be shown by launching VLC with DirectShow parameters (Windows).
- **NDI receive** classes exist in the source, but the documented feature is NDI **output** (see below).

### Text styling and themes/templates

- Style editor with preview for fonts, sizes, bold, italic, underline, colour (with alpha), shadow, outline/border, alignment (left/centre/right; top/middle/bottom), margins (negative values allowed), tab stops, "fill" style, character spacing, separate title/subtitle/body areas and footers.
- Styles can be set globally, per song, per set item, via "style" set items, and as a one-time "override style". Scripture has its own default style.
- Subtitle options: author, copyright, hymn number; highlight chorus text; verse numbers in the title; descriptive subtitle info.
- "Themes" is a **metadata field** on songs (topic labels), not visual templates.
- Alert text: font, alignment and position settings; UTF-8 alert text via the API.
- Logo with PNG alpha mask (3.4.3), configurable logo image.

### Transitions and animations

- A single **fade transition** (since 0.9.3), on or off by default, with total time and number of frames; per slide setting Default/Yes/No. The language file warns that transitions depend on screen resolution and colour depth. Transitions on external presentation slides depend on the external program. A transition regression in 3.4.x is marked fixed in the trunk changelog.

### Audience output and multiple screens

- Three presentation modes: **single screen**, **dual screen** (control window plus Presentation Helper on one monitor and output on another), and **preview dual screen** (`Ctrl+1/2/3`; `Ctrl+Alt+1/2/3` in trunk to start the set from Song mode).
- Output modes: Normal (`N`), Black (`K`), White (`W`), Logo (`L`), Hidden (background only, `H`), Frozen (`F`), NDI source (`Z`).
- Monitor selection for the control and presentation monitors, default monitor mode, force 4:3 or 16:9 preview, native fullscreen on macOS, mouse cursor choices, window-position memory when a monitor is reconnected. Windows animation effects are turned off during presentation to reduce flicker.
- Mouse click on the presentation window advances slides; double-click can close (option); right-click on slide preview moves back.
- Snapshot export: saves each presented slide as an image with a filename pattern (`%N`, `%P`, `%s`, `%S`, `%T`, `%V`, `%y`...), optionally with a metadata XML file.
- A 2021 SourceForge reviewer reported that it handled more than two monitors when the church added streaming screens.

### Stage/confidence display

- No dedicated stage or confidence display. The **Presentation Helper** window serves the operator: slide list with title/ID/text columns, current-slide and next-slide previews (resizable; double-click divider fits both), slide colours by type, notes, mode buttons, action buttons (Alert, Add Song, Scripture, Full Screen). The audience output can also be chord lines because slides are drawn from the same lyric text.

### Remote control and mobile apps

- **Automation API** (REST over HTTP plus WebSocket), disabled by default, enabled in Main Settings > Automation API with a port and a single authentication key (HTTP Basic, one shared key, required for POST). Documented default port 8082 (the same page also says 8080 in one sentence). Maximum connections default 25 (hidden setting `rcserver@max_connections`).
- Endpoints (all documented as implemented): `GET /presentation/status`, `/presentation/slide[/list]`, `/presentation/slide/{id}` (raw XML), `/presentation/slide/{id|current}/preview` and `/image` (JPEG, width/height up to 4096, quality 0–100); `POST /presentation/slide/{next|previous|first|last|id}`, `/presentation/section/{next|previous}`, `/presentation/song/{id}`, `/presentation/song/current/{chorus|bridge|prechorus|tag|verse/verse:n}`, `/presentation/screen/{normal|black|white|hide|logo|freeze}` and toggles, `/presentation/screen/alert/message:text`, `/presentation/close`, `/presentation/slide/song` (insert a song with `folder`, `song`, `after`, `order`); songs: `/song/list`, `/song/folders`, `/song/{id}`, `/song/load/{id}`, `/song/present/{id}`; sets: `/set/list`, `/set/slide/{id}`, `/set/load/{id}`, `/set/present/{id}`; WebSocket at `ws://host:port/ws` with `/ws/subscribe/presentation` push notifications (unauthenticated, GET-only, no `wss`).
- Slide formats: `native`, `v2`, `vmix` (abbreviated: title, subtitle, body).
- No first-party phone or tablet app, no web remote UI. Third-party clients use the API: a **Bitfocus Companion** module (Elgato Stream Deck; the downloads page says it ships in the standard Companion distribution; the module repo `companion-module-opensong-api`, MIT, last pushed 2022-02-02, authored by outside contributors) and a Python **OpenSongViewer** client on GitHub (a song editor/viewer, not a remote).
- Keyboard remote: arrow keys (Down/Up slide, Right/Left section), letter keys for sections (`V`, `1`–`9`, `C`, `B`, `P`, `T`), `F1`–`F15` song jump, `Esc` exit, `Space`/`Shift+Space` for external animation steps (trunk).

### Broadcast and streaming (NDI, alpha key, OBS, SDI)

- **NDI output** (since 3.4.0): the presentation is sent as an NDI source of **1920x1080** in any of the three presentation modes and a dedicated "NDI source" mode. NDI SDK 4.6.2 in 3.4.8; trunk moves to 5.6.0 then 6.0.0. The NDI library is closed-source, bundled in the Windows (`Processing.NDI.Lib.x86.dll` in `OpenSong Libs`) and Linux (`libndi.4.5.1.so`) packages, and downloaded separately on macOS (3.4.8). Deleting the library removes NDI. In trunk NDI must be enabled in General Settings > Integration. Picture caches are enlarged when the screen is below 1080p to improve NDI quality.
- **vMix integration:** writes the current slide's title, subtitle and body to `VMixOpenSong.xml` on every slide change (folder configurable) for lower thirds.
- **Text File Output (OBS):** writes the current slide text to a text file (default name `OpenSongSlide.txt`) with selectable fields (lyrics, title, subtitle) and a field separator (none, return, space, comma, semicolon, vertical bar).
- No alpha/key output, no SDI/hardware output, no direct OBS plug-in found.

### Timers and messages

- **Alerts** (`A` key): a message shown on the output, aligned and styled in settings, cleared with an empty alert; also via API.
- **Timed loops** advance custom slides automatically.
- No countdown timer or stage message feature found.

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)

- **CCLI:** Church CCLI licence number setting, song CCLI numbers, activity log for reporting; SongSelect import in-app is broken (see Songs), the OpenSong Import tool handles SongSelect exports.
- **Bitfocus Companion / Stream Deck** via the REST API (see above).
- **vMix** and **OBS** text outputs; **NDI** for OBS/vMix/NDI Monitor.
- **PowerPoint**, **Impress**, **VLC**, arbitrary external applications (including DMX controllers or `ffplay` as documented examples).
- **External renderer** (hidden/advanced): server and port configuration so a separate program can modify the presentation, change individual sheets, render sheets to images, and add sheets during a presentation.
- Third-party song import utilities listed on the site: Andrew's OpenSong Utilities (Word/OpenOffice import), Jonathan's utilities (Songs of Fellowship, Bible downloads), Gospel Software (web service that imports OpenSong files). OpenSong files can also be read by other tools because the formats are published.
- No Planning Center, MIDI, DMX protocol, or ProPresenter import found.

### Cloud, sync and collaboration

- None. All data is local files in the user's storage folder; sharing is by copying the folder or a set export. The storage folder can be on a network share (documents folder setting). Portable mode keeps everything beside the application (`--portable` or `/portable`).
- A startup update check can be turned on or off (with proxy support); it only informs the user of a newer version.

### Import/export and backup

- Native XML formats for songs, sets, Bibles and settings (formats documented on opensong.org).
- Export: a single song or all songs, set export with songs, HTML export of songs (with style dialog), PDF print, slide snapshots, song activity log export.
- Import: CCLI SongSelect (broken in-app), Zefania XML and OpenSong XML Bibles, background images, OnSong-exported files (UTF-16), community song packs (French, Spanish 1,700+ songs, Hungarian 250+, Polish 875 + 299 + 322 + 607 songs, Slovak 400, Turkish).
- No built-in backup or versioning.

### App, settings and languages

- **Settings:** General Settings (storage folder, language, start mode, startup reload, activity log, proxy, Automation API, external renderer, user-defined field names, fonts, NDI, vMix, OBS text file, colour dialog, locale for search/sort, external application paths for PowerPoint Viewer and VLC); Presentation Settings (transitions, styles, subtitles, blank slides, alerts, monitors, logo, snapshot export, presentation control); Print Settings.
- **Languages:** 20 language files in the repository: Belarusian, Czech, Traditional Chinese, German, English, Spanish, Estonian, French, Italian, Hungarian, Dutch, Norwegian, Polish, Portuguese, Portuguese (Brazil), Russian, Slovak, Slovenian, Swedish, Turkish. Missing captions fall back to English. Translation is by editing a language XML file; there is a translators' mailing list.
- **UI:** a dark mode that follows the operating-system theme is in trunk (unreleased); the released UI uses the OS look with custom buttons and a classic Windows-style layout. Presentation helper has colour-coded slide types.
- **Shortcuts (examples):** `Ctrl+N` new song/set, `Ctrl+S` save, `Ctrl+P` print, `Ctrl+1/2/3` present in single/dual/preview, `Ctrl+F`/`Ctrl+G` find/find again (`Cmd` on macOS), `F5` present.
- Platforms: Windows 7+ (installer plus portable), macOS 10.13+ (signed, notarised package), Linux amd64 (`.deb`, `.tar.gz`; tested on Ubuntu 20.04 and Linux Mint 20) and Raspberry Pi 3B+ (armhf, Raspberry Pi OS Buster, Pi 4 with 4 GB suggested). Linux requires `libunwind8` and GTK3.

### Licensing and pricing

- **Free software, GPLv2.** No price, no accounts, no subscription, no ads in the application. SourceForge page has a Donate link; the old site had a donors page and ad support. Building from source needs a paid Xojo licence (the Xojo IDE is free to run and test) plus the Einhugur TypeLib plug-in and the NDI SDK for NDI.
- The NDI runtime is proprietary (Vizrt NDI AB) and shipped as a binary; the project says removing it yields a "pure" open-source build.

## Tech stack

### Confirmed

- **Language and IDE: Xojo (formerly REALbasic).** opensong.org installation page: "OpenSong is created using Xojo (formerly known as RealBasic)". `readme.txt` in trunk says the code is compatible back to RealBasic 2010r5.1. Trunk contains `OpenSong.xojo_project` (`Type=Desktop`, `RBProjectVersion=2026.03`, `MinIDEVersion=20150400`, `OrigIDEVersion=20220101`), `.xojo_code`/`.xojo_window`/`.xojo_menu` files, and `Scripts/BuildOpenSongTargets.xojo_script`. The downloads page says 3.4+ require the Xojo compiler supporting **API 2** (2020r1 or newer). History also shows a `trunk-V1.0-REALbasic5.5` branch and `rb2006` branch.
- **UI framework:** Xojo desktop controls with many custom classes (`SButton`, `SEditField`, `SFontCanvas`, `SStyleCanvas`, `SPagePanel`, `SSearchField`, `imSplitter`, `HalfSizer`), windows `MainWindow`, `PresentWindow`, `PresentHelperWindow`, `PrintWindow`, `ScripturePickerWindow`, etc. On Windows these are native Win32 controls, on macOS Cocoa (`macoslib`, 340 project items), on Linux **GTK3** (README: "OpenSong is a GTK3 application", `Platform/Linux/GTKLib` classes calling GTK/GDK via declares, `modGTK3` by Jim McKay from a Bitbucket repo; the `linux-gtk3` branch dated 2018-10-08).
- **Rendering engine for output:** Xojo's own 2D graphics: `PresentWindow` draws `Picture` objects; the code uses a picture cache, `SnapshotThread`/`SnapshotData`, `GraphicsX` helper module, `SlideStyle`, `StyleImage`, and `PresentationSlide`. Fonts, shadow and outline are drawn in code; the 3.4.8 README says the "border" attribute of text font "will significantly slow down" a Raspberry Pi.
- **Video playback:** none built in. `VideolanController` starts the VLC executable and talks to its remote-control interface through a `TCPSocket` "telnet" session (`m_telnet`, `is_playing` polling). PowerPoint control through `MsPowerPointHost`/`MsPowerPointPresentation`/`MsPPTViewPresentation`; Impress through `OOoPresentationHost`/`OOoImpressPresentation`/`OOoSlideShowListener`.
- **NDI:** `NDI.xojo_code` and `NDISenderThread.xojo_code` use Xojo `Soft Declare` calls to `NDIlib_initialize`, `NDIlib_send_create`, `NDIlib_send_send_video_v2`, `NDIlib_recv_create_v3` and related functions; `kDefaultFrameWidth = 1920`, `kDefaultFrameHeight = 1080`. `Frameworks/README.md` explains developers must add the NDI SDK libraries per platform (`x86_64-linux-gnu`, `arm-rpi4-linux-gnueabihf`, `aarch64-rpi4-linux-gnueabi`); the build script copies `libndi.so.6.3.2` and creates a `libndi.so.6` symlink (Linux), `libndi.dylib` (macOS). The macOS entitlements file includes network client/server and read access to `/.newtek/ndi-config.v1.json`.
- **Database/storage:** no database. XML files for songs, sets, Bibles (`OpenSongBible.xsd`), settings (`MainSettings`, `PresentationSettings`, `PrintSettings`, `Globals`, `bnames.xml`, `keyconfig.dtd`), `preferences.plist` handled by `plist`/`plistDict`/`prefsPlist` classes (`org.opensong.opensong` on macOS), Bible index files, and an activity log file. `FolderDB` caches folder scans.
- **Networking for remotes:** a custom HTTP and WebSocket server written in Xojo: `RESTServer`, `RESTSocket` (pool of `TCPSocket`s), `RESTHttpHandler`, `RESTWebSocketHandler`, `RESTResourcePresent/Set/Song/WebSocket`, with in-tree `Documentation.dokuwiki`. HTTP Basic with one key; WebSocket per RFC 6455 (hybi-10 compatible), no TLS.
- **Cloud backend:** none.
- **Packaging/updater:** Windows installer built with **Inno Setup** (docs: Inno Setup 5.5.2 (u) with ISPP; installer and application digitally signed; portable install bundled); macOS signed, notarised `.pkg` (3.4.1 onward) built with Xojo Build Automation (support folders placed in the app bundle Resources); Linux `.deb` and `.tar.gz` for amd64 and armhf built with Xojo Build Automation and a `LinuxInstaller` utility. In-app `CheckVerThread` performs a version check at startup (setting `version/@check`) with proxy support; there is no automatic update installer in the code or documentation.
- **OS requirements:** Windows 7+ (32-bit app; tested on Windows 10), macOS 10.13+ (3.4.8 universal, but not macOS 26), Linux amd64 and Raspberry Pi 3B+ with GTK3 and libunwind8. The Debian 13 bug (#507) lists `libsoup2.4` and `libwebkitgtk-3.0` as required packages of the `.deb`.
- **Other libraries and plug-ins:** Einhugur TypeLib plug-in (build requirement), `MSOfficeAutomation` plug-in (build requirement), `macoslib`, `MacOSLib` handling for Gatekeeper features, `SHA1_OS`, ICU for locale-aware sorting (the changelog cites ICU locales), Zefania and OpenSong Bible XML, StringSplitter by Harrie Hooie (credited in 2008).
- **Source control:** SVN on SourceForge (`/source/trunk`, `branches`, `tags`, `utilities`). Website source is a MkDocs Material site at `github.com/seansbox/opensong-org` (`mkdocs-1.6.1`, `mkdocs-material-9.5.48`, last push 2024-12-12).

### Inferred

- Slide transitions and text effects are done on the CPU with Xojo graphics; the language file's warning that transitions depend on screen resolution and colour depth, and the Raspberry Pi note on borders, suggest software rendering without GPU acceleration.
- The WebKitGTK dependency in the Debian package suggests the Linux build uses Xojo's HTML viewer (WebKit) for the help window, even though no HTML view is needed for output.
- Because the application is single-process with one `PresentWindow` and an NDI sender thread, NDI frames are produced from the same pictures that are drawn for the screen; the 1920x1080 constant and the "larger picture cache when output is smaller than FHD" changelog entry fit this.
- Windows being 32-bit is a consequence of the Xojo build target used (the build script comment says "Windows (32-bit only supported by OpenSong)"), possibly tied to the 32-bit NDI DLL and Office automation.
- The lack of a web or phone remote follows from the design choice, described in the API documentation, to expose an API rather than port the code to other platforms.

## Sources

- https://opensong.org/ (home page, feature summary)
- https://opensong.org/downloads/
- https://opensong.org/links/
- https://opensong.org/development/api/
- https://opensong.org/development/file-formats/
- https://opensong.org/development/building-an-installer/
- https://opensong.org/documentation/getting-started/
- https://opensong.org/documentation/installation/
- https://opensong.org/documentation/importing/
- https://opensong.org/documentation/exporting/
- https://opensong.org/documentation/opensong-on-linux/
- https://opensong.org/documentation/opensong-on-mac/
- http://web.archive.org/web/20131025074651/http://opensong.org/d/manual (archived manual index)
- https://github.com/seansbox/opensong-org (website source)
- https://sourceforge.net/projects/opensong/ (project page, ratings, reviews, macOS 26 note)
- https://sourceforge.net/projects/opensong/files/
- https://sourceforge.net/projects/opensong/files/OpenSong/ (release folder list)
- https://sourceforge.net/projects/opensong/files/OpenSong/V3.4.8%20Beta/README.md/download (3.4.x release notes)
- https://sourceforge.net/projects/opensong/files/OpenSong/V3.0.1/Readme.txt/download (changelog through 3.0.1)
- https://sourceforge.net/projects/opensong/files/README.md/download (macOS 26 notice)
- https://sourceforge.net/projects/opensong/best_release.json
- https://sourceforge.net/projects/opensong/reviews
- https://sourceforge.net/p/opensong/news/
- https://sourceforge.net/p/opensong/discussion/
- https://sourceforge.net/p/opensong/code/ and https://sourceforge.net/p/opensong/code/HEAD/tree/source/ and https://sourceforge.net/p/opensong/code/log/?path=/source/trunk
- https://svn.code.sf.net/p/opensong/code/source/trunk/ (changelog.txt, readme.txt, OpenSong.xojo_project, Build Automation.xojo_code, Scripts/BuildOpenSongTargets.xojo_script, OpenSong.entitlements, Frameworks/README.md, Classes/Utilities/NDI.xojo_code, Classes/Controllers/REST.xojo_code, VideolanController.xojo_code, OpenSong Languages/English, OpenSong Settings/Globals)
- https://svn.code.sf.net/p/opensong/code/source/tags/, .../branches/, .../utilities/ (directory listings)
- https://sourceforge.net/rest/p/opensong/ (project metadata) and https://sourceforge.net/rest/p/opensong/support-requests/, /feature-requests/, /bugs/ (tickets #356, #421 feature request "Multimedia Support in Presentation Mode", #507, 2026 print crash tickets)
- https://churchgoopensource.blogspot.com/2008/12/worship-software.html ("Why OpenSong?" by Sean Lickfold, 2008-12-23)
- https://www.e-n.org.uk/reviews/2022-09-free-musical-help (review listing; paywalled, only the summary was visible)
- https://github.com/bitfocus/companion-module-opensong-api (package.json, MIT)
- https://github.com/carlbeech/OpenSongViewer (third-party viewer, via GitHub API)
- https://alternativeto.net/software/opensong/about, https://toolradar.com/tools/opensong, https://gitnux.org/best/worship-song-software/ (listed in search results; used only as light context, no facts taken)
