# Datasoul

Datasoul is a free, open-source Java Swing desktop program for managing and projecting song lyrics, Bible texts, images, videos and alerts in church services, with a separate "stage" output for musicians and a chord and guitar-tab song library. It was written mainly by one developer, Samuel Lucas Vaz de Mello (SourceForge user `svmello`, about 743 of 890 commits in the Git history, counting his several name spellings), with a second SourceForge administrator, `eduschnell`, who made 103 commits, almost all in 2006, and a few translators. The developers' countries are not stated anywhere. The project listed Brazilian Portuguese and German as its languages, and a 2005 predecessor page signed "Samuel Mello" was hosted on a Federal University of Paraná (`ufpr.br`) domain, which suggests Brazil but is not stated. It is licensed GPL: SourceForge lists GPL-2.0, and a 2012-02-21 commit message says the license was changed from "GPLv2-only to GPLv2 or later". It is free, with no paid tier. Platforms: Windows, Linux (Debian/Ubuntu .deb and RPM) and macOS, all via Java. The SourceForge project was registered on 2006-01-11 and the first public release found is 1.0 (2008-03-21). The last release with downloadable installers visible in the sources is a 2.1 beta (2.1-b1, September 2012); the source tree's last version is 2.1-b2 (2013-11-16) and the last commit is dated 2013-11-24. The project is effectively dormant. It had 17 open or closed issues on the GitHub export and 26 on the Google Code archive. Researched on 2026-12-03 from the SourceForge project and file pages, the Wayback Machine copies of the Google Code project (home, wiki, download list, issue list), and a clone of the GitHub export `google-code-export/datasoul` (source tree, build files, packaging scripts, and the full commit log). The Datasoul web site (`datasoul.sourceforge.net`) and the Google Code archive pages themselves did not load through the tools used; the Wayback copies of them did.

## Development history

Development ran in three bursts: 2006 (first working version, mostly by `eduschnell` and `svmello`), 2008-2010 (numbered releases 1.0-1.3 and then the 2.0 betas), and 2010-2012 (2.0, then a rewrite of video playback for 2.1). Commits per year in the Git history: 2006: 272, 2007: 21, 2008: 83, 2009: 153, 2010: 301, 2011: 24, 2012: 28, 2013: 8 (890 in total). Early history came from CVS and was converted to Git, so some commits are dated 2006 with messages such as "*** empty log message ***".

