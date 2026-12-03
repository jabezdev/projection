# EpicWorship and EpicWorshipNeo

EpicWorship is a free church projection application for songs, Bible verses, video and audio, made by Iyobo (Philip Iyobose) Eki, a solo developer (GitHub `iyobo`; first under the "BuffLogic"/"Quvizo" names, from April 2015 as eSific Interactive; the GitHub profile says Austin, TX, USA). Version 1.x (first public release December 2012, last release 1.4.8 on 2015-07-23) is a Java/JavaFX desktop app for Windows, macOS and Linux; its source file headers say GPL-3.0-or-later, but the repository has no LICENSE file. A planned Electron/React rewrite ("EpicWorship 2", then "EpicWorshipNeo", MIT-licensed repo, package version 2.0.0) stopped in May 2019 as an unfinished prototype with no releases. A separate public repository, `epicworship-releases`, then published a closed-source "EpicWorship 0.1.0 — Test 2" pre-release on 2026-10-15 (installers for Windows x64 and macOS Apple Silicon/Intel; "Application source is private"). Researched on 2026-12-03 from the GitHub repositories (cloned and read), the GitHub API, Internet Archive snapshots of esific.com and iyobo.co, a Softpedia changelog snapshot, AlternativeTo (archived), appmus.com and web search. The original product websites are offline; Softpedia and AlternativeTo block direct fetches.

This dossier covers three code lines that share a name: (1) the Java app 1.x, which is what almost all feature information refers to; (2) the 2016 and 2019 Electron prototypes; (3) the 2026 closed test build, about which only the release notes and file names are public.

## Development history

