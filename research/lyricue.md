# Lyricue

Lyricue ("The GNU Lyric Display System", originally "LDS") is a free, open-source lyrics and text projection program for second screens and projectors. It is aimed at church services, and the project site also names concerts and seminars. It is written and maintained almost entirely by one developer, Chris Debenham, who wrote it for Gosford Baptist Church (README: "created by Chris Debenham for Gosford Baptist Church"). The developer's country is not stated outright; Australia is inferred from the +1000 (Australian eastern) timezone in his Debian changelog entries, the Australian date formats and the site's list of users beginning with churches in Gosford, New South Wales. A second contributor, Clint Turner, wrote the Precue web front-end. There is no company behind it and no business model: it is free of charge. The licence is stated inconsistently across sources: the repository's `COPYING` file, `debian/copyright` and GitHub's metadata say GPL version 3, the C source headers say "GPL version 2 or (at your option) any later version", and Launchpad and SourceForge list GPLv2. It runs on Linux only (SourceForge also lists BSD) and needs X11, MySQL/MariaDB, Perl, GTK and Clutter; it is distributed as source and as Ubuntu PPA packages. The first release (version 0.1) is dated 10 September 2001. The latest upstream release is **4.0.13** (tag dated 2017-09-12; Debian changelog entry and website post dated 2017-09-14; GitHub release published 2018-08-17). Upstream is effectively discontinued: on 2024-12-01 the author published a post on lyricue.org titled "Move to Freeshow" saying there have been no updates for years, that he can no longer maintain the application, and recommending another product. The only upstream commits after 2017 are one on 2020-02-10 and two on 2025-10-07 (a build fix for recent Debian and a script to convert Lyricue exports to OpenSong files). Researched on 2026-12-03 from lyricue.org, the `cjd/lyricue` and `cjd/lyricue-android` GitHub repositories (the Lyricue repository was cloned and its source tree, NEWS, ChangeLog, `debian/changelog` and user guide were read), Launchpad, SourceForge, AlternativeTo, Linux Mint's software portal and the 2007 Linux Today interview excerpt.

## Development history

Dates come from three places that overlap: the `NEWS` file in the repository (versions 0.1 to 3.0.25, dates in dd/mm/yyyy), `debian/changelog` (versions 1.9 to 4.0.13, packaging dates, which are sometimes a day or two after the release) and the posts on lyricue.org. The Git history only starts on 2010-08-03 ("Initial import", converted from Bazaar/CVS), so earlier dates are from NEWS and the Debian changelog. Version numbers in the Debian changelog carry an epoch (`1:`) from 1.9.9 on and are shown here without it.