| When | Version | What landed |
|---|---|---|
| 2005-10-17 | (predecessor "Datashow") | A separate SourceForge project, `datashow`, signed "Samuel Mello 2005-10-17", describes "an application to display lyrics or other texts in a projector, intended to be used in church's services", GPL, Windows, multiple monitors, with a "Functional Specification Draft" and a beta labelled "Prototipo 7". The page does not mention Datasoul; the link is an inference from the matching name. |
| 2006-01-11 | (initial check-in) | SourceForge project registered; first commit "initial checkin". Early commits: template serialization (Feb), first PreviewPanel (Feb), service item zoom (Feb), first Render (Mar), video controls (Mar), slide selection (Mar), a native SDL-based display engine (Mar, "SDL_bgrab library"), Swing display engine and timer (Mar), italic and image stretch in templates (Apr), display-engine selection (Apr), fade transition between slides (May), show/hide (May), first remote rendering support (2006-06-23), keyboard shortcuts F4-F8 (Jul), compressed template files (Jul), template filters and solid-colour background (Aug). A "Version 60814" tag appears on 2006-08-15 and "Update alpha version number" on 2006-08-04. |
| 2006-11 | (alpha) | New splash screen, help panel, alert history, a ChordsDB (2006-11-24), keyboard-shortcut help, "SDL Live Render - native component" (2006-11-23). |
| 2007 | (quiet year) | 21 commits: optimizations, chord line marker "=", a `getSong` method. |
| 2008-01 to 2008-03 | 0.9, 0.92, 0.93 (RC2) | Move to Java 6 without Swing extensions (2008-01-19), GPL header added to every source file, i18n corrections, build system sets the version number automatically (2008-02-09 to 2008-02-16). |
| 2008-03-21 | 1.0 | First SourceForge download set: Windows installer (5.5 MB), source tar.gz (1.7 MB), Mac OS X installer app zip, Debian .deb (5.2 MB). |
| 2008-04-06 / 2008-04-13 | 1.1 | German translator added (Bastian Germann, 2008-04-06). 1.1 release files: Windows installer (5.6 MB), Linux installer .bin (5.3 MB), .deb, .rpm, OS X app zip (10.4 MB), source. |
| 2008-08-15 | 1.2 | New service list screen (May-June), chord shapes added to the PDF output (2008-06-22), a "Live monitor" (2008-06-24), i18n for 1.2. |
| 2009-01-11 / 2009-03-14 | (EasyWorship import tool) | An EasyWorship importer written in Delphi (`import-tools/EasyworshipImporter`, .dpr/.pas files) was added to the repository on 2009-01-11 and uploaded to SourceForge as `EasyWorshipImportTool.zip` (458.2 kB) on 2009-03-14. |
| 2009-03 to 2009-06 | (Bible work) | "Initial support to bible text" (2009-03-13), Bible Installer (2009-04-18), jSword libraries added, "Changed to SystemLookAndFeel" (2009-04-16), new Windows installer (2009-06-07), RPM support (2009-06-05), "Added check for persecuted countries in bible installer" (2009-06-11), search extended to author, copyright and source (2009-06-11). |
| 2009-06-12 | 1.3 | Last 1.x release: `Datasoul-1.3.exe` (4.7 MB), `Datasoul-1.3-MacOSX.zip` (4.8 MB), `datasoul_1.3_all.deb`, source tar.gz (4.5 MB). This is the "Download Latest Version" still shown on SourceForge. |
| 2009-12 to 2010-03 | (2.0 groundwork) | German translation (2009-12-05), template metadata (2010-02-16), "Present Automatically" option to skip the preview panel (2010-02-20), stage output only allowed with 2+ monitors (2010-02-26), first GStreamer output (2010-03-05), generic attachments (2010-03-12), video service item (2010-03-17). |
| 2010-03 to 2010-06 | (2.0 groundwork) | Chord detection by regex (2010-03-26), transposition panel and guitar tabs in the song editor (2010-03-27), export/print of a single song (2010-03-28), online update checker (2010-03-31), "Monitor Output" renamed "Stage Output" (2010-03-31), online usage statistics (2010-04-03), working chord transposition (2010-04-05), French (Canada) translation by Jean-Philippe Robichaud (2010-05-10), template rendering moved into the GStreamer process (2010-05-15), Google App Engine statistics and latest-version service imported (2010-06-12). |
| 2010-06-15 | 2.0 beta 1 | Download list: `Datasoul-2.0_beta1-Windows.exe`, `-MacOSX.zip`, `.deb`, `.rpm`, source. |
| 2010-06-17 | 2.0 beta 2 | Fixes to chords in sample songs. |
| 2010-07-14 | 2.0 beta 3 | jSword helper and Bible verse list options; German strings; Bible deletion fix; PowerPoint/ODP import began in the following days (2010-07-18 to 2010-07-29: slides to images, slides to songs, via OpenOffice). |
| 2010-09-12 | 2.0 beta 4 | Timer auto-start option, OpenOffice path setting, files can be opened from the command line (2010-08-31), F10 shortcut removed because it opens the menu (2010-09-08), faster image display. First remote-display code started the next day (2010-09-13). |
| 2011-03-27 | 2.0 beta 5 | French (Canada) update; per the wiki's "What's New": "Remote Displays", "Better performance for image items" and "Fixed issues with newer gstreamer versions". |
| 2011-06-18 / 2011-06-23 | 2.0-v1 | "Added online publishing feature" and a web service (Google App Engine) with Google Analytics; German strings for it; first stable 2.0. Download set (Jun 2011): Windows .exe (5.2 MB, 17,775 downloads at the time of the archived list), Mac .zip (5.3 MB, 1,689), Debian .deb (5.2 MB, 1,422), RPM (5.2 MB, 135), source (816 kB, 118). |
| 2011-06-26 | (post 2.0) | "New feature: Accept Alerts from Network" (the alert web form). |
| 2011-08-15 | (post 2.0) | gstreamer-java upgraded to 1.5, pipeline cleanup on stop. |
| 2012-01-31 | (2.1 work) | "Removed gstreamer"; VLC (via `vlcj`) introduced on 2012-02-04: seek in videos, VLC background handling, single task-bar entry via a `JWindow`, remote displays re-implemented (2012-02-08 to 2012-02-21), macOS support through vlcj 1.2.2, vlcj upgraded to 2.0, window positioning for multiple monitors. |
| 2012-02-21 | 2.1 b0 (source) | Version set to 2.1-b0; licence changed from GPLv2-only to GPLv2-or-later ("to allow linking with GPLv3 and AGPL packages"); installers updated to bundle VLC 2.0; native binaries moved into a Git submodule `datasoul.binaries`. |
| 2012-03 to 2012-05 | 2.1 beta 0 | Beta downloads: `datasoul_2.1-b0_all.deb` (4.7 MB, Mar 2012), `datasoul-2.1-b0-source.tar.gz` (830 kB), `Datasoul-2.1-b0-MacOSX.zip` (36.3 MB, Mar 2012), `Datasoul-2.1-b0-Win32_64.exe` (64.2 MB, May 2012, 857 downloads at archive time), with "Support for Windows 64 bits" (2012-05-05). |
| 2012-09 | 2.1 beta 1 | `datasoul_2.1-b1_all.deb` (4.7 MB, Sep 2012, 194 downloads at archive time). Source change: "[Issue 11] Ensure libjawt is loaded in linux" (2012-09-08). The project home page called 2.1 a public beta: "should NOT be used in production". |
| 2013-01-23 | (packaging) | Debian packaging fixes; jar moved to `/usr/share`. |
| 2013-06-04 | (SourceForge last update) | The SourceForge summary now reads "We are moving to Google Code". |
| 2013-11-12 to 2013-11-24 | 2.1-b2 (source) | "Fixes for Remote Display functionality" (2013-11-12), "Version 2.1-b2" (2013-11-16), Java 1.7 project settings, fix for alerts with multiple outputs, a timer bug introduced by remote displays, templates sorted alphabetically in the alert form, and "Added PublicHTTPD. Still missing configuration options to enable it" (2013-11-24). This is the last commit in the Git history. |
| 2015-03 | (archive) | Google Code shut down; `google-code-export/datasoul` (created 2015-03-12) and forks `samuelmello/datasoul` (2015-03-14), `cjkumarcj/datasoul` (2015-06-02), `EricHigdon/datasoul` (2016-04-10), and an AUR archive `aur-archive/datasoul-git` (2015-08-15) appear. None of them has later commits. |