| When | Version | What landed |
|---|---|---|
| 2012-12-17 | (listing) | EpicWorship added to AlternativeTo by user "ItaloCZaina" (a later contributor to the repo). |
| 2012-12-18 | 1.0.15 | Softpedia changelog: "Brand New Professional, User Interface for the Director"; centralised data, so the same production data shows in every installation (database folder `epicdb` moves to `C:\Users\<user>\BufflogicData\EpicWorship\`). |
| 2012-12-18 | 1.0.16 | Bible translations: 4 built in (KJV, ESV, Amplified, The Message); external OpenSong-format Bible XML files can be added; bug fixes; Help menu functional. |
| 2012-12-23 | 1.0.3.0 | Fixes a hang where EpicWorship was unable to save songs. |
| 2013-06-06 | 1.0.3.2 | Small UI improvements, such as clearing the screen from several places. (The About dialog in the 2015 source still says "1.0.3.2".) |
| 2013-09-19 | 1.4.0.1 | Fixes "some critical" problems in the just-released 1.4.0.0. |
| 2013-10-07 | 1.4.3.0 | Much faster startup; better screen selection and UI; black-out button in the Live quik-panel; download size reduced 25%. |
| 2014-08-20 | (repo created) | Git repository `epicworship` created with an initial commit (originally under the `esific` organisation, which now redirects to `iyobo/epicworship`). |
| 2014-09-11 | issue #1 | Mac OS X 10.9 / Java 1.7.0_45: "Open Bible" button throws an exception. |
| 2015-01-27 | (commit) | "New Stroke Style", contributed by Ítalo C. Zaina. |
| 2015-02 | issues #3, #4 | Users report that Java 8 does not work. |
| 2015-04-25 | (company) | eSific blog post "Quvizo becomes eSific Interactive"; site esific.com launches with an EpicWorship page, forum and downloads. |
| 2015-04-26 | (commits) | Java 8 fix for Mac; a new rendering style is reverted and parked "in its own branch"; "We'll never init with Swing again". |
| 2015-07-19 | 1.4.7 (1.4.7.0) | Java 8 support; Alerts window, "Alpha stage", at Live tab → Backgrounds → Alert; larger font size added; minor cosmetic changes; language and typo fixes (English strings); build changed so `maven install` packages the app. GitHub releases tab also shows a retroactive "Initial v1.4.3". |
| 2015-07-23 | 1.4.8 | "Mac Fix": the Bible dialog now works on macOS. Last release of the Java app. Launcher scripts merged into `Launch_MacLinux.sh`. |
| 2015-07-31 | (issue #5) | Portuguese-accent problem on Linux solved by a community tip (`-Dfile.encoding=ISO-8859-1` in the launch script). |
| 2015-09-08 | 1.4.7.0 (Softpedia) | Softpedia lists 1.4.7.0 on this date; its page later lists a 73.6 MB Windows zip `epicworship-1.4.8.0.zip`. |
| 2016-02-27 | `epicworship2` created | New repository "EpicWorship 2: Faster, lighter, built purely with ElectronJS. No more bulky Java. [in Development]". |
| 2016-07-13 to 07-19 | tech demo | Electron + Angular 2 (RC4) prototype: dashboard and projector windows, named projectors, serialised "actions" sent to projectors (show text, change/fade background), serial and parallel timing. Last real commit 2016-07-19; project "moved" on 2019-02-04. |
| 2019-02-04 | EpicWorshipNeo | Repository `epicworshipneo` ("The modern Epicworship V2+") created from the electron-react-boilerplate template. |
| 2019-02 to 2019-05 | 2.0.0 (unreleased) | Productions, songs, media, backgrounds, a first projector and a first Live page (see Features). Last commit 2019-05-02: "Beginning of live page with text, backgrounds and media on point. DB not storing production items though :(". |
| 2019-04-20 | (last push, Java repo) | README updated: no further active development; the app is being rewritten as a React/Electron app. |
| 2026-09-28 | `epicworship-releases` | New public repository, "Official EpicWorship installers and update metadata. Application source is private." |
| 2026-10-15 | 0.1.0 "Test 2" | Pre-release `test-v0.1.0-20261015-downloads-2`: installers for Windows 64-bit (.exe and .msi), Mac Apple Silicon and Mac Intel (.dmg). Unsigned on Windows; ad-hoc signed, not notarised on Mac. Installs as "EpicWorship Test" with a separate data profile; automatic updates are disabled. |

### Patterns

- Cadence: 2012–2013 releases were frequent and small; 2014–2015 saw only the Java 8 fix and the two July 2015 releases; there is then a gap of 11 years in public releases, ended only by the 2026 test build. Total commits in the Java repository: 22 (13 as "Iyobo", 6 "Iyobo Eki", plus one each from "Iyobo Philip Eki", "buffonomics" and Ítalo C. Zaina).
- Direction: from a "simple, convention-over-configuration" Java tool toward a lighter Electron rewrite. The rewrite was started three times (2016 Angular prototype, 2019 React/MobX app, 2026 closed-source build) and the 2016 and 2019 attempts were left unfinished.
- Recurring problems: Java version compatibility (Java 7u51 required at first, Java 8 needing a dedicated release in 2015, `javafx.autoproxy.disable` launch flag), macOS (Bible dialog crash, "weird issue with Mac where second screen", no signed app bundle), character encoding on Linux (Portuguese accents broke Bible search and songs until users added `-Dfile.encoding=ISO-8859-1` to the launch script), and video codec support (only ON2 FLV and H.264 MP4; unsupported files are silently ignored).
- Ownership: solo developer throughout; the company name changed from Quvizo/BuffLogic to eSific Interactive in April 2015. The esific.com site later became a JavaScript app (the 2022 Internet Archive snapshot shows only "Loading...") and then went offline; AlternativeTo says "official website is dead".
- Business model: free, "pizza-money pleas"/Donate links; no pricing or subscription was ever introduced. Downloads on esific.com 2015 required a free e-mail subscription; the iyobo.co page (2019) said "Login or Sign up to download Releases".
- Status disagreements: AlternativeTo calls it discontinued (last update 2015); Slidedog says the original is discontinued, "completely free but only supports Windows", and that EpicWorshipNeo "seems abandoned"; appmus.com (2026) lists it as open source on Mac, Windows and Linux and describes cloud sync, remote control and PDF export that nothing in the source supports (see "Unverified listing claims").

## Features (current version)

"Current" is read here as 1.x, the last version of the app that was usable and released (1.4.8, 2015-07-23); features were read from the source tree, the bundled resource files, the in-app About text, the Softpedia changelog and the 2015/2019 web pages. Neo and the 2026 test build are described separately at the end.

### Service planning / playlist

- A **Presentation** is the service/set: a named list ("Presentations" list, "Presentation Items" list) to which songs/text, media, scripture, HTML and web items are added. The app opens the last presentation created on launch.
- Creation & Scheduling tab has sub-tabs **Song & Text**, **Media**, **Scripture**, plus HTML and web-URL tabs (code: `CreationTabController`, `HTMLTab`). Items are added by the `>>>` button or by double-clicking; items can be removed from the presentation without deleting them from the library.
- A **Live!** tab shows the presentation as a table (Title, Type, Body). Clicking a row projects it (selection change calls `pushToProjector()`). Item types in the data model: `song`, `media`, `image`, `html`, `weburl`, plus scripture items.
- Songs are stored once and shared by every presentation; deleting a song removes it from every presentation it is in (tooltip text).
- Hover tooltips (33 strings) replace documentation; the Help menu only has Instructions and About (an HTML About page that includes a "day in the life of a Projection Director" guide).

### Songs and lyrics

- Song editor: Title, Author, Body. **An empty line splits the body into slides/pages**, so lyrics can be pasted straight in. "Save" and "Save and Add to Presentation" buttons; changes only take effect after saving, which also refreshes the live table.
- Dynamic search box over the song list ("Enter a familiar title or phrase of the song you are looking for"; it searches phrases, not just titles).
- "Live.Title.Song" setting shows the song title on screen; "Disable song name (title)" in settings turns it off.
- Bundled default songs offered on first run when the database holds only a few: `naija.epc` (345 songs, English-language Nigerian worship repertoire) and `brl.epc` (8 songs, chosen when the OS locale is pt-BR).
- Quik-Text: type text on the Live tab and project it immediately without creating a song.
- Announcements are meant to be entered as songs ("It's a good idea to make things like Announcements a song").
- Chords: not supported. CCLI: not supported. Verse/section labels: none (plain text).

### Bible/Scripture

- Bible dialog (Creation → Scripture → "Open Bible...", also on the Live tab) with Old Testament and New Testament book lists, chapter, From/To verse range; "To add an entire chapter, select only the chapter and then add." Add to presentation, **Project / Next**, **Prev**, and **Insta-Project** (project immediately without adding).
- Active version drop-down. Eight translation files are bundled in the jar: KJV, AMP, ESV, MSG (The Message), plus Portuguese ACF, NVI, RA and NTLH (the last four for the pt-BR locale; ACF is the default when the locale is pt-BR, otherwise KJV). Book-name lists exist for English, Portuguese and Czech.
- Load external Bibles in **OpenSong XML** format ("Load External..."); the About text recommends opensong.org as the source. Loaded files are remembered as translations in the database.
- Verses are shown as "n text" separated by blank lines. Keyboard Left/Right arrow handlers for next/previous verse exist but are marked INCOMPLETE in the code and only work when "Enable Hotkeys" is on.

### Slides and presentations (PowerPoint/PDF/Keynote)

- PowerPoint **.ppt** (legacy binary format only) can be imported as text: Apache POI `PowerPointExtractor` pulls all text into one song (author "PowerPoint"); no layout, images or animation survive. Issue #7 (2016) asks for .pps/.pptx; it is still open. No PDF or Keynote support.
- HTML item: paste raw HTML (for example embed codes) and present it as a web page; a help text says it is for people who "understand HTML". A web-URL item and a "web video" item also exist. They render in a JavaFX WebView; a code comment notes that Flash is unsupported.

### Media (images, video, audio, backgrounds)

- **Video**: MP4 (H.264) and FLV (ON2/VP6); the About text says WMV/WMA are not supported and unsupported codecs are silently ignored. **Audio**: MP3 (later site text also says AAC). Registered in Creation → Media; played from the Live tab with a media control bar (time and volume labels, play/pause).
- **Backgrounds**: a *motion* background (video loop) and a *picture* background, set on the Live tab "Quik-Panel → Backgrounds". Motion background can be toggled on/off ("Motion Background: On/Off"). Changing a video background cross-fades over 500 ms; foreground video fades over 1000 ms with audio fade-out. The program ships four static JPGs and ten looping motion backgrounds (FLV/MP4) in `data/backgrounds`.
- Default start-up backgrounds (video and image) are set in Settings ("Use Default Settings", "Start video background default", "Start image background default"). Issue #6 (2015, open) asks for per-song backgrounds; in 1.x the background is global or bound to a function key.
- **Fade to Black** and **Fade to Image** (logo screen) buttons; "Clear Screen" with an "and stop motion" check box.

### Live input (cameras, NDI, capture)

- None. No camera, capture-card or NDI input.

### Text styling and themes/templates

- No theme/template system. Appearance is set globally in the Live tab "Text Display & Settings": text colour, **text shadow colour**, **shadow dimness** ("0.9 = darkest"), text size (default 120 in a 1000-unit virtual canvas), with the instruction that most changes apply to the *next* projected text. A larger font size option was added in 1.4.7.
- The marketing name for the shadow is the **"ShadowBloom"/shadow underlay**: a large drop shadow (default radius 150) behind the text so it stays legible on any background; thickness and colour are configurable. A "New Stroke Style" (2015-01) added an optional text stroke, and `Font.Type`, `Font.Shadow`, `Font.Stroke` properties exist, but the code that reads them is commented out in the final source.
- Text is placed in a virtual 1000×1000 coordinate space that is scaled to the output resolution (horizontal and vertical factors separately); long text is shrunk to fit the text box.
- Fonts: a font combo box in the text settings (JavaFX `FontComboBoxCellFactory`).

### Transitions and animations

- Slide/background transitions are fixed ("Slick slide transition effects. (defaults for now)"); backgrounds cross-fade (500 ms), video fades in/out (1000 ms). No user-selectable transitions.

### Audience output and multiple screens

- At start-up a **Screen Picker** dialog asks which monitor is the projector (one button per detected screen, `Screen.getScreens()`); the operator window is sized to the primary screen's bounds. The projector window is an undecorated JavaFX stage on the chosen screen.
- Issue #6 asks for "output display" selection instead of a pop-up window; an April 2015 commit mentions a "weird issue with Mac where second screen" misbehaves.

### Stage/confidence display

- None.

### Remote control and mobile apps

- None for 1.x or Neo. (The appmus.com listing's "remote control" is not found in any source.)

### Broadcast and streaming (NDI, alpha key, OBS, SDI)

- None. No NDI, alpha output or lower-third mode; only the Alert ticker (below) is overlay-like.

### Timers and messages

- **Alert** window (alpha, added 1.4.7): enter text, choose font colour and background colour, set a number of cycles, "Start Projecting"/"Stop Projecting". It scrolls as a ticker across a bar at the top of the projector, about 10% of the screen height, with a slide-in/out animation (speed proportional to text width).
- **Video Countdown / scheduled video**: pick a weekday, hour (0–23), minute, second and a video file; if EpicWorship is running at that time every week, the video plays on the projector automatically ("perfect for video countdowns to start your services in style"; "could also be used to time-launch an MP3"). It can be cancelled by clicking any row in the live table. Implemented with a Java `Timer` repeating every 604,800,000 ms. An `Alarm` entity exists in the data model.

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)

- None. No Planning Center, CCLI SongSelect, MIDI, DMX or Stream Deck.

### Cloud, sync and collaboration

- None. All data is local. (One directory listing claims "cloud sync"; no source supports it.)

### Import/export and backup

- Import menu: **Default Song Pack**, **EpicWorship Song Pack** (`.epc`, a JSON file `{"songs":[{"name","author","content"}]}`), **PowerPoint Songs (ppt)**, and **SNG** files (SongBeamer-style XML with `<attributes>` and `<verses>`; code `importSNGFiles`). Duplicate songs (same name and content) are skipped and a result dialog lists "Finished importing N songs. Ignored M as they already exist."
- Export menu: **EpicWorship Song Pack** (`.epc`) of all songs. There is no whole-database export; the Derby `epicdb` folder in `~/BuffLogicData/EpicWorship` holds everything and can be copied.
- External Bibles: OpenSong XML.
- Instructions mention that a pre-1.0.15 `epicdb` folder can be moved to the central data folder.

### App, settings and languages

- Settings window (`configuration.properties` in the app folder): Use Default Settings; start-up video/image background; **Enable Hotkeys** (`Live.Hotkeys`, default `no`); Disable song name.
- Hotkeys when enabled (while the Live table has focus): **F1–F4** switch to four preset video backgrounds, **F5–F8** four preset image backgrounds (paths set in settings), **F9** motion background on, **F10** motion background off, **Esc** clear text, **F11** logo image screen, **F12** black screen; Left/Right for previous/next scripture verse (marked incomplete).
- Languages: UI resource bundles for English (default, en_US, en_CA), Portuguese-Brazil and Czech, ~190 keys each, selected from the system locale. A "Language" menu key exists. Translators are not credited in the repo (Ítalo C. Zaina is credited in code comments for the PowerPoint importer and the stroke style). Look and feel: Swing Nimrod look-and-feel theme colours plus JavaFX controls.
- Logs written to `epiclogs/epiclog.txt`. Bundled data fonts and logos are in the jar.

### Licensing and pricing

- Free, "pay nothing"; donation link ("take us out to lunch", "pizza-money pleas"). Source headers: "GNU General Public License ... version 3 ... or (at your option) any later version", copyright 2012 Philip Iyobose Eki; no LICENSE file, and GitHub's license field is empty. Listing sites call it "Open Source and Free".
- Neo: LICENSE file is MIT (copyright C. T. Lin, inherited from electron-react-boilerplate), while `package.json` and the README footer say "GPL" — an inconsistency in the repository.
- The 2026 test build: no pricing information published; installers are free downloads from GitHub.

### EpicWorkshipNeo (2019 prototype, unreleased)

Built from the source, which shows what was working at the last commit:

- Layout: top menu **Productions**, **Elements** (Songs, Scripture, Media, Backgrounds, Announcements, Presentations), **Live**, **Settings** (Projectors, Countdown, Bible Versions, Migrations, Language). Pages for Scripture, Announcements, Presentations, Countdown, Bible Versions and Migrations are empty stubs; Projectors only has a heading.
- Working: create/clone/delete **Productions** (like 1.x presentations) with a side panel, a star icon to make a production "live", add songs/media/backgrounds to a production, delete production items; **Songs** page (name, body, create/clone/delete, search); **Media** page (import video/audio files) and **Backgrounds** page (static or motion; picker dialogs); English strings and locale-aware i18n.
- Live page: lists the live production's scene pages; clicking one sends a payload to the projector window.
- Projector (`projector.html`): a fullscreen 1920×1080 HTML canvas using CreateJS at 60 fps; scenes replace each other with 200 ms node exit and 500 ms background fade-in; image and looping/muted video backgrounds (HTML video elements); text nodes auto-reduce font size in steps of 5 px until the text fits its box ("a looping font reduction yields a far more superior result than mere scaling", noted as learned in v1); shadow layers ("ShadowBloom" in spirit) with configurable colour and depth.
- Screens enumerated with Electron `screen.getAllDisplays()`; error reporting with Sentry; auto-update checks with `electron-updater` (against the boilerplate's GitHub publish settings, i.e. not yet pointed at an EpicWorship release feed).
- Packaging targets configured: Windows NSIS and MSI, macOS dmg, Linux deb, rpm, snap and AppImage. No releases were ever published.

### 2026 closed test build (EpicWorship 0.1.0 "Test 2")

Publicly known only from the release page and file names: Windows x64 installer (115.5 MB .exe, 142.5 MB .msi), macOS Apple Silicon (136.6 MB .dmg) and Intel (132.8 MB .dmg); Windows PE metadata reads "EpicWorship Test", "Copyright EpicWorship"; separate "Test" data profile; auto-update disabled. SHA-256 for the Windows .exe was recomputed and matched the published value (`9c18a98e…19c7`). Release download counts were 3–5 each at the time of research. No feature list, screenshots or documentation are public; the installer payload could not be unpacked during research (NSIS-compressed), so its contents are not described.

### Unverified listing claims

appmus.com (2026) says EpicWorship has cloud sync, PDF export, a music player with visualisations, remote media control from a web browser and "portable operation". These descriptions look machine-generated and match nothing in the source or the developer's own pages; they are recorded here only because they appear in search results. AlternativeTo lists "Portable" and "Selecting songs on top" as user-suggested features.

## Innovative ideas

1. **Shadow underlay ("ShadowBloom").** A very large drop shadow (default radius 150) behind the text keeps it legible over any background without a box.
2. **Resolution-independent text space.** Text is laid out in a virtual 1000×1000 space and scaled to the output, with long text shrunk to fit.
3. **Weekly scheduled video.** Pick a weekday and time plus a video file, and EpicWorship plays it at that time every week, for example a service countdown.
4. **Quik-Text.** Type text on the Live tab and project it at once, without creating a song.
5. **Screen Picker at start-up.** The app asks which monitor is the projector, with one button per detected screen.
6. **Hotkey backgrounds.** F1–F4 switch to four preset video backgrounds and F5–F8 to four image backgrounds, for quick mood changes.

## Tech stack

### Confirmed

EpicWorship 1.x (Java repository, 12,699 lines of Java in about 100 files under `com.quvizo`):

- **Language and UI**: Java with **JavaFX 2/8** (README; `FXML` layouts `DirectorTemplate.fxml`, `BibleDialog.fxml`, `SettingsView.fxml`, etc.; `javafx.application.Application` subclass `com.quvizo.EpicWorship`) with some **Swing** dialogs (NetBeans `.form` files for the Bible, Options, About and Screen Picker dialogs) and the **Nimrod Look and Feel** library 1.2 (`nimrod-laf`) for Swing.
- **Rendering of output**: JavaFX scene graph — `ProjectorView` stage, `PXtextNode` (JavaFX `Text` with `DropShadow` effect, radius 150 by default), `MediaView`/`MediaPlayer` for video backgrounds, `ImageView` for static backgrounds, `WebView` for HTML/URL pages; JavaFX `FadeTransition`/`Timeline` for animations.
- **Video/audio playback**: JavaFX Media (`javafx.scene.media`); formats stated in the About text: ON2 FLV and H.264 MP4, MP3.
- **Database**: **Apache Derby 10.10.1.1** embedded (`jdbc:derby:epicdb;create=true`, `derby.system.home` = `~/BuffLogicData/EpicWorship`) with **Hibernate** 3.x / JPA 2.0 entities `Asset`, `Presentation`, `PresentationAssets`, `Setting`, `Version`, `Alarm`, `BibleTranslation` (`persistence.xml`, `hbm2ddl.auto=update`).
- **Libraries**: Apache POI 3.9 (`poi`, `poi-scratchpad`) for .ppt, JDOM 1.0 (Bible XML and SNG parsing), json-simple 1.1.1 (`.epc` packs), slf4j/log4j.
- **Build and packaging**: Maven (`pom.xml`, groupId `com.quvizo`, artifactId `epicworship`, version 1.4.8.0, Java source/target 1.7), `javafxpackager` to create the jar, **Launch4j** to create `epicworship.exe` (JRE minimum 1.7.0_25, heap 128–1024 MB, `-Djavafx.autoproxy.disable=true`), Ant tasks to zip jar + exe + `data/` + launch scripts into `epicworship-<version>.zip`; `package.sh` calls `javapackager -deploy -native` for a Mac `.app`; NetBeans and Eclipse project files. Windows launch with `launch_windows.bat`; Mac/Linux with `Launch_MacLinux.sh` (`java -jar -Djavafx.autoproxy.disable=true`).
- **OS requirements**: Java 7u51 or later with JavaFX (AlternativeTo); Java 8 needed a dedicated release (1.4.7).
- **Networking**: none (no remote server, no cloud). **Updater**: none (manual downloads).
- **Data formats**: Bibles bundled as OpenSong-style XML `.xmm` files (`<bible><b n="Genesis"><c n="1"><v n="1">…`, ISO-8859-1), songs as DB rows and `.epc` JSON.

EpicWorkshipNeo (Electron prototype, 2019):

- `package.json`: name `epicworship`, productName `EpicWorship`, version 2.0.0, appId `co.iyobo.EpicWorship`; **Electron 4.1.0** (README says Electron), **React 16.8.6**, **MobX 5.9.4 / mobx-react 5.4.3**, React Router 4.3.1, Redux/redux-thunk and RxJS (boilerplate leftovers), Webpack 4.29, Babel 7, Flow, Jest/TestCafe, node-sass, UIkit 3.0.3, Font Awesome 5.8, SweetAlert2, iziToast, Moment, Lodash.
- **Storage**: **PouchDB 7** with `pouchdb-find` and an in-house/`filepouch` wrapper (`app/data/stores/localdb.js`) writing to a local folder; `sqlite3` 4.0.6 is also a dependency. An earlier commit mentions trying "rxdb" and reverting to raw PouchDB.
- **Output**: a second Electron `BrowserWindow` loading `app/projector/projector.html`, a CreateJS canvas; messages from the control window to the projector over Electron IPC (`toProjector`).
- **Updates/telemetry**: `electron-updater` 4.0.6, `@sentry/electron`, `electron-log`; build via electron-builder 20.39 (targets: nsis, msi, dmg, deb, rpm, snap, AppImage); CI config `appveyor.yml` (Node 10).
- Epicworship2 (2016): Electron (`electron-prebuilt` ^1.2.5), Angular 2.0.0-rc.4, Webpack 1, Bootstrap 3, command-line-args, `cerialize` for serialising actions between dashboard and projector.

2026 closed build:

- Confirmed only: Windows NSIS-style installer and MSI, macOS DMGs in Apple Silicon and Intel builds, unsigned Windows installers, ad-hoc-signed Mac apps, separate "Test" data profile, auto-update disabled.

### Inferred

- The 2026 build is very likely an Electron (or similar web-runtime) app: installer sizes of 115–142 MB, separate Apple Silicon and Intel DMGs, an NSIS `.exe` plus `.msi`, "update metadata" wording (the electron-updater convention), and the author's earlier Electron work. Not confirmed by any file in the public repository.
- Version 1.x's hybrid of Swing and JavaFX (`SwingUtilities.invokeLater` for the look and feel on non-Mac systems, a note "We'll never init with Swing again") was a result of the app having started as a Swing application; the 2015 commits show the migration to JavaFX.
- The Derby database and a Hibernate stack explain the large 73.6 MB download (jar with unpacked dependencies plus ~35 MB of bundled Bibles, video backgrounds and default songs).
- The shrinking-font loop and the shadow underlay in Neo were direct ports of the 1.x behaviour (comments in the code say so).

## Sources

- https://github.com/esific/epicworship (redirects to https://github.com/iyobo/epicworship; README, source tree, `pom.xml`, commits, issues #1–#9, releases 1.4.3/1.4.7/1.4.8, tags)
- https://github.com/iyobo/epicworship/releases
- https://github.com/iyobo/epicworshipneo (README, `package.json`, `app/` tree, `projector.html`, commits)
- https://github.com/iyobo/epicworship2 (2016 Electron/Angular tech demo)
- https://github.com/iyobo/epicworship-releases
- https://github.com/iyobo/epicworship-releases/releases/tag/test-v0.1.0-20261015-downloads-2
- https://github.com/iyobo (profile)
- http://web.archive.org/web/20190825034330/http://iyobo.co/w/epicworship (product page with features and 1.4.8 notes)
- http://web.archive.org/web/20150428205213/http://esific.com:80/ and https://web.archive.org/web/20150815122619/http://esific.com:80/epicworship1-4-7-0/ (eSific site, 1.4.7 post)
- http://web.archive.org/web/20171028052659/http://esific.com:80/tag/epicworship/ (posts incl. "Quvizo becomes eSific Interactive")
- http://web.archive.org/web/20180324234701/http://esific.com:80/category/epicworship_downloads/ (1.4.7 and 1.4.8 posts)
- http://web.archive.org/web/20160705040246/http://esific.com:80/forums/topic/welcome-to-the-epicworship-forum/
- http://web.archive.org/web/20221006223650/https://esific.com/epicworship (JavaScript shell, no content)
- https://www.softpedia.com/progChangelog/Epicworship-Changelog-227294.html (via Internet Archive; changelog 1.0.15 to 1.4.7.0)
- https://www.softpedia.com/get/Others/Miscellaneous/Epicworship.shtml (via search result; direct fetch blocked)
- https://alternativeto.net/software/epicworship/about (via Internet Archive; platforms, "discontinued", comment)
- https://appmus.com/software/epicworship (unverified feature claims)
- https://macdownload.informer.com/epicworship/ (search result only; fetch blocked)
- https://slidedog.com/blog/best-free-presentation-software-churches-easyworship-alternatives/
- http://esific.com/epicworship and http://iyobo.co/w/epicworship (offline or 404 at research time)
