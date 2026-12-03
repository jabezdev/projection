# Indie and solo-developer worship presenters

A survey of small, developer-led worship and church presentation apps that have no separate dossier in this folder. Each app has its own `##` section with an intro, a release timeline, features, tech stack (confirmed and inferred) and sources. Researched on 2026-12-03 from GitHub (repository metadata, releases, tags, READMEs and package manifests read through the GitHub API), Codeberg, SourceForge, Softpedia, AlternativeTo, Capterra/GetApp listings and the projects' own websites. Dates are the dates on GitHub releases or commits unless stated.

## Scope and method

- **Excluded:** every product that already has a file here (G-Presenter, FreeShow, Quelea, ProPresenter, EasyWorship, Proclaim, MediaShout, WorshipTools Presenter, SongShow Plus, Holyrics, VideoPsalm, SongBeamer, ZionWorx, EasiSlides, OpenLP, OpenSong, TheOpenPresenter, Open Worship (inno8), OpenWorship, Church Presenter, ProjectOn, Worship.NET, Lyricue).
- **Searched:** GitHub topics `church-presentation`, `church-software`, `worship`, `worship-software`, `worship-presentation`, `lyrics-projection` and `lyrics-presentation`; SourceForge and Softpedia directory listings; AlternativeTo, Capterra and GetApp listings; web searches in English, Spanish, Korean and Indonesian.
- **Not reachable or not found:** Reddit threads (r/churchtech, r/ChurchMedia) did not come back from the search tool, Facebook announcement pages were not searchable, and the Product Hunt page for "church presenter" returned HTTP 403. Nothing in this file comes from those three.
- **Leads from RESEARCH.md:** *WorshipHim* resolved to "Worship Him" by Freedom Software (section below). *SongPro* resolved to a Windows subscription product with only third-party listings (section below). *Lumen* matches the GitHub project "Lumen Presenter" (section below); the name match is the only link to the lead. *Visual Worship* returned no product in any search; there is no section for it.
- **Version dates:** GitHub projects created in 2026 move very fast (some ship several tagged releases a day). Timeline tables group those releases.
- **Found but not profiled** (seen in results, not researched further): FreeWorship (Windows freeware, developer not identified, Softpedia/SourceForge listings), WorshipStorm Projector and iSingWorship and VerseCAST (iOS apps in App Store results), ScreenShower and bible-projector (SourceForge/GitHub), LuxPresenter (C#/WPF, created 2026-11-06), Anthem (speech-driven verse display), RAMEDIA, Kinak (Slovak hymn projector), Piano-Louvor-JA (Portuguese, Adventist), mcymb-proyektor, Lentera Worship (Indonesian), Bible_Presenter (Tamil Nadu), acts2-phyto, worship-deck, Kerkapp (Dutch liturgy slides).

## Contents

LyricDisplay · Cantara · Praisenter · Song Database 2 (SDB2) · EpicWorship and EpicWorshipNeo · PraiseBase Presenter · Datasoul · Show Slid · SoftProjector · Worship Him · SongPro · Big Screen · Crater Bible Project · SoftPresenter · SolideoWorship · OpenPresenter (open-mission) · Slovo · Lumen Presenter · Bible Song Pro · Worship Presentation Assistant · Himnova Live · Worship Q · Scripture Pod · ClearStage · Sermon · VezyWorship · BaryMusic · Serif · God's Assembly Songbook · Worship Studio · Lyrical

---

## LyricDisplay

LyricDisplay is a free, open-source lyric control and projection app for worship and live events, built by a solo developer (GitHub user PeterAlaks; country not stated in the sources). It is an Electron control app with browser-based output pages that OBS, vMix, Wirecast, projectors, stage displays and phones read from a local server. License: GPL-3.0-or-later. Platforms: Windows (x64 installer), macOS (Apple Silicon and Intel DMG), Linux (x64 AppImage). The repository was created 2025-08-05; the earliest GitHub release is v4.8.0 (2025-10-21); the current version is 7.0.3 (2026-11-30). Site: lyricdisplay.app.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2025-10-21 | 4.8.0 | EasyWorship Song Import Wizard that converts saved EasyWorship songs to loadable `.txt` files. |
| 2025-10-22 | 4.9.0 | Fix for a white background in vMix and Wirecast and white flashes in OBS. |
| 2025-10-25 | 5.0.0 | "New integrations, interface improvements", focused on usability and performance. |
| 2025-11-02 | 5.2.0 | Advanced settings (collapsed by default); lyric parsing groups translations. |
| 2025-11-10 | 5.7.0 | Stage monitor output for stage/operator lyrics, alongside Output 1 and 2. |
| 2025-11-18 | 5.8.0 | Loading window, "Intelligent Autoplay", Output Settings templates. |
| 2025-11-24 to 12-23 | 5.8.1 to 5.10.8 | Fixes: timestamps on mobile controllers, multiple external displays, video backgrounds, ungrouping in the lyrics list, max-lines calculator. |
| 2026-01-02 | 6.0.0 | "New Year Update": custom top menu bar replacing the native one. |
| 2026-01-27 | 6.2.1 | Open Hymnal provider adds the year to song metadata. |
| 2026-03-05 | 6.2.10 | Fix for EasyWorship 2009 import (older database structures). |
| 2026-03-12 | 6.3.0 | "Q1 2026 Update": NDI output to NDI receivers. |
| 2026-04-04 to 04-19 | 6.3.10 to 6.3.12 | Custom outputs 3 to 6; Project Output modal for assigning projections. |
| 2026-05-03 | 6.3.15 | Dedicated timer module with a `/time` display route. |
| 2026-06-30 | 6.6.1 | LyricDisplay Dock (Beta): headless mode shipped alongside the app (requested in issue #13). |
| 2026-07-25 | 6.7.1 | Timer Scheduler: a schedule that drives the timer through agenda items. |
| 2026-08-06 | 6.8.0 | New in-app File Navigator. |
| 2026-08-21 | 6.8.4 | Offline MilkDrop visualizer backgrounds (Butterchurn) in Lyric Video Studio. |
| 2026-10-28 | 7.0.0 | Release note opens "One year of LyricDisplay". |
| 2026-11-07 | 7.0.1 | One-step conversion of a library's `.txt` songs to LyricDisplay Songs. |
| 2026-11-18 | 7.0.2 | Kinetic typography lyric transition with presets. |
| 2026-11-30 | 7.0.3 | Schedule links and schedule sources for Timer Control. |

Patterns:
- 52 GitHub releases in about 13 months; most are bug-fix releases, with a larger feature release roughly each quarter.
- Direction: from lyrics-only overlay to a production tool (outputs, stage, timer, NDI, MIDI/OSC, lyric video export).
- Migration help for other apps (EasyWorship import) is a recurring theme.
- Memory and timer-module crashes were fixed in 6.4.x (OOM from the open timer control module).

### Features (current version, 7.0.3)

- **Outputs:** two default lyric outputs, up to four custom outputs (Outputs 3 to 6), a stage display and a timer display. Independent typography, positioning, transitions, backgrounds, media and full-screen styling per output; Output Settings templates.
- **Songs and lyrics:** structured song editor saving `.ldsong` files (sections and slides display identically on every computer) plus the classic text canvas; reusable song parts (write a chorus once, repeat it with a marker); translation grouping; timestamps; search; autoplay; per-output song credits (title, writers, copyright, CCLI song number and the user's CCLI licence number).
- **Import:** text, LRC, Markdown, RTF and DOCX; EasyWorship import wizard; presentation import; online lyric providers (including Open Hymnal); `.ldset` setlists and `.ldsch` event schedules.
- **File handling:** keyboard-first file navigator with indexed filename/path search, TXT/LRC content search and preview, recent files, watched source folders; limits of up to 10 focused source folders and 512 MB of supported files per folder.
- **Live control:** presentation-clicker and keyboard control, Shift+letter section jumps, broadcast-style live tally, live/next status bar, MIDI and OSC control.
- **Streaming:** OBS Browser Source creator (`http://localhost:4000/output1`), compact OBS Dock mode, generic browser URLs for vMix and Wirecast, optional NDI output through a separately installed LyricDisplay NDI companion.
- **Timer:** schedule-driven timer with agenda import, manual items, transitions and ideal-end tracking; dedicated timer display.
- **Remote:** join-code-protected mobile/web controllers and remote lyric draft approval.
- **Other:** lyric video export (Lyric Video Studio, MilkDrop visualizer backgrounds), kinetic-typography transitions, production-readiness checks, diagnostics, automatic updates, NSIS installer option to allow Windows Firewall access.
- **Licensing:** free, GPL-3.0-or-later; a `TRADEMARK` file is in the repository.

### Tech stack

Confirmed:
- Electron 45 (devDependency) with `electron-builder` 26 and `electron-updater`; entry files `main.js`, `preload.js`.
- React 19, Vite 8, Tailwind CSS 4, Radix UI, Zustand, Framer Motion, `react-window`, `@dnd-kit` (package.json).
- Local backend in `server/`: Express 5 and Socket.IO 4 on port 4000 (REST and realtime APIs documented in `docs/openapi.yaml` and `docs/asyncapi.yaml`); JWT for controller auth.
- `better-sqlite3` (EasyWorship database import), `paradox-reader`, `mammoth` (DOCX), `pdfkit`, `jszip`, `fuse.js`, `@julusian/midi`, `keytar`, `electron-store`.
- `butterchurn` and `butterchurn-presets` for MilkDrop backgrounds.
- NDI lives in a separate repository, `PeterAlaks/lyricdisplay-ndi`.
- Node.js 22 for development.

Inferred:
- Output pages are plain browser pages served by the local Express server, which is why OBS/vMix browser sources work without capture.

### Sources

- https://github.com/PeterAlaks/lyric-display-app
- https://github.com/PeterAlaks/lyric-display-app/releases
- https://github.com/PeterAlaks/lyric-display-app/blob/master/README.md
- https://github.com/PeterAlaks/lyric-display-app/blob/master/package.json
- https://lyricdisplay.app
- https://obsproject.com/forum/resources/lyricdisplay-professional-lyrics-presentation-for-live-production.2239/reviews

---

## Cantara

Cantara is a free, open-source song presentation program for churches and small groups, written by Jan Martin Reckel (GitHub reckel-jm; the early release notes are in German). Version 2 is written in Free Pascal/Lazarus (GPL-3.0); a ground-up rewrite, Cantara 3, is in alpha in Rust with Dioxus (repository CantaraProject/Cantara, listed as AGPL-3.0 by GitHub). Platforms: Windows, macOS, Linux (2.x); Windows, macOS, Linux, Android and a web demo (3.x alpha). First public release v1.1 on 2020-05-28; current stable 2.7.1 (2026-02-27); current alpha 3.0.0-alpha3 (2026-10-24). Site: cantara.app.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2020-05-28 | 1.1 | First public release after years of use in youth and student groups and congregations; Windows optimisation. |
| 2021-01-01 | 1.3 | English translation; Linux install script. |
| 2021-01-02 | 2.0 beta | Two-screen presentation mode (controller on one screen, presentation on the other). |
| 2022-01-10 | 2.0.1 (RC) | Fixes; Arch Linux package. |
| 2022-07-05 | 2.2.1 | Version 2 released. |
| 2022-07-20 | 2.2.3 beta | CCLI SongSelect file format support; English becomes the main language, German a translation. |
| 2022-08-02 | 2.3 | CCLI song format and metadata displayed dynamically during the song. |
| 2022-08-12 | 2.3.1 | Background images (adjustable transparency and brightness). |
| 2022-11-10 | 2.3.2 | Traditional Chinese translation; Flatpak-ready. |
| 2023-01-06 | 2.4.0 | Song editor, automatic slide page breaks, welcome dialog. |
| 2023-01-30 | 2.4.1 | Italian and Spanish translations. |
| 2023-08-21 | 2.5.0 | Export to PPTX; large code rewrite. |
| 2024-05-31 | 2.6.0 | Move to BGRABitmap for slide drawing; redesigned multi-screen controller. |
| 2024-07-20 | 2.6.1 beta | Dark mode on Windows. |
| 2026-02-21 | 2.7.0 | Song-specific style settings (export/import as JSON), transition effects. |
| 2026-02-27 | 2.7.1 | Toggle-to-black-screen button; fixes. |
| 2026-10-24 | 3.0.0-alpha1 to alpha3 | Rust/Dioxus rewrite covering Cantara 2 functions plus scores, PDF/video/image/Markdown presentation, network streaming and remote console, export options, multiple and remote repository types; Android packages. |

Patterns:
- Slow, single-maintainer cadence for 2.x (about two releases a year), with community translations (Chinese, Italian, Spanish).
- 2.x repository states that it will be maintained "for a certain amount of time" while 3.0 is developed.
- Distribution through winget, AUR, Snap Store and Flathub in addition to GitHub releases.

### Features (2.7.1; 3.0 alpha additions noted)

- **Songs:** input from CCLI SongSelect lyrics files and Cantara's own format; song editor; automatic slide page breaks; metadata (copyright, CCLI licence tag) shown dynamically; song-specific styles.
- **Languages:** present and export two languages at the same time.
- **Display:** colours, fonts, background picture with transparency/brightness; multi-screen output with a separate controller; black-screen toggle; transitions.
- **Export:** PPTX (bundled PptxGenJS), pictures, text, HTML, a WhatsApp-style message; use with OBS for streaming.
- **Size:** the website states it is under 10 MB and runs on old PCs and Raspberry Pi.
- **UI languages:** English, German, Chinese (Traditional), Spanish, Italian.
- **3.0 alpha:** lyrics with sheet music scores, PDFs, pictures, videos and Markdown files; styling; native network streaming of the presentation and a presentation console for remote control; repositories (local and remote song collections); web demo with limited features.
- **Licensing:** free; GPL-3.0 (2.x), AGPL-3.0 per GitHub (3.x).

### Tech stack

Confirmed:
- 2.x: Free Pascal / Lazarus (`lazarus.lpi`, `src/Cantara.lpi`), BGRABitmap and metadarkstyle as submodules, `pptxgen.bundle.js` copied from PptxGenJS (MIT) for PPTX export; GTK2/Qt5/Qt6 widget sets selectable on Linux.
- 3.x: Rust 2024 edition, Dioxus `=0.8.0-alpha.3` with router, `dioxus-motion`, `dioxus-ssr` (the phone stream is rendered from the same components as the projector view), `axum` 0.8 and `tokio` (local presentation server), `reqwest`, `rust-i18n`, `cantara-songlib` 0.7, `lopdf`, `zip`, `markdown`, `fuzzy-matcher`; Playwright browser tests; packages for Windows, `.deb`, AppImage, Flatpak, macOS and Android; `dx` Dioxus CLI.

Inferred:
- 3.x desktop windows use Dioxus Desktop's system web view (the Dioxus default); not stated in the sources read.

### Sources

- https://github.com/reckel-jm/cantara
- https://github.com/reckel-jm/cantara/releases
- https://github.com/CantaraProject/Cantara
- https://github.com/CantaraProject/Cantara/releases
- https://raw.githubusercontent.com/CantaraProject/Cantara/master/Cargo.toml
- https://www.cantara.app/
- https://cantaraproject.github.io/Cantara

---

## Praisenter

Praisenter is a free, open-source presentation package for churches that shows Bible verses, song lyrics, notifications and custom slides on secondary displays. It is written in Java/JavaFX by William Bittle (GitHub praisenter/praisenter). A listing states BSD-3-Clause and "100% free, no registration, no trial". Platforms: Windows 10 x64 22H2+, Ubuntu 22.04 x64+, macOS 13 and later. The Git history starts with "Initial import." on 2012-09-15; the current release is 3.1.14 (2026-11-30). Site: praisenter.org. Available from the Microsoft Store, Snap Store, Mac App Store and GitHub releases.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2012-09-15 | (initial import) | First commit in the GitHub repository (older versions lived on earlier hosting; not documented in the sources read). |
| 2024-01-13 | 3.1.2 | Cleanup of old package files; snap generation for Linux. |
| 2024-01-20 | 3.1.3 | NDI cleanup moved to a separate thread; appx build fixes. |
| 2024-02-27 | 3.1.4 | Export/import bug fixes; commons-compress update. |
| 2024-07-07 | 3.1.5 | Fixes for startup owner error, export defaults, screen handling; dependency updates. |
| 2025-10-19 | 3.1.6 | Linking feature so one controller can control several instances. |
| 2025-11-30 | 3.1.7 | Sound playback fix in the snap. |
| 2026-01-06 | 3.1.10 | macOS Maven profile and App Store preparation; snapcraft updates. |
| 2026-01-15 | 3.1.11 | Entitlement clean-up for macOS. |
| 2026-02-07 | 3.1.12-alpha | Pipelines build a DMG. |
| 2026-07-25 | 3.1.13 | App Store links, dependency updates. |
| 2026-11-29/30 | 3.1.14 | Fixes for video media sizing with scale mode None; media components default to uniform scaling. |

Patterns:
- About 846 commits over 14 years; releases cluster around packaging (Microsoft Store, Snap, Mac App Store).
- Release notes are auto-generated commit lists.

### Features (3.1.14)

- Bible verses, song lyrics, custom slides, notifications/alerts; fully customisable templates for Bible, song and notification display.
- Two languages (or versions) side by side for Bibles and songs.
- Create and edit Bibles, songs and slides; bulk edit of verses/lyrics; Bible searching.
- Slides with backgrounds, static and dynamic text, date/time, countdowns, pictures, animations.
- Support for many picture, video and audio formats; transition animations.
- Multiple screens, each driven independently (limited by connected displays); a service queue (no auto-play yet).
- Workspaces: separate asset collections for different services.
- Export/import of content between computers.
- NDI output (video only).
- Requirements stated: at least 2 video outputs, 4 GB+ RAM, recent multicore CPU.

### Tech stack

Confirmed (pom.xml in the repository): Java 25 (`maven.compiler.source` 25), JavaFX 26.0.1 (base, controls, media, swing, web), AtlantaFX 2.1.0 theme, Apache Lucene 10.5 (search), Apache PDFBox 3.0.8, Apache Tika, Jackson, TwelveMonkeys ImageIO plugins (JPEG, TIFF, BMP, WebP), Log4j 2, Commons IO/Lang/Text; Maven build; `module-info.txt`; packaging folder for appx, snap and macOS.

Inferred: NDI sending is done through a native NDI runtime called from Java (not shown in the files read).

### Sources

- https://github.com/praisenter/praisenter
- https://github.com/praisenter/praisenter/releases
- https://raw.githubusercontent.com/praisenter/praisenter/master/pom.xml
- https://praisenter.org/
- https://apps.microsoft.com/detail/9phhwb94w800
- https://alternativeto.net/software/praisenter/about
- https://www.capterra.com/p/170171/Praisenter/

---

## Song Database 2 (SDB2)

SDB2 is a Java program for showing song lyrics on a digital projector in worship, developed since 2005 at Koinonia Calvary Chapel Hannover (Germany) by Mathis (GitHub/Codeberg user mathisdt). License: GPL-3.0. It also displays calendar events and image slide shows. The project moved from GitHub to Codeberg (the GitHub repository is now an archived notice pointing there). Releases are rolling builds named by date and commit hash; the Codeberg repository was last updated 2026-11-30.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2005 | (origin) | Program started at Koinonia Calvary Chapel Hannover. |
| 2014-01-11 | (GitHub repo created) | Public repository. |
| 2025-03-29 | (Codeberg repo created) | Migration to Codeberg; GitHub repository shut down with a note of the maintainer's reasons. |
| 2025-12-12, 2026-01-31, 2026-02-16, 2026-02-23, 2026-03-22 | `release-YYYY-MM-DD-HH-MM-<hash>` | Rolling releases "built from commit"; no per-release changelog text. |

Patterns: very long-lived single-maintainer project; rolling date-stamped builds instead of semantic versions.

### Features

- Control window separate from the presentation window(s) (needs two or three video outputs); show/hide song title for the audience.
- Guitar chords stored in the database but hidden during presentation; usable for song sheets and a separate worship-team monitor.
- Customisable fonts and colours; remarks per song; search/filter by title or text; song beginnings shown in the list.
- Image slides inside worship and image slide shows for announcements.
- Remote control through MQTT, plus an Android controller app.
- XML (text) database that can be edited by hand, synchronised through any cloud or kept in Git.
- Automatic per-day song-usage statistics, exportable to Excel (for collecting-society reporting).
- Continuous lyric display (not individual slides) with animated part transitions and a configurable fade between songs.
- English user interface.

### Tech stack

Confirmed: Java application (per README), distributed as zip bundles with a bundled JRE (and `sdb2-without-jre.zip` for macOS), start via batch file or shell script in `bin`; XML database; MQTT for remote control. Repository language reported as Java.
Inferred: no further build details (the Codeberg tree was not read).

### Sources

- https://codeberg.org/mathisdt/sdb2
- https://codeberg.org/mathisdt/sdb2/raw/branch/master/README.md
- https://codeberg.org/mathisdt/sdb2/releases
- https://github.com/mathisdt/sdb2

---

## EpicWorship and EpicWorshipNeo

EpicWorship is a free church projection application first written in Java/JavaFX by a solo developer (GitHub user iyobo; site esific.com), with a later Electron/React rewrite called EpicWorshipNeo. The Java repository was created 2014-08-20; its three GitHub releases are from July 2015 and its last push is 2019-04-20. The README says no further development will occur there. Softpedia lists version 1.4.8.0 (updated February 2025); AlternativeTo lists Windows, Mac and Linux and Snap/Flathub entries; another review site says the original was discontinued with source available.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2014-08-20 | (repo created) | Java source repository `esific/epicworship`. |
| 2015-07-19 | 1.4.3 | Initial GitHub release. |
| 2015-07-19 | 1.4.7 | Java 8 support; Alerts window (alpha); language and typo fixes. |
| 2015-07-23 | 1.4.8 | Mac fix: Bible dialog usable on Mac. |
| 2019-02-04 | EpicWorshipNeo created | Rewrite repository ("The modern Epicworship V2+"), package version 2.0.0, MIT. |
| 2019-05-02 | (last push to Neo) | Development stops; no GitHub releases. |

### Features

- Described as a "free, visually-superior church projection application" and "an audio/visual projection tool for churches and concerts".
- Bible dialog, song lyrics and alerts window (alpha); detailed feature documentation was hosted on the developer's own site, which was not reachable (HTTP 404/403) during research.

### Tech stack

Confirmed:
- EpicWorship 1.x: Java with JavaFX (README), Maven `pom.xml`, `package.sh`, NetBeans and Eclipse project files.
- EpicWorshipNeo: Electron 4-era app from `electron-react-boilerplate`, React 16.8, MobX 5, Redux/redux-thunk, React Router 4, RxJS, PouchDB with pouchdb-find, `sqlite3`, UIkit 3, electron-updater, Sentry.

### Sources

- https://github.com/esific/epicworship
- https://github.com/iyobo/epicworshipneo
- https://www.softpedia.com/get/Others/Miscellaneous/Epicworship.shtml
- https://alternativeto.net/software/epicworship/
- https://slidedog.com/blog/best-free-presentation-software-churches-easyworship-alternatives/

---

## PraiseBase Presenter

PraiseBase Presenter is an open-source worship song presentation program for Windows written in C# (GPL-3.0), with an English and German README and a site at praisebase.org. The GitHub organisation repository was created 2014-12-11 and last pushed 2021-01-06; it has about 835 commits. Aggregator listings describe a basic song editor, song search, Zefania XML Bible support and two-language lyrics on one slide; G2 shows no reviews and an inactive profile.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2012-09 | (teaser image) | The README's teaser screenshot is dated September 2012 in its path. |
| 2015-03-18 | 1.1.2, 1.2.0 | Releases. |
| 2015-09-08 | 1.2.1 to 1.2.3 | Releases. |
| 2016-02-21 | 1.2.4, 1.2.5 | Releases. |
| 2016-04-07 | 1.2.6 | Release. |
| 2016-08-12 | 1.3.0 | Release. |
| 2016-12-07 | 1.4.0 | Release. |
| (unreleased, in `Changelog.md`) | 1.5.0 | Fixes: song search with special characters, song statistics counted once per setlist, resizable metadata editor, extended slide metadata (song books, author, publisher, copyright, CCLI ID). |

### Features

- Song lyrics, Bible verses and announcements on a projector screen; setlists; song statistics; importers; song editor; metadata editor; templates; optional second language on slides.

### Tech stack

Confirmed: C# solution (`PraiseBase Presenter.sln`, `Presenter.csproj`), folders `Core`, `Presenter/Forms`, `Presenter/Editor`, `Presenter/Projection`, `Presenter/Importer`, `Presenter/Template`, `Installer`, `Test`; `packages.config` and `log.config` (NuGet and log4net-style logging).
Inferred: Windows Forms UI from the `Forms` folder; not verified in code.

### Sources

- https://github.com/PraiseBase-Presenter/PraiseBase-Presenter
- https://github.com/PraiseBase-Presenter/PraiseBase-Presenter/blob/master/Changelog.md
- https://www.g2.com/products/praisebase-presenter/reviews

---

## Datasoul

Datasoul is a Java Swing application to manage and display song lyrics in worship services, developed by SourceForge members eduschnell and svmello (the listed languages are Brazilian Portuguese and German; the developers' countries are not stated). License: GPL-2.0. SourceForge registration 2006-01-11; last SourceForge update 2013-06-04, after which the project said it was moving to Google Code. Code exports from Google Code exist on GitHub (created March 2015).

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2006-01-11 | (registered) | SourceForge project created. |
| 2013-06-04 | (last SourceForge update) | Project notes a move to code.google.com/p/datasoul. |
| 2015-03 | (GitHub exports) | `google-code-export/datasoul` and forks created from the Google Code archive. |

Version-by-version history was not found in the sources read.

### Features and tech stack

Features beyond "manage and display song lyrics in worship services" were not documented in the sources read.
Confirmed: Java, Swing UI (SourceForge "User Interface: Java Swing").

### Sources

- https://sourceforge.net/projects/datasoul/
- https://github.com/google-code-export/datasoul

---

## Show Slid

Show Slid is a Windows program for projecting song lyrics and Bible verses (Portuguese: "Programa para Projeção de Letras de músicas e Versículos Bíblicos") by SourceForge user danielqualhato, written in Lazarus with an SQLite database, licensed GPL-3.0. Latest version 3.5.0.0; the single download `ShowSlid.exe` (9.1 MB) dated 2017-09-28; last update 2017-10-04.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2017-09-28 | 3.5.0.0 | `ShowSlid.exe` uploaded. |
| 2017-10-04 | 3.5.0.0 | Last SourceForge update. |

Earlier versions were not found.

### Features

- Projects hymn lyrics; downloads lyrics from the internet; projects the Bible in three versions; includes the Harpa Cristã hymnal; selectable themes.

### Tech stack

Confirmed: Lazarus (Free Pascal), SQLite, Win32 interface (SourceForge details); Git and SVN repositories listed.

### Sources

- https://sourceforge.net/p/showslid/
- https://sourceforge.net/projects/showslid/files/

---

## SoftProjector

SoftProjector is a free song and Bible projection program, GPL-3.0, written in C++ with Qt and hosted on SourceForge. A third-party download site claims Windows, Mac and Linux builds; Windows is confirmed by downloads. Other tools read its data: SoftPresenter imports its `spData.sqlite`, `.sps` songbooks and `.spb` Bibles, and Slovo downloads its songbooks (Ukrainian, Russian, English, Czech, Slovak, German). Version history was not retrievable (the SourceForge pages did not load usable text).

Features listed on SourceForge: project Bible verses and song lyrics, playlist, history, Bible and songbook search, import and export of songbooks and Bible versions.

### Sources

- https://sourceforge.net/p/softprojector
- https://www.sourceforge.net/projects/softprojector
- https://en.freedownloadmanager.org/Windows-PC/amp/SoftProjector-FREE.html
- https://github.com/esraell/SoftPresenter (import notes)

---

## Worship Him

Worship Him is a Windows church presentation program by Freedom Software, resolved from the "WorshipHim" lead. SourceForge describes it as software for preparing and running worship presentations: Christian song lyrics, Bible verses, slideshow images, videos, PowerPoint, music chords, alerts, clock, countdown and live feed, with thousands of songs in a library; a demo is offered. Softpedia lists "Worship Him! 4.63" (May 2013, with a changelog up to 4.54) and a "Worship Him Power / Lite Edition 1.0.8.3" for Windows 10/11 (about 201 MB, February 2025). The developer behind the Softpedia entries was not verified to be the same company. No official site was reached; Softpedia returned HTTP 403 to direct fetches.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2013-05 | 4.63 (Softpedia) | Latest listed 4.x version. |
| 2025-02 | Power / Lite Edition 1.0.8.3 (Softpedia) | Latest listed edition. |

### Features (listing text)

Drag-and-drop, multi-screen support, scripture database, media library, projection tools, text overlays on live video, DVD playback, included song database and popular Bibles.

### Sources

- https://www.sourceforge.net/software/product/Worship-Him
- https://www.softpedia.com/progChangelog/Worship-Him-Power-Edition-Changelog-220240.html
- https://www.softpedia.com/get/Others/Miscellaneous/Worship-Him.shtml

---

## SongPro

SongPro is a Windows song lyric and Bible display system. Third-party sources only: the ebibleteacher review calls it a "windows based song lyric and Bible display presentation system" with single or dual screen modes, a non-linear control system, 2000+ supplied songs and easy import; AlternativeTo lists it as subscription, proprietary, Windows, with 4K video backgrounds, a remote app and YouTube integration. The developer and dates were not confirmed.

### Sources

- https://www.ebibleteacher.com/worship/reviews/songpro
- https://alternativeto.net/software/songpro/about

---

## Big Screen

Big Screen (Big Screen Church Presentation Software) is a subscription product by Launch Interactive per AlternativeTo (online platform, proprietary). GetApp shows a starting price of 15 per month (currency not stated in the snippet); Capterra lists dual monitor and multi-screen support, drag-and-drop layout and design and timer tools. No release history was found.

### Sources

- https://alternativeto.net/software/big-screen-church-presentation-software/about
- https://www.capterra.com/p/174105/Big-Screen/
- https://www.getapp.com/nonprofit-software/a/big-screen/

---

## Crater Bible Project

Crater is a free, open-source scripture and song projection app for churches by Eyetu Kingsley, a developer based in Lagos, Nigeria (GitHub organisation vygr-labs, repository CodeKing12/crater). The author says they were "tired of paid projection software" and wanted a free alternative to EasyWorship. Licence: a "very lenient" custom licence (GitHub shows "Other"). Platforms: Windows, macOS, Linux. First release 2025-11-07; latest GitHub release v0.5.10 (2026-05-01); repository last pushed 2026-10-25. Docs: crater.voyagerlabs.tech.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2025-11-07 | 0.0.1 / 0.1.0 | First working build. |
| 2025-11-10 | 0.2.0 | Performance work and fixes; "ready for user feedback". |
| 2025-11-15 | 0.2.2 | After the first test user: bootstrap, screen selection, preview/live auto-scroll fixes. |
| 2025-11-28 | 0.2.5 | Project branding. |
| 2025-11-29 | 0.3.2, 0.3.5 | Revamped UI; theme editor upgrade and default themes; Strong's tab and database. |
| 2025-12-02 | 0.4.2 | Strong's controls toggle, resizable panels, proper scripture and song search, default theme fix. |
| 2025-12-03 | 0.4.3 | Build fix for corrupted databases copied into the package. |
| 2025-12-14 to 12-31 | 0.4.6 to 0.5.2 | Unspecified. |
| 2026-01-11 / 01-30 | 0.5.4 / 0.5.9 | UX improvements. |
| 2026-05-01 | 0.5.10 | "NDI properly implemented". |

### Features

Scripture display with multiple translations and instant search; Strong's concordance tab; song library with built-in editor; images and videos; visual theme editor with live preview and default themes; service schedules; resizable panels; NDI output; "runs on any device that can run Chrome" per README.

### Tech stack

Confirmed (package.json, electron-builder.yml): Electron with `electron-updater`, Astro 5 with SolidJS (`solid-js`, `@astrojs/solid-js`, `solid-spring`, `solid-gesture`), Ark UI (`@ark-ui/solid`) and Panda CSS (`panda.config.ts`), `better-sqlite3`, `electron-redux`, `electron-store`, `fuse.js` and `fuzzysort`, `ws`, `pino`, `rtf-parse`, `@vygr-labs/ndi-node` for NDI, Yarn.

### Sources

- https://github.com/CodeKing12/crater
- https://github.com/vygr-labs/crater/releases
- https://raw.githubusercontent.com/vygr-labs/crater/main/package.json
- http://crater.voyagerlabs.tech/

---

## SoftPresenter

SoftPresenter is a free, open-source church presentation program for macOS (11+, Apple silicon and Intel), Windows and Linux, written in Rust by GitHub user esraell (site softpresenter.com). It targets churches that sing in two languages (examples given: English with Russian or Ukrainian). Licence: GPL-3.0-or-later with an additional permission. The repository was created 2026-11-19 and is explicitly an early version: releases are development builds ("not for Sunday use yet") on the way to 1.0; the newest is 0.9.0-dev.32 (tagged 2026-12-01). The release notes of its Bible packs refer to an earlier name, "PresenterCraft".

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2026-11-19 | bibles-1, bibles-2 | Bible texts (own file format) for the in-app Install button; six files name the verse numbering they follow. |
| 2026-11-20 | bibles-3 | Open New Ukrainian Translation (NT and Psalms, CC BY-SA 4.0). |
| 2026-11-25 | bibles-4, 0.9.0-dev.16 | 77 downloadable Bibles; first dev build tag. |
| 2026-11-26 | dev.18, .21, .25; FFmpeg 9.0.2 for Windows | Dev builds; the Windows FFmpeg/ffprobe pair fetched by the app. |
| 2026-11-27/28 | dev.26 to dev.30 | Dev builds. |
| 2026-11-29 | dev.31 | Pictures and videos in rows, "Report a Problem or Ask for Something", songs and media that stay listed when files cannot be reached, search following the user's alphabet, pairing a program with a code, Animation tab in two rows. |
| 2026-11-30 (tag 12-01) | dev.32 | Spanish Bible reference parsing; each screen shows only the boxes its theme has; NDI/DeckLink freeze fix; Edit Words keeps typed text; VoxLive caption behaviour. |

Patterns: about 1,250 commits in two weeks (an AGENTS.md file is in the repository); development builds roughly daily; a long user-facing CHANGELOG.md and a `docs/features.md` kept in step with the code.

### Features

- **Songs and slides:** groups (Verse, Chorus, Bridge) with colours and one-key jumps; arrangements; playlists with headers; slide editor with text, shapes, pictures and video; words styled inside one box; built-in SoftPresenter Sans font (Latin, Cyrillic, Greek).
- **Two languages:** main language plus translation on every song slide; up to four Bible translations on one slide, lined up verse by verse even when numbering differs.
- **Bible:** four Bibles bundled and 77 more in 29 languages installable; references typed in English, Russian, Ukrainian, German or Spanish; book names in those languages.
- **Presentations:** `.pptx` as editable slides or pictures; PDFs and folders of pictures as slides.
- **Media:** backgrounds, media bin with missing-file recovery, looping announcements layer, web page / NDI source / AirPlay screen as a slide box, audio playlists (walk-in music).
- **Screens:** any number of audience screens (displays, windows, NDI, Blackmagic DeckLink), each with its own theme; stage screens with designed layouts, next-slide, clock and timers; lower-third layout for streams.
- **Control:** keyboard show keys, `sp` command-line interface, a Remote Control web page mirroring the commands, notices list, one copy per library.
- **Integrations:** NDI (with sound), DeckLink, AirPlay (unofficial), Canva Sync, VoxLive captions, TimelyChurch.
- **Import/export:** SoftProjector databases and songbooks, text, ChordPro, Word, PowerPoint; song packs `.sppack` (zip).
- **UI languages:** at least English, German, Spanish (Russian/Ukrainian part names recognised).
- **Licensing:** free, no account or subscription.

### Tech stack

Confirmed (Cargo workspace, `crates/`): Rust 2024; crates `sp-app`, `sp-model`, `sp-engine`, `sp-render`, `sp-video`, `sp-bible`, `sp-ndi`, `sp-decklink`, `sp-mirror`, `sp-winapi`, `sp-wayland`; rendering with `vello` 0.12 (patched copy under `third_party/vello`) and `parley` text layout; `winit` 0.30, `egui` 0.37 with `egui-wgpu`; audio via `rodio`; `rfd` file dialogs; `quick-xml`, `roxmltree` (PPTX), `zip`, `image`, `muda` (macOS menu), `ureq`+`sha2` for Bible downloads; FFmpeg binaries shipped beside the Windows executable; CI via GitHub Actions; `rust-toolchain.toml`.

### Sources

- https://github.com/esraell/SoftPresenter
- https://github.com/esraell/SoftPresenter/releases
- https://github.com/esraell/SoftPresenter/blob/master/CHANGELOG.md
- https://github.com/esraell/SoftPresenter/blob/master/docs/features.md
- https://github.com/esraell/SoftPresenter/blob/master/Cargo.toml
- https://softpresenter.com

---

## SolideoWorship

SolideoWorship is a lightweight, open-source worship presentation app for song lyrics and Bible verses, written in Rust with the `iced` GUI toolkit by GitHub user MikeNoppo; the UI is English and Indonesian and Bible lookup examples use Indonesian book names (`Yoh 3:16-18`, `Mzm 23`). It keeps "an EasyWorship-style workflow" with low memory use as the stated priority. Licence: GPL-3.0. Created 2026-08-18; beta releases 2026-11-12 to 11-14 (Cargo version already 0.1.0-beta.4). Site: solideoworship.com/app.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2026-11-12 | 0.1.0-beta.1 | First beta: separate operator and fullscreen projector windows from one shared state. |
| 2026-11-13 | 0.1.0-beta.2 | Bottom library panel with resizable splitter; improved song and schedule workflow (single-click a library song to preview). |
| 2026-11-14 | 0.1.0-beta.3 | Automatic crash capture (`pending_crash.json`) and issue reporting. |
| (unreleased) | 0.1.0-beta.4 | Version in `Cargo.toml`. |

### Features

Dual-window output (operator and projector); song library with full-text search and section-based lyrics (`[Verse 1]`, `[Chorus]`) and custom labels/shortcuts; Zefania XML Bible import and passage search without splitting verses mid-slide; portable `.sdw` schedule files with embedded songs and verses; automatic crash recovery; fonts, colours, margins, slide limits; Show/Black/Clear modes; Cut/Fade transitions; safe-area guide preview. Packages: Windows 10+ x64 (NSIS `.exe`, `.msi`, unsigned), macOS 15+ Intel/Apple Silicon (`.dmg`, `.app.tar.gz`, ad hoc signed, not notarised).

### Tech stack

Confirmed (Cargo.toml): Rust 1.92+, edition 2024; workspace crates `core`, `library`, `media`, `app`; `iced` 0.14 (wgpu renderer; dev profile sets dependencies to opt-level 2 because iced/wgpu is slow unoptimised); `rusqlite` (bundled SQLite); `quick-xml`; a vendored `ac-ffmpeg` for media; `cargo-deny` (`deny.toml`); thin LTO release profile.

### Sources

- https://github.com/MikeNoppo/solideoworship-app
- https://github.com/MikeNoppo/solideoworship-app/releases
- https://raw.githubusercontent.com/MikeNoppo/solideoworship-app/main/Cargo.toml
- https://solideoworship.com/app

---

## OpenPresenter (open-mission)

OpenPresenter (organisation open-mission) is a Portuguese-language open-source projection program for churches and events ("100% offline e local"), GPL-3.0. A Rust Axum server with a SQLite database serves the operator panel and browser-based output pages. Repository created 2026-10-29; v0.2.0 on 2026-10-30; v0.6.4 on 2026-11-17 (277 commits by 2026-11-18). Not to be confused with TheOpenPresenter (separate dossier).

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2026-10-30 | 0.2.0, 0.3.0, 0.3.1 | Early releases (tag-only notes). |
| 2026-11-01 | 0.4.0 to 0.4.3 | Releases (tag-only notes). |
| 2026-11-05 | 0.4.4 | Context menus in catalogue and lyrics; customisation and safety for live operators. |
| 2026-11-06 | 0.5.0 | Team management (Svelte Flow) for media teams; end-to-end service management. |
| 2026-11-07 | 0.5.1 | Complete backup and installation migration system. |
| 2026-11-08 | 0.6.0 | Headless server and Docker support; file explorer; hierarchical tree. |
| 2026-11-14 | 0.6.1, 0.6.2 | Stability, accessibility, light/dark theme; modular refactor of 14 UI modules. |
| 2026-11-16 | 0.6.3 | `/remote` connectivity on church networks with a public IP; multi-network detection preferring the private LAN. |
| 2026-11-17 | 0.6.4 | Fix: "Outros" catalogue items overwritten by stale local store. |

### Features

Setlists; hymn/song catalogue with context menus; visual backgrounds; stage monitor with four presets (Split 50/50, Modern Grid, Video Focus, Horizontal Stack); wall clock and countdown timer with last-minute alert and red pulsing Overtime mode; church logo overlay in any of four corners (opacity and size); public output at `/public`, stage at `/stage`, remote at `/remote`, usable in any browser or OBS; operator keys (Enter to present, Esc to stop, R chorus, V verse, P bridge, `.` blackout, `,` clear text, `/` wallpaper); zero-copy media (maps existing folders, no duplication); teams; backup and migration; Docker.

### Tech stack

Confirmed (Cargo.toml, README badges): Rust 2024 (1.95+) workspace `op-core`, `op-db`, `op-admin`; `axum` 0.8 with WebSockets; `tokio`; `rusqlite` with `bundled-full` and `rusqlite_migration` (SQLite WAL, FTS5); `rust-embed` (embedded frontend); `tao` and `muda` (native window/menu); `reqwest` with rustls; `ring`; Svelte 5 and Tailwind 4 frontend in `frontend/`; `Dockerfile` and `docker-compose.yml`.

### Sources

- https://github.com/open-mission/openpresenter
- https://github.com/open-mission/openpresenter/releases
- https://raw.githubusercontent.com/open-mission/openpresenter/main/Cargo.toml

---

## Slovo

Slovo ("Слово") is a Ukrainian-language church presentation program for macOS with a separate Windows 10/11 version, two Android apps, a tablet operator workstation, a browser remote and "Preacher of Slovo" for Windows, written by GitHub user roman885-85. The README says its interface and workflow are inspired by VisioBible but that it contains none of VisioBible's code. The first GitHub release in the repository is v0.5 (2026-09-11); the current version is 1.4.11 for Mac and Windows (2026-11-30). The repository shows no licence. UI languages: Ukrainian, English, Russian, German.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2026-09-11 | 0.5 | First release in the repository. |
| 2026-11-25 | 1.4.3 | Mac and Windows share one version number from here. |
| 2026-11-27 | 1.4.4, 1.4.5 | "Remote 3.0" and "Tablet 2.0" adopt the Android app interface; fixes. |
| 2026-11-28 | 1.4.6 | PowerPoint shows effects, embedded sound/video, tables, charts, SmartArt. |
| 2026-11-29 | 1.4.7, 1.4.8 | PowerPoint advance rules from the file execute; smooth effects. |
| 2026-11-30 | 1.4.9 to 1.4.11 | Presentation fonts read from the file; morph transition performance; 3D models from PowerPoint drawn from their own geometry. |

### Features

- **Bible:** Bible translations from the internet: MyBible registry (~2,800), eBible.org (~1,300 free translations in over 1,000 languages), "Quote from the Bible" (GitHub); import VisioBible modules, MyBible `.SQLite3`, MySword `.bbl.mybible`.
- **Songs:** songbooks from SoftProjector; import `.vbm`, `.songbook`, `.sps`, `.txt`.
- **Presentation:** PowerPoint and PDF, images, video, announcements; templates `.sch`; backgrounds.
- **Outputs and control:** projector, NDI, web pages for OBS; Android remote, tablet operator workstation, browser remote.
- **Compatibility:** VisioBible-style hot keys and workflow, `.lng` translation files and Remote API.
- **Help:** built-in offline help in Ukrainian and English.

### Tech stack

Confirmed: Swift Package (`Package.swift`, swift-tools 5.9, macOS 11+) with targets `Slovo`, `SlovoCore`, `slovo-scan` and a C target `CLibEOT` (libeot, MPL 2.0) for embedded PowerPoint fonts; a `Windows/` folder with `Slovo.csproj` (.NET project), `Планшет`, `Пульт` and `Проповідник` folders for the tablet, remote and preacher apps; two Android apps (a separate `slovo-android` repository, Java).
Inferred: SwiftUI/AppKit for the Mac UI (not checked).

### Sources

- https://github.com/roman885-85/slovo
- https://github.com/roman885-85/slovo/releases
- https://raw.githubusercontent.com/roman885-85/slovo/main/Package.swift
- https://github.com/roman885-85/slovo-android

---

## Lumen Presenter

Lumen Presenter is free, open-source church presentation software by a developer credited as "Tom" (GitHub blue-tj01), GPL-3.0-or-later, that describes itself as inspired by tools like ProPresenter. It runs as a desktop app for Windows and Linux and in a browser. The repository was created 2026-10-18; v0.3.0 was released 2026-11-03 (132 commits by 2026-11-09). This is the GitHub project that matches the "Lumen" lead by name only.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2026-10-18 | (repo created) | Start of development. |
| 2026-11-03 | 0.3.0 | Only tagged release (no release notes text). |

### Features

Dated playlists per service with auto-advance and looping; plain-text slide editor with colour-coded groups and custom play order; scripture search by reference or words in KJV, WEB and BSB plus imported Bibles; slideshows and synchronised multi-screen video; PowerPoint, Impress and PDF decks; song search, credit lines, CCLI usage report, import from SongSelect, ProPresenter 7, EasyWorship (2009, 6, 7), OpenLP and OpenSong; saved themes on a canvas (text boxes, shapes, lines, pictures, videos, gradients, several layouts per theme, own fonts); stage display with clock and next slide; NDI including words-only on transparent background; phone remote; Bitfocus Companion (Stream Deck), OSC and MIDI control; library and live state persisted so restarts never blank the projector.

### Tech stack

Confirmed (package.json): Electron (`electron/main.js`, `electron-updater`, `electron-builder`), Node.js 24+, a `server.js` and `remote/`, `output.html` and `console/` pages, `companion-module/`, ESLint, Prettier, TypeScript type checking (`tsc -p .`), `node --test` and e2e tests.

### Sources

- https://github.com/blue-tj01/LumenPresenter
- https://github.com/blue-tj01/LumenPresenter/releases

---

## Bible Song Pro

Bible Song Pro is a free church presentation system for OBS Studio (also vMix) created by Johnson Olakotan (package.json author), published at biblesongpro.app. It shows Bible verses and song lyrics through OBS custom docks and browser sources, with an Electron desktop wrapper and a separate "AI Helper" desktop app. The GitHub project is described as free and open source; the licence field is NOASSERTION on GitHub and `UNLICENSED` in package.json. First release v1.0 on 2026-03-12; current v2.2.0 (2026-08-26).

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2026-03-12 | 1.0 | Initial public release as an OBS custom dock plugin with a unified control panel. |
| 2026-04-05 | 2.0.0 | First packaged release: desktop builds, vMix integration, song translation tools, in-app feedback reporting, pinned and recent Bible references. |
| 2026-05-10 | 2.1.0 | AI Helper desktop app, cross-platform packaging, expanded OBS/vMix workflow. |
| 2026-08-26 | 2.2.0 | Visual rebrand inspired by "Bible Song Pro Studio"; multi-tab song translation workflows. |

### Features

Real-time Bible verse display; auto-retrieve lyrics; real-time song lyrics; lower-third mode; multiple languages; broadcast-style UI; customisable display; use inside an OBS Browser Source; HTML panel pages (`dock.html`, `BSP_display.html`); in-app feedback reporting (a `feedback-worker` folder).

### Tech stack

Confirmed: HTML/JavaScript/CSS pages for OBS docks, Electron wrapper (`electron/main.js`, builds for macOS, Windows NSIS/portable and Linux with `electron-builder`), a Node feedback backend (`server/feedback-backend.js`), a `bibles/` data folder built by `scripts/build-bibles.js`, a `helper-app/` for the AI helper.

### Sources

- https://github.com/Johnbatey/bible-song-pro
- https://github.com/Johnbatey/bible-song-pro/releases
- https://biblesongpro.app

---

## Worship Presentation Assistant

Worship Presentation Assistant is free, open-source (MIT) worship presentation software for Windows and macOS (Linux is listed in the README's install section) built with Electron, React, TypeScript and Vite, by GitHub user semiromest (package author "IPCA"). A web app and a project website are on GitHub Pages. First release v1.0.0 on 2026-06-24; v1.4.39 on 2026-11-24 (29 releases, 106 commits).

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2026-06-24 | 1.0.0 | First release. |
| 2026-10-25 to 10-30 | 1.4.25, 1.4.26 | Releases (compare links only). |
| 2026-11-10 to 11-12 | 1.4.32 to 1.4.34 | Compact slide editor, full-width countdown, Canva and Google Slides import (1.4.33). |
| 2026-11-14 to 11-24 | 1.4.36 to 1.4.39 | Releases (compare links only). |

### Features (README summary)

Bible passages, song lyrics, images and videos; visual slide editor; independent multi-screen outputs; phone control; live captions with translation (speech-to-text slide matcher in the source); PowerPoint import/export; `.gpres` project files with a default project; countdown; sound effects; an in-app updater and presets.

### Tech stack

Confirmed (package.json): Electron (`dist-electron/main.js`), React, TypeScript, Vite, `electron-builder`, Playwright release tests, `tsx` unit tests, font vendoring and locale checks, a media library with an optimiser.

### Sources

- https://github.com/semiromest/Worship-Presentation-Assistant
- https://github.com/semiromest/Worship-Presentation-Assistant/releases

---

## Himnova Live

Himnova Live (formerly Lumina Live, name used up to 2.7.2) is free, open-source (GPL-3.0-or-later) church presentation software by Nicolas Amorosi for Windows, macOS and Linux, with English, Spanish, Italian and Portuguese interfaces. It follows a pick, check the preview, then send LIVE flow. The first release in the repository is 2.2.0-beta.4 (2026-10-23); the current version is 2.16.0 (2026-11-26), with 35 releases and about 927 commits. Site: himnova-live.vercel.app.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2026-10-23 | 2.2.0-beta.4 | First GitHub release. |
| (undated here) | up to 2.7.2 | Released as "Lumina Live"; renamed Himnova Live afterwards. |
| 2026-11-17 | 2.11.0 | What goes live leaves Preview; 160+ fixes from a full review. |
| 2026-11-18 | 2.12.0 | A video that fails in the media engine continues from where it was; Live mute remembered; I and R jump to intro and pre-chorus. |
| 2026-11-19 | 2.12.1 | Projector and stage keep their screens when Windows renumbers displays. |
| 2026-11-20 | 2.13.0 | Lighter control window; accessible hover hints. |
| 2026-11-24 | 2.14.0 | Preview shows what comes next; projector fit for screens that crop edges; presentation timing as in PowerPoint. |
| 2026-11-25 | 2.15.0 | Switch for transitions inside presentations; projector resolution at setup; NDI in its own tab. |
| 2026-11-26 | 2.16.0 | Musicians' stage screen reads songs and verses as text using the whole screen. |

### Features

- Presentations `.ppt`, `.pptx`, `.pps`, `.ppsx`, `.odp`, `.pdf` rendered by the app itself, including `.pps` hymnals with timing and music; configurable behaviour at the end (logo, black, restart, hold, next item).
- Any video/audio through an own media engine built on libmpv (AVI, WMV, ProRes, AC3), nothing converted.
- Bible with accent-insensitive full-text search, favourites, recents; nine bundled public-domain versions (Reina-Valera 1909, Versión Biblia Libre, KJV, ASV, WEB, Riveduta 1927, Diodati 1885, Almeida 1911, Bíblia Livre); two versions side by side; import JSON, Zefania, USFX, OSIS, MyBible/MySword.
- Songs: pasted lyrics with `[Verse 1]`-style headers become slides; order chips (`V1 C V2 C B C`); same-size slides; search by title, number, author or lyric word; section jump keys (1–9, C, P, F; T hides lyrics); themes; translation under lyrics; imports from EasyWorship 6, OpenLP `songs.sqlite`, OpenLyrics, SongSelect `.txt`, ChordPro; CCLI usage report as CSV.
- Stage screen for musicians with chords; NDI output with the app's sound (needs NDI runtime); timers (countdown, clock, stopwatch) and overlays (lower third, logo); BLACK and LOGO; reconnect recovery; daily verified backups; first-run welcome and checklist; online guide.

### Tech stack

Confirmed (package.json): Electron with `electron-vite`, TypeScript, Drizzle ORM (`drizzle/`, `drizzle.config.ts`), Vitest and Playwright; prebuilt media-engine binaries (a pinned `engine-N` release downloaded by `scripts/fetch-binaries.ts`, built on libmpv) and a `native/` folder; NDI runtime installed separately.

### Sources

- https://github.com/NicolasAmorosi/himnova-live
- https://github.com/NicolasAmorosi/himnova-live/releases
- https://himnova-live.vercel.app/

---

## Worship Q

Worship Q ("Every screen. In harmony.") is open-source (MIT) church lyrics and presentation software by GitHub user iphren, for macOS and Windows with iPhone, iPad and Android apps from the same Tauri project. The desktop app works alone; an optional "church server" lets several computers, phones and browsers share one presentation, and a public Worship Q server relays phones, Bible passages, decks and live audio without keeping data. The first release is 0.2.0 (2026-10-26); the current version is 2.17.2 (2026-12-02), with 35 releases and 674 commits.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2026-10-26 | 0.2.0 | First release. |
| 2026-11-21 | 2.12.0, 2.13.0 | Link to privacy notice from public server notes; add a background image or video from a song or the Bible. |
| 2026-11-22 | 2.14.0 | Control a presented YouTube video from desktop and phones. |
| 2026-11-23 | 2.15.0 | Confirm before removing a background. |
| 2026-11-28 | 2.16.0 | Church servers trust only named proxy hops (`WORSHIP_Q_PROXY_HOPS`, upgrade note). |
| 2026-11-30 | 2.17.0, 2.17.1 | Change audio devices from the Present page; Mac slideshow key handling. |
| 2026-12-02 | 2.17.2 | Windows keyboard pass-through fix. |

### Features

Lyrics, Bible passages, slide decks and videos on projector and live stream; phones and tablets as remotes; church server for shared content (deployment guide); sign-in via OIDC (spike documented); OBS control; multi-language translation plan; AI-assistant (MCP) plans; media uploads plan; documentation set (volunteer guide, deployment, phase plans and acceptance records).

### Tech stack

Confirmed: pnpm monorepo (`apps/admin`, `desktop`, `output`, `remote`, `router`, `screenshots`, `server`, `website`); desktop is Tauri 2 (Rust) with `rusqlite`, `axum` with WebSockets, `tokio-tungstenite`, `rustls` and `rcgen` (self-signed certificates), `mdns-sd` and `if-addrs` (LAN discovery), `keyring`, `fontdb`/`ttf-parser`, `tauri-plugin-window-state`; TypeScript/Vite front ends; `release-please` for versions; Vitest.

### Sources

- https://github.com/iphren/worship-q
- https://github.com/iphren/worship-q/releases
- https://worship-q.com/

---

## Scripture Pod

Scripture Pod is a Bible and lyrics projection tool by Joshua Pavan: a control panel sends verses, lyrics and lower thirds to an output window or OBS. Desktop app for macOS, Windows and Linux built with Tauri; remote control options on the same network; no phone app. The repository was created 2026-04-28; the first release in the list is SP_2.0.0 (2026-10-13); the latest is 3.1.0-build.70 (2026-11-23). MIT on GitHub but `UNLICENSED` in package.json. Site: scripture-pod.vercel.app.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2026-10-13 | SP_2.0.0 | First release in the list. |
| 2026-11-09 to 11-23 | 3.1.0-build.65 to .70 | Automated per-commit builds. |

### Features and tech stack

README features: find a passage, cue it, go live in three languages, lyrics and setlist, lower thirds, OBS output. Confirmed stack: Tauri (Rust plus system web view), a `sp-core` Rust crate with `cargo test`, JavaScript front end, `firestore.rules` (Firebase) in the repository, Node tests.

### Sources

- https://github.com/Joshuapavan/Scripture-Pod
- https://github.com/Joshuapavan/Scripture-Pod/releases

---

## ClearStage

ClearStage is free (GPL-3.0-only) presentation software for Windows for schools, churches and events by Jeremy Russell. It puts PowerPoint, PDF, Word, photos, videos, music and SongSelect lyric files on a second screen with an operator screen for the person running it. Repository created 2026-11-30; v0.19.0 released 2026-11-30 and v0.31.0 on 2026-12-01 (22 releases in two days).

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2026-11-30 | 0.19.0 | First release in the list. |
| 2026-12-01 | 0.27.2 to 0.31.0 | Shared workspaces: never delete a shared workspace when its folder is missing; download progress for shared media and ownership transfer (0.28); team folders (0.29); move location for a workspace (0.30); quicker sync with a syncing bar (0.31). |

### Features

Drag-and-drop playlists with sections; a Library kept as real folders; clear layers (slides, media, audio, logo, fade to black); Bible readings in KJV, BSB, WEB and other free translations without a key, and ESV/NIV with the user's own API key; phone remote over Wi-Fi; workspaces per room or campus; shared workspaces across PCs via OneDrive or a network drive; built-in backgrounds and themes; classroom games (spinning wheel); automatic updates from GitHub.

### Tech stack

Confirmed (`app/package.json`): Electron 33.2.1, `electron-builder` 25.1.8 (NSIS Windows installer), `pdfjs-dist` 3.11.174; folders `main`, `ui`, `remote`, `shared`; installed with `Install ClearStage.bat`; updates read from the GitHub repository (`updateRepo`).

### Sources

- https://github.com/JemIsaac/ClearStage
- https://github.com/JemIsaac/ClearStage/releases

---

## Sermon

Sermon is a free church presentation app for Windows and macOS shown only through a releases repository (no source) by GitHub user AndreyYushchenko. The README is in Russian with Ukrainian, Russian, English and seven more interface languages; it shows song lyrics, Bible verses, announcements, photos, videos and timers on a projector and in OBS. Beta releases from v0.1.0-beta (2026-09-26) to v0.7.0-beta (2026-11-28), 11 releases.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2026-09-26 | 0.1.0-beta | First beta. |
| 2026-10-15 | 0.4.0-beta | Beta. |
| 2026-11-14 to 11-28 | 0.5.0 to 0.7.0-beta | Betas (release notes are generic text). |

No feature changelog, tech stack or licence terms were published in the repository read.

### Sources

- https://github.com/AndreyYushchenko/Sermon-Releases
- https://github.com/AndreyYushchenko/Sermon-Releases/releases

---

## VezyWorship

VezyWorship is a Dutch-language presentation app for beamer and livestream published under the GitHub organisation VEZwolle (Zwolle is a Dutch city; authors Jan-Paul Kleemans and Jeroen Faber). Web app with an Electron build; first release 1.0.0 on 2022-06-18; latest 2.2.9 (2026-04-27); 49 releases and about 1,217 commits. Licence file present (GitHub NOASSERTION). Web app: vezy-worship.web.app.

### Release timeline

| When | Version | What landed |
|---|---|---|
| 2022-06-18 | 1.0.0 | First release. |
| 2025-12-20 | 2.2.4 | Fix: empty caption/scripture text to OSC. |
| 2026-01-31 | 2.2.5 | DeepL authorisation fix. |
| 2026-03 to 2026-04 | 2.2.6 to 2.2.9 | Updated standard sheets for beamer, livestream collection sheet, prayer and conversation sheets. |

### Features

Presentation types: songs, Bible texts, images and videos, captions (name bar, notices); separate beamer and livestream rendering (for example songs as 2 lines on stream and 4 lines on the beamer); stage and Planning Center live view; prepare services at home in the web app; automatic song translation through DeepL; automatic setlist import from Planning Center; song search in local or online databases (Algolia); Bible texts from several translations; announcements; countdown; light and dark modes; OSC output.

### Tech stack

Confirmed: Quasar/Vue (`quasar dev`, `quasar build`), Quasar Electron mode (`electron:build`, `electron-store`), Firebase (`firebase.json`, `.firebaserc`, emulators, Firestore export), `api/` folder, ESLint. Inferred: the `web.app` address means the web app is hosted on Firebase Hosting.

### Sources

- https://github.com/VEZwolle/vezy-worship
- https://github.com/VEZwolle/vezy-worship/releases
- https://vezy-worship.web.app

---

## BaryMusic

BaryMusic is a web app for managing songs, organising setlists and showing live lyrics on external screens through a channel system, by GitHub user barypia (README in English and Polish; GPL-3.0). Windows portable build and Docker image. v1.0 on 2026-09-07; v1.1 on 2026-09-25 added pinch-to-zoom for sheet music in the viewer and lyrics editor on mobile and a performance notice in Appearance settings.

### Tech stack

Confirmed: JavaScript front end (`frontend/`) and Node server (`server/`), Dockerfile, packaging scripts for a Windows portable build.

### Sources

- https://github.com/barypia/barymusic
- https://github.com/barypia/barymusic/releases

---

## Serif

Serif is an archived web-based lyrics display app by Hizkia Felix and Jonathan Filbert for their local church, designed to show lyrics on a black browser page layered over a Resolume visual layer. Repository created 2019-06-08, last push 2022-02-26, archived in April 2022, no releases.

### Features and tech stack

Pages: `/` home, `/controller` (choose songs and lyrics, add songs) and `/display` (put on the projector window). Confirmed stack: React, Redux, Styled Components, cross-tab sync through Local Storage, run with `npm start`.

### Sources

- https://github.com/lytebox/serif

---

## God's Assembly Songbook

God's Assembly Songbook is a free, open-source (AGPL-3.0) song leader's tool by GitHub user adonai-reigns: the song leader holds an iPad with the playlist, picks any slide from any song, and whatever is live shows on the audience screen; it also works with presentation clickers. It runs as a local website started from the `gas-linux` or `gas-win` executable on ports 80 and 3000. Repository created 2023-11-26; last push 2024-03-01; no releases found.

### Tech stack

Confirmed: TypeScript, `client/` and `api/` packages, Yarn, Docker development servers, `ROADMAP.md`.

### Sources

- https://github.com/adonai-reigns/Gods-Assembly-Songbook

---

## Worship Studio

Worship Studio (GitHub user hwalangx) is an offline, single-file HTML5 console for managing songs and sending lyrics to a separate output window, with English and Korean interfaces, no bundled songs, lyric slides, service running order, dual-screen output and 31 motion backgrounds. A noncommercial licence applies (English and Korean licence files). Repository created 2026-11-28; no GitHub releases; opened in Chrome or Edge with no installer.

### Sources

- https://github.com/hwalangx/worship-studio

---

## Lyrical

Lyrical is a small Python application for projecting lyrics in church by GitHub user jamesgecko (ISC licence). First commit 2012-07-14, last commit in 2015, repository pushed once more in 2022-12-26; about 67 commits, a Makefile, `build.bat`, `requirements.txt` and tests. No releases.

### Sources

- https://github.com/jamesgecko/Lyrical