### Patterns

- Cadence: 1.x releases came every 1-10 months in 2008-2009; five 2.0 betas in about nine months (2010-06 to 2011-03); then one stable 2.0 and a VLC-based 2.1 beta series with only two public installer sets after 2012-03. No release is dated after 2013.
- Beta channel: 2.0 betas were public downloads; the 2.1 line was labelled "Beta" on Google Code and never reached a final version. The project home page for 2.1 listed VLC 2.0 and Java 7 as requirements.
- Direction: song and template editing first (2006-2008), then Bible texts, video backgrounds and stage output (2009-2010), then online services (update check, usage statistics, published service plans, alert web form, remote display) in 2010-2011, then a replacement of the video engine in 2012.
- Recurring problems visible in the issue list: video backgrounds not selectable on Windows 7 and macOS, installation errors on Ubuntu, "no video on ubuntu 12.04", high CPU with video backgrounds, "Does not open in Windows 8", "Will not launch in Ubuntu 14.04". These come from the GStreamer/VLC native dependencies.
- Ownership: single maintainer for the whole life of the project; translators contributed German (Bastian Germann) and French Canadian (Jean-Philippe Robichaud). No company or funding is mentioned. No pricing or subscription changes (always free). The online usage statistics and update check were opt-in settings (`onlineUsageStats`, `onlineCheckUpdate`) with a grant dialog (`UsageStatsGrantDialog`).
- Controversies: none found. One user comment on the wiki Backgrounds page (Nov-Dec 2011) reports that Video and Live Video backgrounds could not be selected on Windows 7 and macOS; a reply points to GStreamer packages.

