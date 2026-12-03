# PraiseBase Presenter

PraiseBase Presenter is a free, open-source worship presentation program for Windows that projects song lyrics (with per-slide background images and an optional translation line), Bible verses, free-text messages, images and a YouTube/Vimeo embed on one or more secondary screens. It was written in C# by Nicolas Perrenoud (git author names "Nicolas Perrenoud", "npw@gmx.ch" and "calonthar"), who built it because PowerPraise, the program his church used, was no longer being developed; the native song format is still PowerPraise's `.ppl`. The project's public face is a small Swiss volunteer group: the website's 2018 post is signed by Roman Guntli, Simon Zeberli and Nicolas Perrenoud, the post names Nicolas as the principal developer, it quotes a Swiss bank account (IBAN `CH…`) for donations, the default UI culture in the shipped `app.config` is `de-CH`, and the site links to techniknetz.ch, a non-profit association in Huttwil, Switzerland. The country is therefore Switzerland by inference, not by a stated line. There is no company and no business model: the licence is GPL-3.0 (`License.txt`; the website says GPLv3; source-file headers say "GPL version 2 or any later version"), the software is free, and the only monetary request found is a one-off donation appeal in June 2018. Platform: Windows only (the site says Windows 7 or later; Windows XP and Vista need .NET 3.5 manually; the 2013 site listed Windows 2000/XP/Vista/7); a Mac version was wished for but never started. First public release: date not established (the earliest repository commit is 2008-09-26, the Google Code project dates from 2008, and the oldest installers still hosted are 0.8.11.3 and 0.9.4.5; no release dates for the 0.x versions were found except 0.10.7.1 in July 2010 and 0.10.7.2 on 2012-07-02). Latest version: **1.5.0.0** (version number set in the repository on 2019-01-26; MSI installer still hosted on praisebase.org; the update-check file `support/version.xml` pointing to it was the last commit, on 2021-01-06). No release after that exists. The project is dormant: no commit since 2021-01-06, no GitHub release after 1.4.0 (2016-12-07), and the last blog post is from 2018. Researched on 2026-12-03 from the GitHub repository (full clone: 835 commits, source tree, project files, resources, tags, branches, 113 issues and milestones via the API), the praisebase.org website (English pages and posts, hosted installer list), Wayback Machine copies of the 2013 and 2015 site, and web searches for third-party coverage.

## Development history

The history has four phases: a first Google Code era with Subversion (2008-2010, versions 0.x), a restart with a big refactor, WiX installer and new website (2012, version 1.1.x), a busy GitHub period (2015-2016, versions 1.2.x to 1.4), and a slow tail (2018-2021, version 1.5.0). Of the 835 commits, 536 are from 2015 alone. Release dates below come from the website's blog posts when a post exists; otherwise from git tags or version-bump commits (marked as such). GitHub "Releases" objects exist for 1.1.1 to 1.4.0 but were all created later (the 1.1.x/1.2.0 ones on 2015-03-18), so their dates are not release dates.