| When | Version | What landed |
|---|---|---|
| 2001-09-10 | 0.1 | Initial release as "LDS", the Lyric Display System. Base feature set, written in Perl. Per the 2007 interview it began in August 2001; the church had been using OpenOffice.org for lyrics, which the author found cumbersome when the worship leader changed songs mid-service. |
| 2001-late – 2002 | 0.2 – 0.19 | Preview mode and Bible verses (0.2); rewrite to Perl-GTK (0.4); editable fonts (0.5); verses in the GTK interface (0.6); tree-style on-screen playlist, 2 Bible verses per screen, keyboard control of the server (0.7); screen blank (0.8); changeable backdrops (0.10); changeable font colours, window decorations removed (0.11); song search by name, Bible verse wrapping (0.12); song import and printing the song list (0.13); imported into SourceForge on 2002-01-18, backdrop chooser (0.14); About dialog (0.15); applications menu, double-click to add song (0.16); images in the playlist, "Honourize" function, start of a Bible selector (0.18, 2002-05-06); socket-based communication instead of FIFOs, HTML server option, invert-lines option, clear-playlist menu (0.19, 2002-06-20). |
| 2002-07 – 2003-03 | 0.99, 1.0, 1.1, 1.1.1, 1.2 | 0.99 (2002-07-26): multi-select song list, splash screen, export, status bar, drag-and-drop to playlist, song-content search. **1.0 (2002-08-27)**: cleaned-up playlist, scrollable image lists. 1.1 (2002-09-26): re-orderable playlist, interface and server at different resolutions, background item in the playlist, config moved to `~/.lds/config` with per-user `images` and `backgrounds`. 1.2 (2003-03-25): sub-playlists, copyright info with presets, looping via `display:next_page:loop`, jump-to-page command, multiple playlists, duplicate/delete pages, an experimental Mozilla-based server, rough Xinerama support, a preferences dialog, ability to connect to a remote server. |
| 2004-05-02 | 1.9 | **Renamed Lyricue.** GTK2/Glade2 interface, server based on GnomeCanvas2, graphical error reporting, a rewritten install script that also upgrades, spell-checking, screen transitions, text shadow, user access controls. The Debian changelog starts on 2004-06-27 with "Initial release" of 1.9, followed by dated `1.9.1cvs`/`1.9.2cvs` snapshot builds through March 2005 (11 of these entries are by a second packager, Tobias Gehrig, covering German translation and umlaut fixes in September 2004), a `lyricue_remote` utility on 2005-02-17 and Sword Bible support on 2005-03-16. |
| 2005-03 – 2007-05 | 1.9.2 – 1.9.7 | 1.9.3 (2006-06-19): Bible Navigator, UTF-8 for Bibles and communications, per-song audit switch. 1.9.4 (unreleased): running interface/server/database on separate machines, import of CCLI SongSelect and OPW songs, text colours linked to backgrounds, Spanish translation. 1.9.5 (2007-04-20): text at top, centre or bottom of the screen. 1.9.6 (2007-07): drag-and-drop images. 1.9.7 (2007-11-12): SQLite fixes, "Add Directory" for whole image folders, screensaver disabled while the server runs. A Linux Today interview was published on 2007-09-12. |
| 2008-10 | 1.9.8 | Aspect-ratio fixes for images, many Bible fixes. |
| 2009-06-09 – 2009-07-01 | 1.9.9, 1.9.10 | **New Clutter-based server with OpenGL-accelerated transitions**, large UI rework, presentation import, video display, webcam display, background transitions, Songbeamer file import (1.9.9). Much better multi-monitor handling, drag-and-drop backgrounds, first-run wizard (1.9.10). |
| 2009-08-03 | 2.0.0 | Single and multiple song export/import in `xmlz` format, full German translation, better UTF-8, multi-select in the song list, first-run/configuration wizard, UI clean-up that moved many dialogs into tabs and reworked the transitions tab. Announced on Launchpad on 2009-08-05. |
| 2010-03-05 – 2010-07-06 | 2.1.0, 2.2.0, 2.2.1, 2.3.0, 2.3.1 | 2.1.0: renamable pages, OSD scroller, multiple Bible translations in the Bible database, font colours tied to on-disk backgrounds, cached thumbnails, works with Clutter 1.0, drag-and-drop page re-ordering. 2.2.0 (2010-03-31): GnomeCanvas support removed, preview on clicking a song. 2.3.0 (2010-07-01): thumbnails/previews for images and videos, video controls, non-Latin character work, "Blank" and "Clear" become toggles, multi-select "Add File" dialog, lyricue_server moves to the next song at the end of a song. |
| 2010-08 – 2010-10-10 | 3.0.1 – 3.0.12 | **Lyricue 3.** Initial Git/Bazaar import 2010-08-03, first Launchpad PPA release 3.0.1-2 on 2010-08-06, Sword Bible support (3.0.2), presentation-import retry (3.0.8), first DVD work and preview inside the song-edit dialog (3.0.9), OSD, `lyricue_remote` restored, `.desktop` files, live video backgrounds (3.0.9.2), "release for public" 3.0.10 (2010-10-05). **3.0.12 (2010-10-11)**: the projector part rewritten from scratch in C (`lyricue_display`), preferences moved into the database. Announced 2010-10-10. |
| 2010-10 – 2011-08 | 3.0.13 – 3.1.2 | A long run of small fixes: mouse-click handling (3.0.15), fade/blur backgrounds (3.0.18), hiding the mouse cursor after 3 seconds (3.0.23), package rename `lyricue3` to `lyricue` (3.0.24), initial audio files in the playlist and importing `pptx` via a workaround (3.0.29), local documentation (3.0.36), toolbar button to start the display and a text-entry area for the OSD (3.1.1). |
| 2011-10 – 2012-01 | 3.2.0 – 3.3.6 | Multi-select delete of songs (3.2.0), "Overscan" renamed "Margin" (3.2.4), **export playlist as PDF** (3.3.0), apport bug reporting (3.3.3), song-list HTML output, "Random" transition (3.3.5), dropdown of previous verses in the navigator (3.3.6). |
| 2012-03 – 2012-10 | 3.4.0 – 3.4.11 | Move from Glade to GtkBuilder, copy a playlist (3.4.0, 2012-03-02); "Save Song as New" (3.4.2); **SQL queries to the display returned as JSON**, used by the Android remote (3.4.3); option to expand items on adding to playlist (3.4.5, announced 2012-04-02); fixes for translations lost when intltool stopped handling `.ui` files (3.4.8); Ubuntu 12.10 rebuild (3.4.11, 2012-10-19). Lyricue Remote for Android 1.2 announced 2012-07-11. |
| 2013-01 – 2013-03 | 3.4.12 – 3.4.15, 3.5.0 – 3.5.5 | 16:9 preview improvements and better presentation import (3.4.12); right-click on a background to change font colours (3.4.13); save a local copy of a page (3.4.14); ignore mouse clicks on the display (3.4.15); **slide-style view of the playlist** (3.5.0, 2013-02-12); snapshots passed from the display to the interface (3.5.1–3.5.2); remote access to Bible information (3.5.4–3.5.5). |
| 2013-04 – 2013-08 | 3.5.6, 3.5.7, 3.6.0 – 3.6.3 | Clutter-gst 2.0 support merged from a "picue" branch contributed by Caleb Maclennan, RPM spec file (3.5.6). **3.6.0 (2013-08-19, announced 2013-08-20):** profiles for settings and playlists, support for multiple display outputs, Avahi-based discovery of display servers, "simple" display type for singers, SQLite support removed. 3.6.1 database-creation fixes. 3.6.2: faster `lyricue_remote`. 3.6.3: new "headless" server. |
| 2013-09 – 2014-09 | 3.6.4 – 3.7.0 | lyricDb creation fix (3.6.4); hostnames up to 32 characters (3.6.5, 2013-11-13); mouse-cursor hiding disabled because it caused problems on some Clutter versions (3.6.6); IP column in the status table to work when DNS does not (3.6.7–3.6.8); avahi-daemon dependency (3.6.9); `-i` option to override the local IP (3.7.0, 2014-09-15). |
| 2014-11 – 2015-02 | 3.7.1, 3.7.2 | Clutter-gst 2.0 so videos play again (3.7.1, 2014-11-04); option to show song information only on the first page (**3.7.2, 2015-02-17, last 3.x release**). Precue 2.0 released 2015-03-10 ("now works with current Lyricue releases"). |
| 2016-02-29 – 2016-04 | 4.0, 4.0.1 – 4.0.4 | **Interface migrated from GTK2 to GTK3** (4.0, 2016-02-29). 4.0.1–4.0.3 "multiple fixes" and video tracking; 4.0.4 (2016-04-18) was the first 4.x release in the Ubuntu archive; blog post "Lyricue 4 Released!" on 2016-04-18. The Git tag `v4.0.2` is dated 2016-04-05. |
| 2016-07 – 2016-11 | 4.0.5 – 4.0.10 | MySQL 5.7 support (4.0.5, for Ubuntu 16.04); `clean_database` actually run when asked; full Clutter-gst 3.0 support (4.0.6); video playback working for URIs (4.0.7, 2016-06-20 tag; the blog calls it "the first stable release of the 4.x series ... full functionality the same as the old 3.x series"); Clutter-gst 2.0 build and playback fixes (4.0.8, 4.0.9); tabs moved to vertical and on the side and Yelp for help (4.0.9, change contributed by Jeremy Bicha); font colour dialogs, default song number needed for newer MySQL, valid `.desktop` files and man page (4.0.10). |
| 2017-02 – 2017-09 | 4.0.11, 4.0.12, **4.0.13** | Font size/colour/style bug (Launchpad #1663401) (4.0.11); more font dialog fixes and Ubuntu 14.04 fixes (4.0.12, 2017-02-23); "don't clean status entries for current items" (LP #1690550) and case-insensitive vertical location (LP #1716221) (4.0.13, 2017-09-14), packages for Ubuntu 17.04 and 17.10. This is the last release announcement. |
| 2018-08-17 | GitHub release 4.0.13 | The only GitHub Release, published at that date for tag 4.0.13. |
| 2018-02 – 2018-04 | Launchpad bugs | Latest bugs reported on Launchpad: #1749182 (2018-02-13) and #1765707 (2018-04-20). |
| 2020-02-10 | commit | "Fix for mysql strict mode handling" (one-line change to `src/lyricue`). |
| 2020-02 – 2025-12 | Ubuntu packaging | Ubuntu (not upstream) rebuilds the package for each release as `4.0.13.isreally.4.0.12-0ubuntuN`: Focal `ubuntu4` (2020-02-21), Jammy `ubuntu5` (2021-11-15), Noble `ubuntu7` (2024-04-02), Resolute `ubuntu12` (2025-12-05 per the Ubuntu source page; Launchpad's project page lists Plucky and Resolute at 2025-04-05). Lyricue is not packaged in Debian ("no results" across bullseye to experimental in packages.debian.org). |
| 2024-12-01 | Website post | "Move to Freeshow": no updates for a number of years, the author can no longer maintain Lyricue, the site will stay up and unchanged unless someone takes over, and he recommends FreeShow. |
| 2025-10-07 | commits | "Update so it builds on recent debian releases" (libtool m4 files, `debian/control`) and "Script to help folks migrate away from Lyricue to other applications" (`convert_export_to_opensong_format.sh`, 161 lines, uses `xmlstarlet` and XSLT to turn a Lyricue `.xml`/`.xmlz` export into one OpenSong XML file per song). |

### Patterns

- **One author.** 440 of the 1,309 commits in the repository are by Chris Debenham, plus 28 under a second spelling of the same address; 828 are automatic "Launchpad Translations" commits. Others: Jeremy Bicha (8), Caleb Maclennan (3), Ilya Barygin (2). `AUTHORS` lists Chris Debenham and Clint Turner.
- **Commit rhythm.** Commits per year in the Git history: 2010 128, 2011 128, 2012 237, 2013 268, 2014 278, 2015 179, 2016 74, 2017 14, 2020 1, 2025 2. Activity peaked in 2012–2014 and dropped sharply after the 4.0 GTK3 port.
- **Release cadence.** Very frequent small releases from 2010 to 2014 (about 100 Debian-changelog entries for 3.0.x to 3.7.x, often several per month), then a gap after 3.7.2 (Feb 2015) until 4.0 (Feb 2016). Version numbers follow `MAJOR.MINOR.PATCH`; Debian packages carry the epoch `1:` so they supersede earlier CVS-era packages.
- **Distribution via Launchpad.** Releases are built per Ubuntu series in a PPA (`ppa:chris-debenham/lyricue`); there are no installers for other platforms. No beta channel; there are unstable "cvs" snapshots only in 2004–2005 and the unreleased 1.9.4.
- **Direction of development.** 2001–2009: add the basics (playlists, backgrounds, Bibles, import/export). 2009–2010: replace the display with an OpenGL (Clutter) renderer, then rewrite it in C. 2011–2015: remote control (JSON queries, Avahi discovery, Precue, Android), profiles, multiple displays, slide-style playlist. 2016–2017: keep up with GTK3, newer Clutter-gst, MySQL 5.7 and Ubuntu releases. No chords, PowerPoint playback, NDI or cloud features were ever added; the `TODO` file lists "bouncing ball", multi-select playlist, line-by-line display and chords as unfinished ideas.
- **Recurring fixes.** Video playback against changing Clutter/GStreamer versions (3.0.17, 3.0.25, 3.7.1, 4.0.3, 4.0.6–4.0.9), font and colour dialogs (4.0.10–4.0.12), database creation and MySQL version changes (3.6.1, 3.6.4, 4.0.5, 4.0.10, 2020), multi-monitor placement, UTF-8/non-Latin text, translations lost in build-system changes.
- **Dependency drift is the cause of decline.** Each Ubuntu release changed Clutter, clutter-gst, GTK or MySQL packages and needed a Lyricue rebuild. Ubuntu's later packages are rebuilds of 4.0.12/4.0.13 with the odd version suffix `isreally`.
- **Ownership.** Single maintainer throughout, no company, no sale. SourceForge project `lds` was registered 2002-01-20 (owner `cjdebenh`) and last updated 2017-05-12; Launchpad project registered 2009-07-31; GitHub mirror created 2015-07-09.
- **No pricing history, no subscriptions, no controversies.** The only notable event is the author's own end-of-life notice in December 2024.
- **Documentation says 4.0.4.** The online user guide (dated 2017-07-28) still states "Current Version: 4.0.4-1", and the Downloads page dated 2009 still lists "3.4.10" and Precue "1.10". The site's pages are inconsistent with the news posts.

## Features (current version)

"Current version" is 4.0.13. Everything is free; there are no paid tiers. Details come from the user guide (`help/C/index.docbook`, also at lyricue.org/documentation/), `NEWS`, `Development.txt` (network protocol), the site's Features page (2009), the man page, the Debian package description and the source.

### Architecture as the user sees it

- Two programs plus a command-line helper. **`lyricue`** is the operator interface (library, playlist, editor, previews). **`lyricue_display`** (called `lyricue_server` in older documentation) is the full-screen output that runs on the projector screen. **`lyricue_remote`** sends commands to the display from a shell, for global hotkeys or scripts.
- The two sides talk over TCP sockets, so the interface and display can run on different machines. The display normally listens on port 2346 and the preview windows on 2347 (per `Development.txt`).
- Data lives in MySQL/MariaDB databases (`lyricDb` for songs, playlists, configuration and status; `mediaDb` for image/video records; `bibleDb` for Bibles). A first-run wizard creates the databases and a `lyricue` MySQL user from an administrator login.
- Optional extras: Precue (web interface), Lyricue Remote for Android.

### Service planning / playlist

- Multiple named playlists, stored in the database. Create, load, rename, copy and delete from a playlist selector. Playlists are shown as a tree of items that can be expanded to show the pages of each song.
- Playlist item types: songs, Bible verses, images, videos, music/audio files (initial support from 3.0.29), DVD titles, imported presentations (as a set of images), plain text, and special items that change the background or transition.
- Sub-lists (collapsible groups of songs); right-click menu: duplicate item, remove, refresh, "invert line display", loop this item, associate/dis-associate a background, move to sub-list.
- Move items up/down, drag and drop to re-order, drag backgrounds onto a playlist item to associate them, rename pages so the name shows in the playlist.
- Choose which pages of a song are added to a playlist.
- Option to expand items on adding them (since 3.4.5; default expanded since 3.4.0).
- Slide-style view of the playlist (since 3.5.0).
- "Special" first song ("Today's Announcements" in the default configuration) that is kept at the top of the available-song list.
- Export a playlist as PDF (since 3.3.0); print the song list or export it as HTML.
- Automatic page advance and looping of pages in a song or sub-list (`display:next_page:loop`).
- Moving past the end of a song goes to the next song (since 2.3.0).

### Songs and lyrics

- Songs stored as database rows (`lyricMain` with title, song number, songbook, artist, written date, keywords, entered date, copyright) and pages (`page` with song id, page number, page title, lyrics). Each page is one screen.
- Add/edit song dialog with live preview, add/remove pages, "Save Song as New", spell-check (GtkSpell/Gtk2::Spell, recommended package), and "Honourize" (changes "jesus" to "Jesus" and similar). Songs can be edited while on screen (quick-edit area in the preview section, with "Save" and "Save Copy" to change one page only for the current playlist).
- Copyright line per song, with preset copyright strings (e.g. "Used with permission CCLI 23232" is in `default.conf`) and a show-song-info setting (location `split`, pages `all`; option "first page only" since 3.7.2).
- Optional audit log: each song play is recorded in the `audit` table unless auditing is turned off for that song; reports of most-used, least-used and newly added songs are produced by Precue (the site says "useful for CCLI reporting").
- Search: filter by title or first line while typing; advanced search over lyrics, artist and keywords (speed improved in 3.0.41); pressing Enter in the list adds the first match to the playlist.
- Sorting by title or by songbook number; multi-select in the list and for delete.
- Import formats (from `do_import_song`): Lyricue `.xml`/`.xmlz`, plain text `.txt` (template with Name/Book/Number/Artist/Keywords headers and `--` page separators), SongBeamer `.sng`, CCLI SongSelect `.usr`, OpenWorship `.opw`, and HTML/OpenSong-style `.html`. A song-list import menu item imports a whole `.xmlz` list. Sample song lists on the site: 780 English songs and 31 German songs (copyright restrictions may apply).
- Export: single song or many songs to `.xmlz`; XML format shown in `sample_song.xml`. The 2025 shell script converts exports to OpenSong XML.
- No chords: the `TODO` file lists chords as an unimplemented idea.

### Bible / scripture

- Bible Navigator tab: type a reference such as `Ge 1:1-3` (book names auto-complete to the first match) or pick book, chapter and verse with buttons. Left/right arrows step one verse back or forward and trim the number of verses to fit the screen. A dropdown of previously used verses (since 3.3.6). Buttons: "Add to playlist", "Show", "Autoshow".
- Two Bible sources: **Lyricue SQL-format Bibles** (gzipped MySQL dumps on the site: KJV, The Message, NIV, NIV UK, NIRV, NLT, NRSV, GNT, NASB and others such as CJB) and **Sword project modules** read through the `diatheke` command-line tool (packages `sword-text-*` or Crosswire "Raw ZIP" modules unzipped into `~/.sword`).
- Bibles menu to choose the current translation; "Install New Bibles" from inside the interface (since 2.0); multiple translations in the one `bibleDb` database (since 2.1.0); default Bible chosen in the wizard.
- Bible data can be queried remotely (3.5.4, 3.5.5) and the display has a `bible` command.
- Verses are laid out automatically as screens ("automatically create screens for bible verses"); non-English Bibles supported.

### Slides and presentations

- Presentations are not played natively. A PowerPoint/ODP/PDF file added to the playlist is converted to a series of images (via `unoconv`/LibreOffice and ImageMagick; `pptx` handled through a workaround that renames to `ppt`) and each image is shown as a background of an empty page. Quality improved in 3.4.12. Launchpad has an open request for PowerPoint support.
- Plain text items and "quick show" text: type any text in the quick-update area and click Show.
- Scrolling on-screen display (OSD) along the bottom for short messages, with its own text-entry area and `osd` command (speed slow/fast or milliseconds).

### Media (images, video, audio, backgrounds)

- Backgrounds and standalone images/videos are plain files in folders; each sub-directory of the configured image or background directory appears as a "category". Solid colours can be made by naming an empty file `<colour>.bg`. Database-stored images (`mediaDb`) are also supported, with thumbnails cached in the database.
- Backgrounds can be images or looping videos, set by double click, by dropping onto a playlist item, or from a playlist item that changes the background. A "current and previous background" area allows quick reverting. Font and shadow colours can be tied to each background.
- Videos play through GStreamer via Clutter-GStreamer (only the first 3 seconds are played in previews); video controls with progress bar, pause and seek; looping; audio file support.
- Live **webcam** display as a background via Video4Linux2 (`v4l2://`), so text can be shown over live video (from 1.9.9). **DVD** playback (`dvd://`, with `lsdvd` listing titles).
- "Add Directory" imports a whole folder of images/videos/music; folders and symlinks handled.
- Blur and fade effects for backgrounds (3.0.18); aspect ratio set to 16:9 by default (`Aspect = 16:9`).

### Live input

- Webcam through V4L2 and DVD through GStreamer only. No NDI, SDI, capture-card or IP camera features exist.

### Text styling and themes/templates

- Global styling (no per-song theme files): separate fonts for the header (title), main lyric text and footer (copyright) and OSD (defaults `Sans 20`, `Sans 40`, `Sans 20`, `Sans 30`), set with the GTK font chooser; text and shadow colours; shadow size and offset; highlight colour.
- Vertical (top/centre/bottom) and horizontal (left/centre/right) text location and justification, overscan/margin settings, word wrap (on by default since 3.0.9.2), centre offsets.
- Because songs are stored as text, changing the font or backdrop updates every song at once (site: "screens are generated dynamically").
- Per-background font colours, per-page colours and header/footer lines. No per-song stylesheet, no themes/templates marketplace.

### Transitions and animations

- Transition types on text pages: Fade (default), Slide Text (direction), Rotate Text (axis), "Wipe to Black" (documented as doing nothing), Random (since 3.3.5) and None. Applied to a selected item (and its children) or to the whole playlist; a default transition is a preference.
- Background transitions (crossfade) between backgrounds.
- OpenGL-accelerated through Clutter.

### Audience output and multiple screens

- Display program runs full screen on the projector monitor; position set by `GeometryOverride` or by dragging the window on the second monitor. Xinerama/X11 multi-screen handling improved 1.9.10.
- Since 3.6.0: **multiple displays** discovered automatically with Avahi/zeroconf (running `lyricue_display` on a new host makes it appear under "Miniview", where each display can be switched on or off). Display types: normal, "simple" (no backgrounds, meant for the worship team) and "headless" (since 3.6.3).
- **Profiles**: one song database, separate settings and playlists per profile; each host has a profile that can be changed on the fly (3.6.0).
- Blank screen toggles (0/b), clear text, "show logo/background only" via solid background.
- Mouse cursor hiding after three seconds was added (3.0.23) and later disabled (3.6.6). Option to ignore mouse clicks on the display (3.4.15).

### Stage / confidence display

- No dedicated stage display. The "simple" display type with no backgrounds can run on a second screen for singers. Preview and miniview windows inside the operator interface show what is on the projector (miniview duplicates the display; one miniview per connected display).

### Remote control and mobile apps

- `lyricue_remote` command: `next_page`, `prev_page`, `next_song`, `prev_song`, `blank`, `next_point`, `osd`, `close`, `custom`. Intended for global hotkeys (the manual shows F5–F9 bound with Metacity).
- Keyboard shortcuts on the display window: Left/PageUp previous page; Right/PageDown next page; Up previous song; Down next song; 0, `c`, `x` blank/restore; `b` black screen; `p` or Space pause video; 1–9 jump to that page; Q or Esc quit.
- Network commands (line-based, `command:first:second`): `query` (SQL to JSON), `osd`, `status`, `reconfig`, `backdrop`, `blank`, `change_to_db`, `display` (current, next/prev page, next/prev song, page n, item n), `get` (playlist contents, playlist list, status), `media` (pause, seek), `bible`, `preview`, `snapshot`, `profile`, `fade`, `blur`, `save`.
- **Precue 2.0** (March 2015): a web/mobile front-end by Clint Turner with Chris Debenham and Mark Clearwater. AJAX interface to search songs and lyrics by title, artist, number or text, add and edit songs, look up Bible verses, create and edit playlists, look up images, and view reports of most/least used and newly added songs.
- **Lyricue Remote for Android** (org.lyricue.android, version 1.2 announced 2012-07-11): quick controls, playlists and OSD; Java/Gradle project with 132 commits, last pushed 2015-05-20. The Google Play URL returned 404 when checked.
- Interface and display on separate computers: MySQL must listen on the network and both machines need the same image/background paths (NFS suggested). Alternative: `ssh -X` to forward the interface. Command-line options `-s`, `-r`, `-w` choose servers.
- Access control: `/etc/lyricue/access.conf` maps operating-system user names to a string of permission letters (the shipped file reads `root = spade`; `load_access` in `src/lyricue` also gives `spade` to anyone with no entry). The letters gate actions such as song add/edit/delete; this is a convenience check inside the interface, not a security boundary.

### Broadcast and streaming

- None. No NDI, alpha key, OBS or SDI output. The only live-video feature is webcam/DVD as a background.

### Timers and messages

- Scrolling OSD message at the bottom of the screen; no countdown timer or clock.

### Integrations

- CCLI SongSelect `.usr` import; copyright presets and play-count reports for CCLI reporting.
- Sword/Crosswire Bible modules via `diatheke`.
- SongBeamer `.sng` and OpenWorship `.opw` import; OpenSong conversion script (2025).
- GStreamer, `unoconv`/LibreOffice, ImageMagick, `lsdvd`, Avahi, `xmlstarlet` (conversion script only).
- No Planning Center, MIDI, DMX or Stream Deck integration.

### Cloud, sync and collaboration

- No cloud service. Collaboration is through the shared MySQL database and networked display/interface. User access controls limit who can edit songs.
- Locations page (2009) listed about 20 users in Australia, Canada, New Zealand, Switzerland, France, Sweden, Indonesia, the Netherlands, Austria and the USA (churches and student events such as IFES gatherings); no usage numbers are published.

### Import/export and backup

- Song, playlist and database exports in `xmlz` (compressed XML); import single songs, multiple songs or a whole song list; text, SongBeamer, SongSelect, OPW and HTML imports (see Songs).
- Playlist export as PDF; song list printing and HTML.
- Backup is manual: dump the MySQL databases. Configuration is stored in the database (moved from `~/.local/share/lyricue/config2` in 3.6.0).
- Crash/bug reporting through Apport on Ubuntu.

### App, settings and languages

- First-run wizard (login, projector size and text position, fonts, image directories, most-used items and default Bible, confirm).
- Preferences dialog (window `dialogPrefs.ui`, over 74 KB of UI definition); tray icons with five quick-control buttons (can be disabled); dialogs for Bible manager, profile manager, background manager, DVD, loop, window offset.
- Interface languages in the repository `po/` directory: Afrikaans, Danish, German, English (AU/GB/US), Spanish, French, Indonesian, Dutch, Occitan, Portuguese and Brazilian Portuguese, Serbian, Swedish, Turkish. The site lists seven (English, Spanish, German, French, Dutch, Brazilian Portuguese, Swedish); SourceForge lists five. Translations come through Launchpad.
- Man pages and a Yelp-based help (DocBook `help/C/index.docbook`, 1,157 lines).

### Licensing and pricing

- Free. GPL (version 3 per `COPYING`, `debian/copyright` and GitHub; "version 2 or later" per C source headers; GPLv2 per Launchpad and SourceForge). No paid version, support plan or donation page was found on the site.

## Tech stack

### Confirmed

- **Language mix.** The operator interface `src/lyricue` is a single Perl script of 13,717 lines (`#!/usr/bin/env perl`); `src/lyricue_remote` is a 115-line Perl script; the output program is C (`src/display.c` 1,468 lines, `src/lyricue_display.c` 1,166 lines, plus `bible.c`, `database.c`, `avahi.c`, `utils.c`). Launchpad lists "c, perl, glade, sql". NEWS for 3.0.12: "Projector portion re-written from scratch in C".
- **UI toolkit.** GTK 3 for the interface from 4.0 (`use Gtk3 '-init'`, `Glib::Object::Introspection`, `gir1.2-glib-2.0`, `gir1.2-gnomedesktop-3.0`, `libgtk3-perl` in `debian/control`); GTK 2 (Gtk2-Perl) before 4.0 per the man page and 4.0 announcement. Dialogs are GtkBuilder `.ui` files in `data/` (`windowMain.ui` 168 KB, `dialogPrefs.ui` 74 KB, `windowEditSong.ui`, `windowBook.ui`, etc.); before 3.4.0 they were Glade files. Spell-check through GtkSpell 3.
- **Rendering for output.** Clutter 1.0 with clutter-gtk (`configure.ac`: `PKG_CHECK_MODULES(CLUTTER, clutter-1.0)`, `clutter-gtk-1.0`) on OpenGL; text in the output uses Pango/Clutter text actors, transitions in `display.c` (`do_transition`, FADE/SLIDE_TEXT/ROTATE_TEXT/RANDOM). The release notes of 3.0.22 mention forcing `CLUTTER_DISABLE_MIPMAPPED_TEXT` and unsetting `LIBGL_ALWAYS_INDIRECT`. Earlier displays: GnomeCanvas2 (1.9 to 2.1), an experimental Mozilla/HTML server (1.2), then Clutter from 1.9.9.
- **Video playback.** Clutter-GStreamer: `clutter-gst-3.0`, falling back to `clutter-gst-2.0` and `-1.0`; GStreamer 1.0 (`gstreamer-1.0`, with 0.10 fallback) in `configure.ac`. Webcam via `v4l2://`, DVD via `dvd://` through the same player.
- **Database/storage.** MySQL or MariaDB (`mariadb-server`, `libdbd-mysql-perl`, `libmariadb-dev-compat` in `debian/control`; `data/Create_lyricDb.sql` and `Create_mediaDb.sql`, tables `associations`, `audit`, `lyricMain`, `page`, `playlist`, `playlists`, `config`, `status`, `profiles`, and `media`). SQLite was an option until 3.6.0 (removed). The Perl code uses `DBI`, and `lyricue_remote` shells out to the `mysql` command with user `lyric`. Bibles are SQL tables in `bibleDb` or Sword modules through `diatheke`. Song exports are XML via `XML::Simple`.
- **Networking.** Plain line-based TCP sockets (`IO::Socket::INET` in Perl, GIO channels in C) on port 2346 (display) and 2347 (preview), format `command:param1:param2`; JSON query results using `json-glib-1.0`; Avahi (`avahi-client`, `avahi-glib`, `avahi-daemon`, `libnet-rendezvous-publish-*`) for discovery from 3.6.0; display status stored in a `status` table (with `ip` column since 3.6.7). Nothing on the display port is encrypted or authenticated; only the MySQL login protects the data.
- **Presentation and media helpers.** `unoconv` (recommended), ImageMagick/GraphicsMagick (`imagemagick|graphicsmagick-imagemagick-compat`), `lsdvd`, `libfile-mimeinfo-perl`, `liburi-perl`.
- **Build and packaging.** GNU autotools (`autogen.sh`, `configure.ac`, `Makefile.am`, intltool/gettext for translations, Yelp tools for help); Debian packaging in `debian/` (compat 7, standards 3.8.3, maintainer Chris Debenham) built per Ubuntu series in a Launchpad PPA; `lyricue.spec` for RPM (spec says 3.5.5); `convert_export_to_opensong_format.sh` (xmlstarlet). There is no auto-updater; updates come through apt.
- **OS requirements.** Linux with X11 (SourceForge: "BSD, Linux", "X11 Applications"); Perl 5.6 or later (README), MySQL 3 or later (README, outdated), GTK3 and Clutter 1.x with OpenGL. Ubuntu is the target distribution (series from trusty to resolute have packages); Debian and Linux Mint can install the Ubuntu package or build from source. Clutter was deprecated by GNOME, so the stack depends on legacy libraries.
- **Source hosting and tooling.** Git on GitHub (`cjd/lyricue`, 1,309 commits, GPL-3.0 per GitHub, 14 stars, 4 forks, language "Perl"), Launchpad (code, bugs, translations), SourceForge (project `lds`). Site built with Hugo and the Mainroad theme (website footer "© 2025 Lyricue - The GNU Lyric Display System"). The Android app is a separate Java/Gradle repository.

### Inferred

- The Perl interface talks to the C display only through sockets and the database, so both could run on different machines; the interface reading images from disk and the display reading from the same path is why NFS-shared directories are required.
- Performance of video previews (first three seconds only) suggests that previews are rendered in the same Clutter pipeline as the output, not a separate lighter renderer.
- The large single Perl script (13.7k lines) and database-held configuration explain why contributions from others were few (8 + 3 + 2 commits by named outside authors) and why porting to new libraries was slow.
- Unauthenticated TCP commands on the display port, and an access file keyed on the local OS user name, imply that the design assumes a trusted local network.
- Because the stack depends on Clutter, Clutter-GStreamer and MySQL 5.x/MariaDB API changes, and Clutter was retired upstream, newer distributions need patches to keep building. Ubuntu's `isreally` version string indicates distribution maintainers reverted to the 4.0.12 sources for newer releases; the reason is not stated in the sources read.
- Nothing is known about cloud services, telemetry or any commercial backend; none appears in the repository.

## Sources

- https://www.lyricue.org/
- https://lyricue.org/
- https://www.lyricue.org/features/
- https://www.lyricue.org/downloads/
- https://www.lyricue.org/documentation/
- https://www.lyricue.org/precue/
- https://www.lyricue.org/locations/
- https://www.lyricue.org/contact/
- https://www.lyricue.org/page/2/
- https://www.lyricue.org/2024/12/10/move-to-freeshow/
- https://www.lyricue.org/2017/09/14/lyricue-4-0-13-release-stable/
- https://www.lyricue.org/2017/02/23/lyricue-4-0-12-release-stable/
- https://www.lyricue.org/2016/06/20/lyricue-4-0-7-release-stable/
- https://www.lyricue.org/2016/04/18/lyricue-4-released/
- https://www.lyricue.org/2015/03/10/precue-2-0-released/
- https://www.lyricue.org/2013/08/20/lyricue-3-6-0-and-3-6-1-released-major-new-features/
- https://github.com/cjd/lyricue (repository cloned and read: `README`, `AUTHORS`, `COPYING`, `NEWS`, `ChangeLog`, `TODO`, `Development.txt`, `configure.ac`, `lyricue.spec`, `debian/changelog`, `debian/control`, `debian/copyright`, `data/`, `src/`, `po/`, `help/C/index.docbook`, `song_template.txt`, `sample_song.xml`, `convert_export_to_opensong_format.sh`, git log and tags)
- https://github.com/cjd/lyricue/releases
- https://github.com/cjd/lyricue-android
- https://launchpad.net/lyricue
- https://launchpad.net/ubuntu/+source/lyricue
- https://launchpad.net/~chris-debenham/+archive/lyricue
- https://sourceforge.net/projects/lds/
- https://alternativeto.net/software/lyricue/about
- https://community.linuxmint.com/software/view/lyricue
- https://manpages.ubuntu.com/manpages/trusty/man1/lyricue.1.html
- https://packages.debian.org/search?keywords=lyricue
- https://www.linuxtoday.com/developer/chris-debenham-on-lyricue-technology-should-support-not-control-worship-services
- https://osdn.net/projects/freshmeat_lyricue/releases (listed in search results; fetch failed)
- https://play.google.com/store/apps/details?id=org.lyricue.android (returned 404)
- https://aur.archlinux.org/packages?K=lyricue (blocked by bot protection; no data)