## Features (current version)

"Current" means the 2.1-b2 source tree (last commit 2013-11-24) and the 2.0-v1 / 2.1 wiki and home-page text. The program was never feature-frozen after 2.1-b2. Everything is free.

### Main window and service planning

- The main window has: (1) main toolbar, (2) Service Plan, (3) Song Library, (4) Display Controls, (5) Output Controls with a Black button and show/hide speed controls, (6) Alerts, (7) Output Windows (an exact copy of the outputs), (8) Preview Item.
- A service plan is a chronological list of service items; items are added by drag and drop from the Song Library. Plans can be saved to and opened from files (the service file extension was not confirmed in the sources read; the Debian package registers a MIME type `application-x-datasoul-servicelist` and the Windows installer registers a file association).
- Item types in the code: Song, Text (messages and Bible verse lists), Image list, Video, Generic attachment (opens an external file), and "contentless" items.
- A preview/live model: items are put in a Preview panel and then made Live; the "Present Automatically" option skips the preview panel. A "Preview Items" feature lets an item be viewed without sending it to the projector.
- An option adds an empty slide between service items; a text item can be split into slides by a line containing `==` and into sections by `===` (the editor help text); text can also be split into slides of N lines ("Split in slides of").
- "Unselect Slide" button in the live panel (added 2009-06-05).
- A timer in the service list tracks durations ("Track Duration"), with an option to start the timer automatically.
- "Quick fixes for slides": edit text in the preview and live tables (added 2006-04-08).
- Export of the service plan as PDF or RTF (see Import/export).
- Publish the service plan online (see Cloud).

### Songs and lyrics

- Song library of `.song` files (`Song` class extends `TextServiceItem`): title, author, copyright, source, observations, lyrics, simplified and complete chords.
- Search over title, author, copyright and source (2009-06-11); `SongsSearchPanel`.
- Lyrics split into slides; a chorus marker splits text into chorus sections (`CHORUS_MARK`) and a slide-break marker splits slides.
- Songs can be imported from PowerPoint or OpenOffice Impress presentations (text extracted into a new song; needs manual fixes), and from EasyWorship through a separate Delphi tool (see Import/export).
- A song-editor "view" is selectable (`view="Title"` default).
- The English UI strings live in `internationalize.properties` (227 lines, with three translation bundles of 390-397 lines in the 2.1-b2 tree).

### Chords and music

- Songs handle both lyrics and chords; a line is recognised as a chord line by a regex (`[A-G]{1}([a-z0-9#+/-]*\(*\)*)*`), and a line beginning with "=" marks a chord line (2007).
- Chord transposition panel in the song editor (2010-03 to 2010-04).
- Guitar tabs in the song editor with a "Guitar Tabs Catalog" button (2010-03-27/28); chord shapes (diagrams) from a `ChordsDB` and a chords manager/editor; chord shapes are included in the PDF output (since 1.2, 2008-06-22).
- Printouts of a service containing the event summary and notes, text of all text items, lyrics and chords of every song and the guitar tabs used, "to send to musicians to practice in advance"; export of a single song (2010-03-28).
- No OpenLyrics support: "Support OpenLyrics format" stays in the feature backlog and is Google Code issue 24.

### Bible / Scripture