| When | Version | What landed |
|---|---|---|
| 2008-09-26 | (first commit) | "Initial directory structure"; the repository began as a git-svn import of the Google Code project `praisebasepresenter` (SVN trunk r4 on 2008-10-07). |
| 2008-10 | (pre-0.x) | Rapid first month: song editor with slide duplication and part swapping, saving of PowerPraise `.ppl` files, image browser and thumbnails, setlists (2008-10-24/25), fading via WPF (2008-10-26), blackout (2008-10-27), song browser with tags (2008-11-03/04), PraiseBox importer, WorshipSystem converter, loading screen (2008-11-07). |
| 2009 | (0.x) | Only 8 commits: editor GUI redesign (2009-02-11, tree view with context menus, no tabs), a custom `SongDetail` control (2009-11). |
| 2010-04 | (0.x) | Live text feature, History tab, keyboard shortcuts (2010-04-12/14). |
| 2010-06 to 2010-07 | 0.10.7.1 | Custom search box and image search box (2010-06-30); Bible support first implemented in the code on 2010-07-01. The news post "Version 0.10.7.1 verfügbar" exists under the path `/2010/07/` but was not archived, so its content is unknown. |
| 2010-08 | (0.10.x) | Update checker (2010-08-02), single-instance mutex (2010-08-05), shadow/outline on Bible and text layers, core library project created, installer improvements (2010-08-15), WPF animation (2010-09-01), main window overhaul (2010-09-06). A 0.10.8.15 MSI (13.2 MB) is still hosted; its release date was not found. 67 commits in 2010. |
| 2010-09 to 2012-07 | (no commits) | Roughly 20 months of silence in the repository. The 1.1.0 post later explains: "after a longer inactivity due to the main developer's lack of time last year". |
| 2012-07-02 | 0.10.7.2 | Bible texts can be shown (Zefania XML files placed in the `Bibles` folder in the data directory; some public-domain Bibles bundled in the installer); free sample background images added to the setup. |
| 2012-08 | (dev) | Editor revamp, "BIG refactoring", Codemaid cleanup, new WiX-based installer (2012-08-26), website settings synced. |
| 2012-09-01 | (website) | "Neue Webseite": praisebase.org goes live (WordPress); source and downloads stay on Google Code. |
| 2012-09-02 | 1.1.0 | Rework of the presenter GUI; separate fade time for foreground and background layers; simplified editor interface; CCLI number and copyright can be stored per song; code restructured; faster installer. Known issues listed: installer sometimes installs next to an older version, editor error on big structure changes, Bible verse list temporarily missing (being merged with the song setlist), help links still on the old site. |
| 2012-09-06 | 1.1.1 | Experimental OpenLyrics song file support; fix for creating new songs; website link and update check point to praisebase.org. Git tag `1.1.1` on 2012-09-06. |
| 2013-01 | 1.1.2 | Full PowerPraise compatibility (2013-01-12), author/songbook mappings, internationalization with English UI (2013-01-13 to 01-16), song text/translation switch, window size remembered, display-change detection that rebuilds projection windows (2013-01-05), licence headers added. Tag `1.1.2` is dated 2013-01-05; the 2013 and 2015 website copies show "Current version: 1.1.2". |
| 2013-02 to 2014-04 | (no commits) | No repository activity for about 16 months. |
| 2014-05 to 2014-09 | (dev) | Core library split out of the app (namespaces `Model`, `Persistence`, `Util`, 2014-05-22), PowerPraise song model classes (2014-06), readers and writers for native and "extended" PowerPraise files, CCLI and OpenLyrics reader/mapper split (2014-09). Project moved to GitHub by 2014-12-11 (repo created). |
| 2015-01 to 2015-03 | 1.2.0 | A burst of 26 closed milestone issues (milestone closed 2015-03-14, tag 2015-03-14): Bible viewer, CCLI SongSelect import (`.usr`), copyright and source shown on slides, background colour support, foreground/background split of the screen, next song and next song part (up/down keys), shortcut keys F6/F7/F8, 800x600 / 4:3 / 16:9 resolution handling, setlist usability, installer fixes, update-check file `version.xml` added. |
| 2015-06-14 | 1.2.1 | User-defined song part sequence ("Ablauf"), song-part rename in the structure tree, settings migrated between versions, song list reloads when data directory changes, copyright/author info on slide. Tag 2015-06-14. |
| 2015-06-14 | 1.2.2 | Fixes to the song editor and usability of the song sequence feature (seven closed issues). |
| 2015-09-05 | 1.2.3 | Simplified Bible verse view (select multiple verses with click + SHIFT-click), optional auto-show of selected verses, "Check thumbnails" removes orphaned thumbnails; fixes for CCLI `.usr` and OpenSong XML files, default background on database import, Bible search, annotations hidden in Bible verses. |
| 2015-09-15 | 1.2.4 | UI-language switching fix (language pack files were not installed), "use this for all slides" checked by default in the background chooser, global exception handler with an error-report link, log file (Help, Show logfile). |
| 2016-02-21 | 1.2.5 | Copyright and song source can be shown on every slide; one-click toolbar button to import CCLI `.usr` and OpenSong XML files; copyright on last slide fixed in "Sequence" mode. |
| 2016-04-07 | 1.2.6 | Verse numbers prefixed when several verses are shown; "show automatically" remembered across restarts; copyright/source placed on the right slides in Sequence mode; stray leading space removed. (A `1.2.7` version bump on 2016-04-28 added simple YouTube integration and a .NET 3.5 SP1 check but was never released.) |
| 2016-08-12 | 1.3.0 | Chroma keying (green/blue screen) mode for use with video mixers; experimental YouTube player (by video ID); background scaling choice (Fill default, Fit, Stretch); copy-and-paste text import dialog for lyrics. |
| 2016-12-07 | 1.4.0 | Song Metadata Editor and Song Statistics dialog (usage count per setlist over a date range, useful for CCLI reporting); projection preview now in the screen's aspect ratio; debug mode that shows resolution and text-box sizes. Installer became a WiX bundle that installs .NET Framework 4.6; code moved to .NET 4.6 (2016-12-08; an internal `1.4.1` bump). Last GitHub release. |
| 2016-12-02 | (branch `WPF`) | One commit "Initial commit for WPF-based GUI" in a separate `Presenter NEXT` project (13 files); never continued. |
| 2018-04 / 2018-06-27 | (announcement) | Post "Continuation of development in year 2018" (German original dated April 2018; English version 2018-06-27) plans version 1.5, invites input and asks for donations for Nicolas Perrenoud. Milestone `1.5.0` created. |
| 2018-12-16 / 12-31 | (branches) | `fix-video_play` (CefSharp implementation) and `vlc` (VLC libraries included) branches try to improve video; neither merged. |
| 2018-12-28 to 2019-02-14 | 1.5.0 | `Changelog.md` added. Fixes: song search with special characters/commas in titles, song statistic counted once per setlist, double-click in statistics opens the song in the editor, resizable metadata editor, button colours for Structure/Sequence switch. Extended slide info: song books, author, publisher, copyright, CCLI ID each with a position setting. Menu-driven import of images and Bible files (2019-01-06/07). View menu to hide the foreground/background sections; splitter position and window size remembered (2019-01-26). Fix for first/last slide detection with setlists. YouTube playback fixed (2019-01-27; issue #109 closed 2019-02-14). Version set to 1.5.0.0 on 2019-01-26; MSI hosted. No tag, GitHub release or blog post. |
| 2019-03 to 2019-09 | (issues only) | Feature requests filed by users: CSV export of the song statistics, "HTML content", dark mode (2019-07-08), more than 3 monitors (2019-09-08). None answered in code. |
| 2021-01-06 | (last commit) | "Update version.xml" (points update checker to the 1.5.0.0 MSI). |
| 2021-05-14 | (website) | All installers (0.8.11.3 to 1.5.0.0) and two background-image packs re-uploaded to praisebase.org/downloads (file modification date). |

### Patterns

- **Cadence:** bursty and developer-time driven. Three long gaps with no commits (2010-09 to 2012-07, 2013-02 to 2014-04, 2016-12 to 2018-12). Tagged releases came every 2-5 months in 2015-2016, then nothing for two years, then one final release.
- **No beta channel:** one stable MSI per version; the app polls `http://praisebase.org/ws/version.xml` to announce updates and the user downloads the MSI manually.
- **Direction:** from a PowerPraise-compatible lyric projector (2008-2012) to a more complete service tool: Bible (2010/2012, improved 2015-2016), CCLI data and statistics (2015-2016), chroma key and web video (2016), richer slide metadata (2019). Media was never completed: local video backgrounds were requested from 2012 onward (issue #26 closed, #94 still open) and two experimental branches were abandoned.
- **Recurring fix themes:** CCLI/OpenSong/OpenLyrics import quirks, copyright and source text appearing on the wrong slide in "Sequence" mode, song editor state bugs, thumbnail folders, UI language switching, installer upgrades.
- **Ownership:** effectively one main developer (683 of 835 commits by "Nicolas Perrenoud"; GitHub contributors: `mrcage` 373, `usp-npe` 33, `szeberli` 1 — these appear to be the same people under GitHub logins) plus two community organisers. Repositories moved Google Code (SVN) to GitHub in late 2014.
- **Controversies:** none found. A donation request appeared once, in 2018. The site repeatedly lists "We need you!" asking for volunteers (software development, translation, documentation, website maintenance).
- **Third-party coverage:** thin. G2 lists the product with no reviews; aggregator pages repeat the website's feature sentence. No Reddit or forum threads were found by search.

## Features (current version, 1.5.0)

Everything below is read from the source tree and UI resource files of the final commit, cross-checked with the website. Nothing is paid; there are no tiers.

### Main window and workflow

- One WinForms operator window (default 1024x768) with two layers of control: a **foreground** section (text: song, message, Bible, web video) and a **background** section (images). Each can be hidden with the View menu (Foreground / Background); the toggle state and the splitter position persist.
- Foreground tabs: **Lyrics**, **Message** (live text, shown with a Show button), **Bible**, and a web-video tab (YouTube/Vimeo). A second area has tabs **Setlist** and **History**.
- Background tabs: **Image collection**, **History**, **Favorites**, **Slideshow**; a **Stack** list of queued images.
- "Link foreground and background" toggle: when linked, clicking a slide shows its text with its own background image; modifier keys invert the behaviour (see below). Separate buttons hide the foreground or the background layer.
- A projection preview sits in the bottom-left corner and follows the aspect ratio of the projection screen (since 1.4.0).
- Status and quality-of-life: loading screen (optional), single instance only (a mutex blocks a second launch), global crash dialog with link to the GitHub issue tracker, log file viewer, update check.

### Service planning / setlist

- **Setlist** tab: add, remove, move up/down, clear; save to and load from a file with extension `.pbpl` (an XML `setlist` document with an `items` list of song names). A prompt asks to save the current setlist when it would be replaced. (Issue #10, linking a Bible passage into a setlist, was never done; setlist items are song names only.)
- **History** tab: songs used in the current session, quickly re-loadable.
- "Next song" and "previous song" buttons in the song view; the keyboard Down/Up arrows move between songs and PageDown/PageUp move between slides.

### Songs and lyrics

- **Song search** (F2): incremental search; when only one result remains it loads directly, and Enter shows the slide that contains the search text. Search mode is a setting: title only or title and text (`SongSearchMode`).
- **Song browser** (F4): keyword search with filters for songs without images, without translation, with comments, and four quality flags; results can be opened in the editor or loaded into the setlist.
- **Song view modes:** *Structure* (all parts and slides in file order) or *Sequence* (the part order the song's sequence defines, e.g. verse 1, chorus, verse 2, chorus).
- **Keyboard slide navigation** in the song view: R or C jumps to chorus/refrain, P to pre-chorus, B to bridge, 1-4 to verses 1-4.
- **Translation line:** every song can carry a translation shown on the same slide in a separate font (main 50.25 pt bold, translation 30 pt italic by default); a toolbar button swaps lyrics and translation; the song editor has a translation on/off switch. Translation position is "Inline" by default (the model also supports other positions). Defaults ship with German-language lists (languages Deutsch, Englisch, Französisch, Italienisch, Schweizerdeutsch; tags such as Lobpreis, Anbetung, Trost; parts Refrain, Pre-Chorus, Strophe 1..3, Instrumental, Bridge, Schluss), all editable in settings.
- **Song editor** (F3, separate MDI window; Ctrl+N/O/S/W/Z/Y/X/C/V/A): multiple songs open at once with Cascade/Tile windows; structure tree of parts and slides with add, duplicate, move up/down, remove, rename; song text and translation text boxes with a live slide preview; per-slide background chooser (image or colour, "use this for all slides"); sequence ("order") editor; Information tab with title, language, rights management, song book, author, topics (tags); Quality Assurance tab with flags and a comment.
- **Quality assurance flags** on each song: missing/wrong text (spelling), missing/wrong translation, missing images, suboptimal text distribution (segmentation), plus a free-text comment; a context menu in the main window sets them and opens the editor.
- **Metadata Editor** (F9): a table over all songs for batch editing of author, copyright, CCLI ID and similar fields (resizable window and columns).
- **Song statistics:** counts uses of each song in saved setlists across a chosen date range; columns song name, author, count, last used; sortable; the result is aimed at CCLI reporting. Statistics are stored in an XML file.
- **Text import dialog:** paste lyrics (for example copied from CCLI SongSelect); a text parser splits parts and picks up a "CCLI Song #" number.
- **Per-song formatting** (stored in the song file): positions of copyright, licence number, song book, author and publisher; main/translation/copyright/source fonts; line spacing; text orientation; outline and shadow switches; text borders. The program-wide "master formatting" applies unless overridden.
- **Song data model** (class `Song`): GUID, title, language, CCLI identifier, copyright, release year, authors (with types), rights management, publisher, version, musical key, transposition, tempo, variant, themes, comment, song books, parts, part sequence, quality issues, formatting. Key, tempo and transposition exist in the model and the PowerPraise extended format, but no chord display exists in the UI.
- **Bundled songs:** only four public-domain songs ship in the installer (A Mighty Fortress Is Our God, Allein Gott in der Höh, Näher mein Gott zu Dir, You are so faithful). The site states current song lyrics cannot be shipped for copyright reasons.

### Chords and music

- None. No chord charts, transposition UI, audio or sheet music. (Key, tempo and transposition fields exist only as metadata.)

### Bible / scripture

- Bible module with Translation, Book, Chapter and verse selectors, a **Stack** of selected passages, a search function, and a "Show automatically" checkbox that displays a verse as soon as it is selected.
- Multiple verses selected by click then SHIFT-click; with more than one verse shown, a verse-number prefix is added; annotations in the text are hidden.
- **Zefania XML** is the only Bible format. Files go into the `Bibles` folder of the data directory or are added with Import, Bible file. The installer bundles four: KJV, Elberfelder 1905, Luther 1912 and a Luther 1545 "Letzte Hand" revision. More translations come from the Zefania project on SourceForge.
- Bible verse text uses the same master formatting as songs (font, outline, shadow, padding).

### Slides and presentations

- No PowerPoint, PDF or Keynote support. PowerPoint display was on the 2012 "wished-for" list and issue #19 (PowerPoint integration) and #57 (LibreOffice interface) are open and unimplemented.
- **Message** tab shows free text on the projection screen. Issue #2 (live text edit support) is open.

### Media (images, video, audio, backgrounds)

- **Backgrounds:** an image library under `<data dir>\Backgrounds` (subfolders allowed; thumbnails in `Backgrounds\[Thumbnails]`, 80x60 default). The song/image code scans for `.jpg` and `.jpeg` in the main collection; the main window's slideshow and image browsing also pick up `.png`, `.bmp`, `.gif` in directories. The website says JPEG is the supported type. Twelve sample photos are bundled; two Creative-Commons background packs (Backgrounds 1, 25.1 MB; Backgrounds 2, 43.8 MB) are downloadable.
- **Image management:** search images by file name, history, favorites (Alt-click a slide image), image stack for queuing (Ctrl-click), "Check thumbnails" cleanup, menu import of images (since 1.5.0).
- **Background fit:** Fill (default), Fit or Stretch; background colour per slide or a global back colour.
- **Slideshow:** pick a folder, select all/none images, mode Automatic with a duration per image, or Manual, Start/Stop.
- **Web video:** YouTube or Vimeo video by ID, shown fullscreen on the projection screen in an embedded browser (YouTube parameters `autoplay=1&controls=0&modestbranding=1&rel=0&showinfo=0`; Vimeo `autoplay=1` with badge/title hidden). Marked "experimental" on release; needs internet.
- **Local video and audio:** not supported. Attempts with CefSharp and VLC were left on unmerged branches. No audio playback.

### Live input (cameras, NDI, capture)

- None. The nearest feature is chroma keying (below) for an external video mixer.

### Text styling and themes/templates

- **Master formatting** (Settings): main and translation fonts (name, size, style), colours, outline (on/off, colour, strength), shadow (on/off, colour, size, direction in degrees, distance, a "Smooth shadow" option), line spacing (between lyrics; between lyrics and translation), horizontal offset of the translation, padding (text, header, footer, horizontal and vertical), text orientation (left/centre/right, top/middle/bottom for text, header, footer), "Downscale fonts" auto-shrinks text that does not fit, and "Use master formatting" master switch. Defaults: Calibri 50.25 pt bold, white with a 1 px black outline and shadow, padding 80 px.
- **Additional information** shown on slides: copyright, CCLI number, song book, author, publisher, each with a position of None, First slide, Last slide or Always. Defaults: copyright and licence number last slide, song book and author first slide, publisher none.
- No theme or template library: styling is global plus per-song override, and the only per-slide choice is the background.

### Transitions and animations

- Cross-fade only. Fade time for text and for background are separate settings (default 1000 ms; changeable, and issue #36 asked for finer steps). Blackout also fades. Implemented as WPF storyboards on opacity.

### Audience output and multiple screens

- One borderless projection window is created for **every non-primary screen**; all show the same content. With no second screen the main screen is used and a message says so. The screen is rescanned on Windows display changes (`SystemEvents.DisplaySettingsChanged`, a manual "Rescan screens" menu item, and a "Screen settings" toolbar button that opens the Windows display-settings dialog via `displayswitch.exe`/`desk.cpl`).
- **Presentation on/off:** F8 on, F6 off, F7 blackout (with fade). Toolbar buttons mirror them.
- Resolution handling: the text layer is rendered at the projection screen size, so 4:3, 16:9 and 800x600 screens are supported; a debug mode draws the resolution and text-box rectangles on the output.
- Multi-screen with different languages per screen is a long-open idea (issue #3), and issue #114 asks for more than three monitors.

### Stage / confidence display

- None. All screens show the audience view.

### Remote control and mobile apps

- None. Issue #55 (control from a tablet) is open and unimplemented. Windows-only desktop app.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)

- **Chroma keying mode** (since 1.3.0): replaces all background images and colours with a chosen key colour (default lime; blue or green by setting) for downstream keyers and video mixers. Toggle from toolbar or menu "Presentation, Chroma keying (blue/green screen)"; the state persists across restarts.
- No NDI, alpha-channel output (issue #87 open), SDI or OBS integration.

### Timers and messages

- Message tab only. No countdown or timer (issue #68, "Show countdown", is open on the 1.5.0 milestone); no RSS feed items (issue #90).

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)

- **CCLI SongSelect:** import of `.usr` song files; copy/paste lyrics import with the CCLI number; song statistics for CCLI reporting; CCLI number shown on slides. No online SongSelect or CCLI reporting API.
- No Planning Center, MIDI, DMX, Stream Deck or other control integrations.

### Cloud, sync and collaboration

- None. A server-based sync of song and image files and "cloud service integration" appear as wishes (website "planned features" in 2013; issue #39). The only network feature is the update check.

### Import / export and backup

- **Native format:** PowerPraise `.ppl` (XML, "version 3") and an "extended" PowerPraise `.ppl` that adds extra fields. Both read and write; saving a song in another format is blocked with "The song cannot be saved in this file format".
- **Import only:** OpenLyrics `.xml`; CCLI SongSelect `.usr`; PowerPraise `.ppl`; the 2015-2016 posts also mention OpenSong XML import, handled through the same import path (OpenSong is referenced in the editor and main window code; no separate OpenSong reader class exists in `Core/Persistence`, so how it is parsed was not verified). A SongBeamer `.sng` test file exists in the test resources but no SongBeamer plugin is registered.
- **Database import:** PraiseBox and WorshipSystem Access databases through `Microsoft.ACE.OLEDB.12.0` (needs the Microsoft Access 2010 Runtime); the Import menu has Song file..., PraiseBox database..., WorshipSystem database..., Images... and Bible file...
- Importer dialog lists the songs in the source with a preview of contents, select all/none, and an option to open the imported songs in the editor.
- Setlists `.pbpl`; statistics XML; settings in the .NET user-settings file. No cloud backup; the user copies the data folder (`Documents\PraiseBase Presenter\` with `Songs`, `Backgrounds`, `Bibles`, `Setlists`).
- No export to PDF/PowerPoint/OpenLyrics.

### App, settings and languages

- User interface in **German and English** (resource files `*.resx` and `*.en-US.resx`); language switch from the Tools menu (fixed in 1.2.4). Song language/tag/part lists are editable.
- Settings dialog tabs: Common (data directory, background colour and image fit, chroma key colour, downscale fonts, smooth shadow, debug mode, loading screen), Song defaults (parts, languages, tags), Master formatting.
- "Reset all settings to factory defaults" button, settings migrated between versions (since 1.2.1).
- Update check against `http://praisebase.org/ws/version.xml` with an update dialog; "Report error" opens the GitHub issues page; help opens the website documentation (the `/dokumentation` URL it points to now returns 404, so no manual is available).
- Keyboard shortcuts (main window): F1 help, F2 song search, F3 song editor, F4 song browser, F6 presentation off, F7 blackout, F8 presentation on, F9 metadata editor; Down/Up next/previous song, PageDown/PageUp next/previous slide, R/C/P/B/1-4 jump to part. Mouse modifiers on a slide click: Shift toggles the link between layers, Ctrl uses the image stack, Alt adds the background to favourites.

### Licensing and pricing

- Free software under GPL-3.0; no cost, no registration, no ads, no tiers. Distribution as an MSI (per-machine install, shortcuts on desktop and Start menu) or the `.exe` bundle from 1.4.0 that installs .NET 4.6 first. Support: GitHub issues and a contact form on the website. Donations were solicited once (2018). The site displays no price.

## Innovative ideas

1. **Foreground and background as separate layers.** Text (song, message, Bible, web video) and background images are controlled separately, with a "link" toggle and modifier keys to invert it per click.
2. **Quality flags on songs.** Each song carries flags for spelling, missing or wrong translation, missing images and poor text distribution. The song browser filters by them, so the library can be cleaned up over time.
3. **Translation line on every slide.** Each song can carry a translation shown on the same slide in its own font.
4. **Usage statistics from saved setlists.** Song use is counted from saved setlists across a date range, aimed at CCLI reporting.
5. **Chroma key output for a mixer.** A keyable output gives external video mixers clean lyrics.
6. **Section jump keys.** R or C jumps to the chorus, P to pre-chorus, B to bridge, and 1–4 to verses.

## Tech stack

### Confirmed

- **Language and runtime:** C# on .NET Framework 4.6 (`TargetFrameworkVersion v4.6` in `PraiseBase Presenter.csproj`, `Core Libraries.csproj` and the test project; `app.config` `supportedRuntime ... .NETFramework,Version=v4.6`). Earlier releases targeted .NET 3.5 SP1 (installer condition, website system requirements). The language mix on GitHub is C# 909,862 bytes and 85 bytes of batch.
- **Solution layout** (`PraiseBase Presenter.sln`): `Presenter` (WinExe, assembly name "PraiseBase Presenter", 63 `.cs` files), `Core` (class library "Core Libraries", 107 `.cs` files; models, persistence, projection layers, managers), `Test` (45 `[TestMethod]` tests using `Microsoft.VisualStudio.QualityTools.UnitTestFramework` for the PowerPraise, OpenLyrics, CCLI, statistics and song-text code), `Installer` (WiX MSI project) and `Bundle` (WiX bootstrapper).
- **Operator UI:** Windows Forms (`System.Windows.Forms`; `MainWindow.cs` is 2,882 lines with a 1,937-line designer file; separate forms for settings, song editor MDI, metadata editor, statistics viewer, importer, song browser). Localised by `.resx` files.
- **Output rendering:** the projection window is a borderless WinForms `Form` per screen (`FormBorderStyle.None`) that hosts a **WPF** `UserControl` through `System.Windows.Forms.Integration.ElementHost` (references: `PresentationCore`, `PresentationFramework`, `WindowsFormsIntegration`, `System.Xaml`, `WindowsBase`). The control is `ProjectionControl.xaml`: stacked `Image` elements (background front/back, text front/back), a `Rectangle` for blackout and a `WebBrowser` for web video, with `Storyboard` opacity animations for fades.
- **Text rendering:** `TextLayer` draws slide text with GDI+ (`System.Drawing`: `Graphics.DrawString`, `GraphicsPath`-style outline and shadow passes, `TextRenderingHint` variants, `SmoothingMode.HighQuality`) into a `Bitmap` the size of the output; the bitmap is converted with `Imaging.CreateBitmapSourceFromHBitmap` and cross-faded by WPF. Background images are rendered by `ImageLayer` into another bitmap. The same layer code produces the preview image in the operator window.
- **Web video:** WPF `WebBrowser` (Internet Explorer/Trident engine) navigating to an HTML string with an `<iframe>` to `https://www.youtube.com/embed/<id>` or `https://player.vimeo.com/video/<id>`; meta tag `X-UA-Compatible: IE=Edge`. Experimental branches for CefSharp (`fix-video_play`) and VLC (`vlc`) exist but are unmerged.
- **Storage:** plain files. Songs as PowerPraise XML `.ppl`; setlists `.pbpl` (XML); statistics XML; Bibles Zefania XML; images JPEG with generated thumbnails; settings in the .NET `Settings` mechanism (`app.config`, user settings). No database. Access databases (PraiseBox, WorshipSystem) are read only for import through OLE DB (`Microsoft.ACE.OLEDB.12.0`).
- **Libraries:** `log4net` (checked in as `lib/log4net.dll`, config `log.config`), `MoreLINQ` 3.1.0 and `System.ValueTuple` 4.4.0 (NuGet `packages.config`, `targetFramework="net46"`). Song file plugins are discovered by reflection (`SongFilePluginFactory` instantiates every `ISongFilePlugin` type).
- **Networking:** only an HTTP GET of the update XML (`XmlTextReader` on `http://praisebase.org/ws/version.xml`) and the embedded web browser; no server, WebSocket or remote-control port.
- **Packaging and updater:** WiX Toolset 3.10 MSI (per-machine, `InstallScope="perMachine"`, bootstrapper bundle with `NetFx46Web`), `Installer/Distribution` holds sample songs, Bibles and backgrounds. No self-updater: the user is shown the new version and downloads the MSI.
- **Build tooling (from the website):** Visual Studio 2015 Community, WiX 3.10.x, Git for Windows, TortoiseGit.
- **OS requirement:** Windows 7 or later, 1024x768 screen, 800x600 projector (website); .NET 4.6 installed by the bundle; the Access Runtime for database import.
- **Source hosting history:** Google Code SVN (from 2008), GitHub (from late 2014; `PraiseBase-Presenter` organisation, repo created 2014-12-11; 13 stars, 7 forks, 36 open issues in the API as of 2026-12-03).

### Inferred

- **Display model:** because one `ProjectionWindow` is made per non-primary screen and all receive the same bitmap, the program has a single logical output; the "Stage" idea does not exist. The reason for a WinForms host with an `ElementHost` is probably legacy (the app started in WinForms, WPF added in 2008-10-26 for fading, per the commit "Added fading using WPF forms").
- **Performance:** text is rasterised by CPU GDI+ at output resolution on every slide change, then composited by WPF (hardware-accelerated by WPF itself). No GPU text path; fine for lyrics, not for video.
- **No sandbox or Linux path:** heavy reliance on `System.Windows.Forms`, WPF, `SystemEvents`, `displayswitch.exe`, OLE DB and the IE-based `WebBrowser` makes a Mono/Linux port impractical; the website says a Mac version lacked developers and knowledge.
- **Maintenance state:** no commits after 2021-01-06 and no response to the 2019 issues, so the project is effectively abandoned even though the website and downloads remain online (and the footer shows ©2026 as a WordPress theme default).

## Sources

- https://github.com/PraiseBase-Presenter/PraiseBase-Presenter (cloned; README, source tree, `Presenter/*.csproj`, `Core/*.csproj`, `packages.config`, `app.config`, `Installer/Product.wxs`, `Bundle/Product.wxs`, `Changelog.md`, `support/version.xml`, tags, branches `WPF`, `vlc`, `fix-video_play`, git log of 835 commits)
- https://github.com/PraiseBase-Presenter/PraiseBase-Presenter/blob/master/Changelog.md
- https://github.com/PraiseBase-Presenter/PraiseBase-Presenter/issues (113 issues and 6 milestones read through the GitHub API; releases 1.1.1 to 1.4.0 and contributors via the API)
- https://api.github.com/repos/PraiseBase-Presenter/PraiseBase-Presenter (repo metadata, languages)
- https://praisebase.org/ and https://praisebase.org/en/ , https://praisebase.org/en/features/ , https://praisebase.org/en/downloads/ , https://praisebase.org/en/development/ , https://praisebase.org/en/blog/ , https://praisebase.org/en/contact/ , https://praisebase.org/en/newsletter/
- https://praisebase.org/en/2015/06/version-1-2-2-released/
- https://praisebase.org/en/2015/09/version-1-2-3-released/
- https://praisebase.org/en/2015/09/version-1-2-4-released/
- https://praisebase.org/en/2016/02/version-1-2-5-released/
- https://praisebase.org/en/2016/04/version-1-2-6-released/
- https://praisebase.org/en/2016/08/version-1-3-0-released/
- https://praisebase.org/en/2016/12/version-1-4-0-released/
- https://praisebase.org/en/2018/06/continuation-of-development-in-year-2018/
- https://praisebase.org/de/2018/04/weiterentwicklung-im-jahr-2018/ (listed; the English post was read)
- https://praisebase.org/downloads/PraiseBase_Presenter-1.5.0.0.msi and the other installer URLs on the downloads page (headers only: existence, size, date)
- https://praisebase.org/dokumentation (404)
- https://web.archive.org/web/20130616030544/http://praisebase.org/ (2013 home page), /features/, /projekt/, /entwicklung/, /2012/09/neue-webseite/, /2012/09/version-1-1-0-verfugbar/, /2012/09/version-1-1-1-verfugbar/
- https://web.archive.org/web/20131030023939/http://praisebase.org/2012/07/version-0-10-7-2-verfugbar/ (and the not-archived /2010/07/version-0-10-7-1-verfugbar/)
- https://web.archive.org/web/20150103114928/http://praisebase.org:80/ (2015 home page)
- http://www.techniknetz.ch (Swiss non-profit association linked from the site)
- https://www.g2.com/products/praisebase-presenter/reviews (listing, no reviews)
- Web searches for third-party reviews and German-language coverage (nothing substantive found)