- Bible texts through JSword 1.6 (the Sword Project / CrossWire modules): `BibleInstaller` installs modules, `BibleTextPanel` and `BibleVerseListPanel`/`BibleVerseListEditorForm` pick verses; verse lists can be split by options (2010-07-07 `SwordHelper`).
- A Bible deletion option (fixed 2010-07-14).
- A check for "persecuted countries" in the Bible installer was added on 2009-06-11 (the code's behaviour was not inspected further).
- Google Code issue 7 "Canevas property not set when using 'list of verses'" remained open.

### Slides and presentations (PowerPoint/PDF/Keynote)

- PowerPoint (.pps and others) and OpenOffice Impress files can be used three ways, per the wiki: as an attachment item that launches the external application (full effects but no Datasoul alerts or stage output); as an Image List item, where each slide becomes an image (alerts, stage output and all other features work, no transitions or animations); or imported as a song.
- Conversion needs OpenOffice 3 (`soffice`; default path `/usr/bin/soffice` on Linux, `c:\Program Files\OpenOffice.org 3\program\soffice.exe` on Windows, `/Applications/OpenOffice.org.app` on macOS); the path is configurable. A helper converts ODP/PPT to `.odp` and then to `.jpg` per slide, in a background thread with a timeout and a Cancel option (2010-07-18 to 2010-08-20).
- Slides can also be exported as a PDF "exactly as displayed" for use without Datasoul. No PDF import and no Keynote support was found.

### Media (images, video, audio, backgrounds)

- Backgrounds have three kinds: Static (image or single colour), Video (a file looped forever) and Live Video (the default capture device: webcam, TV card, etc).
- Image list service items accept `.jpg`, `.png`, `.gif`, `.bmp`.
- Video service items play a video file through VLC (`VlcjBackgroundFrame`, `EmbeddedMediaPlayer`), with a seek bar and a pause button enabled or disabled by VLC state (2012-02-04). 2.1 beta claims Full HD video as a background on an "AMD Athlon X2".
- Attachments: any file can be added as a link or embedded and opened with its associated application when the output window is visible (2010-03-12/17).
- No audio-only player was found in the sources.

### Live input (cameras, NDI, capture)

- Live video background from the default capture device only (webcam, TV card). No NDI, SDI, or capture-card selection in the sources read.

### Text styling and themes/templates

- A template system defines how items are rendered: each template (`DisplayTemplate`) has a name, a target content type (Text, Song, Stage, Alert, Images), a width and height, a "keep background in transitions" setting, and a list of items.
- Template items: text items with font name, size, outline size and colour, font colour, alignment (horizontal and vertical), text width, text weight, underline, upper-case, and a content source (Title, Slide, Next Slide, Clock, Timer, Static, Alert); image items with a stretch option; a timer progress-bar item.
- Template editor with item layering ("To Front", "To Back"), drag and resize (hint about the Shift key), template manager with sorting, template filters per output (main, stage, alert, general), a template combo box in the text-item editor (2010-06-14), and template metadata with a preview thumbnail.
- Default templates shipped in the repository: song, Bible, empty, a preaching monitor, a song monitor, and alerts for "general", "nursery" and "parking" (PNG images with GIMP `.xcf.gz` sources).
- Templates are compressed bundles (compression added 2006-07-28); the wiki says remote displays require the same templates on every machine.
- Song fields can be shown in templates (author, copyright, source; enabled 2009-05-26).

### Transitions and animations

- A fade transition between slides (2006-05-18) with configurable transition speed ("Slide Change Transition Speed") and show/hide speed ("Show/Hide Speed", "Show Speed Controls"). No other transition types were found.
- Per template, the background can be kept or not during transitions.

### Audience output and multiple screens

- Two outputs: the main output (audience) and a monitor/stage output; each has its own resolution and window position settings (`mainOutputDevice`, `monitorOutputDevice`). The code lists screens through `GraphicsEnvironment`; the wiki states "Supports any display resolution (including widescreen)".
- Output windows use full-screen exclusive windows over the task bar (2010-04-21) or a `JWindow` (2012); a keyboard "Show"/"Hide" and a Black button blank the output.
- Windows are positioned for multiple monitors (fixed 2012-02-21) and a "Detect Monitors" setting exists.
- Output engines: a Swing renderer (`SwingDisplayWindow`/`SwingDisplayPanel`), with a separate background video frame in 2.1; GStreamer-based output in 2.0.
- Known issue: "Unity bar is visible over output" (issue 9).

### Stage/confidence display

- "Stage Output" (renamed from "Monitor Output") is a second screen for pastors or musicians that can show the current slide, the next slide, the clock and a timer, formatted by a stage template, and alerts.
- Clock formats: 24 h with or without seconds, 12 h AM/PM with or without seconds.
- Needs two or more monitors, per a 2010 commit.

### Remote control and mobile apps

- No mobile app. Two network features exist: (1) "Remote Displays": other computers running Datasoul mirror the master's content; enable "Accept Remote Displays" in the master's configuration, restart, and in the client choose Tools > Connect as Remote Display and enter a host name or IP. Videos and attachments are not supported, and the same templates must be installed. The server socket listens on TCP 34913 and passes serialized Java objects (`ObjectInputStream`/`ObjectOutputStream`). (2) A small embedded web server (NanoHTTPD) on port 8011 serves an alert form (text, main/monitor template, show on main/monitor, duration in seconds), usable from a phone browser (the page sets a mobile viewport meta tag), enabled by "Accept Remote Alerts".
- A second embedded web server `PublicHTTPD` on port 8012 serves a viewing page of the current service text items and last alert; the commit that added it states it was missing configuration options to be enabled, so it may not have been reachable in a release.
- The main window can be driven by keyboard shortcuts: F4 focus on the live item, F5 show output, F6 display controls, F7 alert controls, F8 timer controls, F9 black, F11 hide, F12 show, Ctrl+arrows (2006), and `<Num>+Enter` with focus on the preview or live item jumps to slide `<Num>`.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)

- None found.

### Timers and messages

- A timer manager supports four modes: off, forward (count up), backward (count down to a total) and backward with overdue (continues past zero). Timer controls are on a panel opened with F8; a timer progress-bar item is available in templates; the timer can auto-start with the service.
- Alerts: text messages shown on the main and/or stage output for a set duration, with a queue, history ("history on alerts" 2006-11-15), and a Cancel option. Alert templates for general, nursery and parking announcements are included. Alerts can be sent from a web form on the local network.

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)

- OpenOffice/LibreOffice (slide conversion), Sword/JSword Bible modules, VLC (video), EasyWorship (one-way importer), a Google Analytics–instrumented App Engine service (publish, update check). No Planning Center, SongSelect, MIDI, DMX or Stream Deck support was found.

### Cloud, sync and collaboration

- Publish: the Publish button in the toolbar asks for a title and description and returns a URL to share. Only songs and text items are published; published services stay available "for 30 days or until our storage quota permit". The service posts `title`, `content`, `locale` and `description` to `http://datasoul-presentation.appspot.com/service/`. The wiki example URL is `http://datasoul-presentation.appspot.com/service/2001-20lgern`. This service is Google App Engine (Java servlet, JPA/DataNucleus) code in `webservice/datasoulweb`; whether it still runs was not checked.
- Update check: GET `http://datasoul-presentation.appspot.com/latest-version`, response format `<NUMBER>;<NEW VERSION>;<URL>`.
- Usage statistics: an opt-in GET to `datasoulweb?` containing OS name, OS version and Java version, among others.
- The home page says "Easily sync database among several computers"; no sync code was identified beyond copying the storage folder (`~/.datasoul/data` on Linux, `C:\Documents and Settings\<user>\.datasoul\data` on Windows, `/Users/<user>/.datasoul/data` on macOS) or placing it on a shared folder via the Storage Location setting.

### Import/export and backup

- EasyWorship song import tool (Delphi, separate zip; needs both EasyWorship and Datasoul installed on the same Windows machine; copy the `songs` folder to move the library to another computer).
- PowerPoint/OpenOffice import as images or as songs.
- Export service as PDF (summary, text, lyrics, chords, tabs) or RTF (editable in OpenOffice Writer or Word); export slides as PDF; print a single song. The PDF/RTF code uses iText and iText-rtf.
- Service and template files are zip containers with XML and PNG images (`ZipReader`/`ZipWriter`, a `DatasoulFileVersion` field set to 2 in `FILE_FORMAT_VERSION`, and `SerializableObject` writing XML nodes).
- No cloud backup; "back up" means copying the storage folder.

### App, settings and languages

- UI languages: English, Brazilian Portuguese (pt_BR), German (de_DE) and French Canadian (fr_CA), as Java resource bundles (`internationalize*.properties`).
- Settings: monitor output toggle, monitor detection, clock mode, storage location, duration tracking, timer auto-start, OpenOffice path, accept remote displays, accept remote alerts, update check, usage statistics, main and monitor output device (position, size) and display engine, and template filters.
- Files can be opened from the command line (2010-08-31), including relative paths.
- Windows installer (NSIS) registers a file association for service-list files.

### Licensing and pricing

- GPL-2.0 (SourceForge) with a source-level change to GPLv2-or-later on 2012-02-21. Free. No registration, ads or paid tier; no CCLI licensing features.

## Innovative ideas

1. **Musician printouts from the service plan.** One printout carries the event summary and notes, every text item, and each song's lyrics, chords and guitar tabs "to send to musicians". The projection plan doubles as the band's rehearsal pack.
2. **Live video as a background type.** Alongside static and looping video, backgrounds can be the default capture device (webcam or TV card), with text over it. This was in a free Java app around 2010.
3. **Templates per content type and per output.** Each display template targets a content type (Text, Song, Stage, Alert, Images), and outputs filter templates, so the stage monitor and the audience screen render the same item differently.
4. **Alert templates.** Ready-made alert templates for "general", "nursery" and "parking" messages, shown over whatever is live.
5. **Duration tracking.** The service list tracks how long each item runs, with an option to start the timer automatically.

## Tech stack

### Confirmed

- Language and UI: Java, Swing. SourceForge lists "User Interface: Java Swing" and "Programming Language: Java"; the source tree has 111 `.java` files under `datasoul-src/src/datasoul` plus a bundled NanoHTTPD, and uses NetBeans form designer code (`// <editor-fold ... Generated Code>`, `nbproject/` directory). `javac.source=1.7` in `nbproject/project.properties`; the wiki says 2.0 is "written in Java 6". Build: Apache Ant (`build.xml`, `packaging/build-all.sh` calls `ant clean jar`).
- Libraries in `datasoul-src/lib` (2.1-b2): `vlcj-2.0.0.jar` (video), `jna-3.4.0.jar`, `jsword-1.6.jar` and `jsword-common-1.6.jar` (Bible texts), `iText.jar` and `iText-rtf.jar` (PDF and RTF), `jdom-1.0.jar`, `javatar-2.5.jar`, `commons-httpclient-3.1.jar`, `commons-codec-1.3.jar`, `commons-logging-1.1.1.jar`. In 2.0 the video library was `gstreamer-java` (r477 and later 1.5) with `jna-3.2.4`.
- Video playback: GStreamer via gstreamer-java in 2.0 (a separate GStreamer process, with a socket manager `GstManagerClient`); VLC via `vlcj` in 2.1 (the Debian package depends on `vlc (>= 2.0.0)`; the Windows installer bundles VLC 2.0; the 64.2 MB b0 installer size reflects this). Before GStreamer (2006), a native "SDL" display engine with `SDL_bgrab` and an `SDLLiveRender` native component existed.
- Output rendering: Swing-drawn windows; each template item is painted with Java 2D (`AttributedString`, Fonts, outlines).
- Storage: files, not a database. Songs are `.song` files in a storage folder (`~/.datasoul/data/songs`, templates and service-list folders alongside), config is a `datasoul.config` file, and templates and service lists are zip files with XML (`DatasoulFileVersion`). No SQL database in the desktop app.
- Remote display: raw TCP socket on port 34913 with Java object serialization. Alert form and public page: NanoHTTPD on ports 8011 and 8012. No authentication code was found in the files read.
- Cloud backend: Google App Engine (appengine-api-1.0-sdk-1.3.4, DataNucleus, JDO/JPA) in `webservice/datasoulweb`, base URL `datasoul-presentation.appspot.com`.
- Packaging: NSIS installer (`windows.nsi`, file association registry keys), Debian package (`DEBIAN/control`: `Depends: openjdk-7-jre, vlc (>= 2.0.0), desktop-file-utils`, launcher `java -Xmx512m -jar /usr/share/datasoul/datasoul.jar`), RPM made from the .deb with `alien`, a macOS `.app` bundle with `JavaApplicationStub` and `Info.plist`. Updater: only a "newer version available" notice from the App Engine service; no auto-install.
- OS requirements per the project: Windows with Java 6+ (Java 7 "highly encouraged" for 2.1), Linux with Java 6 (2.1: Java 7 and VLC 2.0), macOS 10.5+ with Java 6 (2.1: macOS 10.7). GStreamer was required for video in 2.0 on Windows and not available for macOS (hence "no installation package for GStreamer on MacOS").
- Version control: CVS originally (2006 empty log messages), Mercurial on Google Code (`.hgignore`, "mercurial repository"), then Git for the later work and the GitHub export (890 commits; submodule `native` pointing at `https://code.google.com/p/datasoul.binaries/`).

### Inferred

- A very small, volunteer-run project: one primary maintainer for 7+ years, no company. The 4.7-5.5 MB installers (without VLC) and a `-Xmx512m` launcher suggest a light application.
- The Datashow 2005 project is probably the earliest version of the idea by the same developer (same signature name, same church-lyrics purpose), but the sources do not say so.
- Because remote displays use Java serialization over an unauthenticated socket on a LAN, the feature was meant for a trusted network only. This follows from the code but the developers did not document it.
- The project is not maintained: the last commit is 2013-11-24, the SourceForge page still says "We are moving to Google Code" (a site that no longer exists), and the GitHub exports have no activity since 2015-2016. The JVM versions it targets (Java 6/7) are old, and the open issues report launch failures on Windows 8 and Ubuntu 14.04.

## Sources

- https://sourceforge.net/projects/datasoul/
- https://sourceforge.net/projects/datasoul/files/
- https://sourceforge.net/projects/datasoul/files/datasoul/
- https://sourceforge.net/projects/datasoul/files/datasoul/Datasoul%201.3/
- https://sourceforge.net/projects/datasoul/files/OldFiles/
- https://sourceforge.net/projects/datasoul/files/import-tools/
- https://sourceforge.net/projects/datasoul/reviews/
- https://sourceforge.net/p/datasoul/ (via a fetch agent)
- https://github.com/google-code-export/datasoul (cloned; source tree, `version.properties`, `nbproject/project.properties`, `packaging/`, `webservice/`, commit log)
- https://github.com/samuelmello/datasoul, https://github.com/EricHigdon/datasoul, https://github.com/cjkumarcj/datasoul, https://github.com/aur-archive/datasoul-git (found through the GitHub repository search API)
- https://web.archive.org/web/20131116024506/http://code.google.com/p/datasoul/ (project home)
- https://web.archive.org/web/20131116024506/http://code.google.com/p/datasoul/wiki/Overview, .../WhatsNew, .../DownloadInstall, .../Development, .../ExportPDF, .../ImportEasyWorship, .../OfficePresentations, .../PublishOnline, .../RemoteDisplay, .../Screenshots
- https://web.archive.org/web/2013/https://code.google.com/p/datasoul/wiki/Backgrounds, .../MainWindowOverview, .../ImportOffice
- https://web.archive.org/web/2013/https://code.google.com/p/datasoul/downloads/list (download list with sizes and counts)
- https://web.archive.org/web/2013/https://code.google.com/p/datasoul/issues/list (26 issues)
- https://web.archive.org/cdx/search/cdx?url=code.google.com/p/datasoul/* (list of archived downloads, e.g. beta1-beta5 and 2.1-b0/b1)
- https://datashow.sourceforge.net/ (2005 predecessor page, via a fetch agent)
- https://alternativeto.net/software/datasoul (listing only; no profile data, via a fetch agent)
- Web searches (SourceForge directory listings, Softpedia and eBibleTeacher listings). The Softpedia pages returned 403 and the eBibleTeacher review returned 410, so no content from them was used.
