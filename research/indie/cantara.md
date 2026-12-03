# Cantara

Cantara is a free, open-source song presentation program for churches, small groups and other gatherings that sing together. It is made by one person, Jan Martin Reckel (GitHub `reckel-jm`, organisation `CantaraProject`), who works on it as a volunteer next to a full-time job; the website's imprint names him as the private operator and the project pages are in English, German, Chinese and Spanish. The author's country is not stated explicitly; the release notes up to 2022 are in German, and the site says that in Germany religious gatherings with free admission have more copyright freedom. It exists in two generations. **Cantara 2.x** is written in Free Pascal/Lazarus (GPL-3.0) and runs on Windows, Linux and macOS; its current stable release is 2.7.1 (2026-02-27). **Cantara 3.x** is a ground-up rewrite in Rust with Dioxus (AGPL-3.0), published as alpha for Windows, macOS, Linux, Android and a browser demo; the current release is 3.0.0-alpha3 (2026-10-24). The first public release was 1.1 on 2020-05-28, after "years" of use in youth and student groups and congregations (the author says the project began about 2017). There is no payment, subscription or paid tier; the author asks for no donations. Site: https://www.cantara.app.

Researched on 2026-12-03 from the official website, both GitHub organisations' repositories (releases, commit history, source files, specification documents), the Flathub and crates.io APIs, and web search. Third-party reviews are essentially absent (see Sources).

## Development history

Cantara 2.x lives in `reckel-jm/cantara` (created 2019-11-01, 601 commits, 16 stars, 9 open issues; last push 2026-07-17). Cantara 3 lives in `CantaraProject/Cantara` (created 2025-04-26 as `cantara-dioxus`, 849 commits, 4 stars, 1 open issue; last push 2026-10-26).

| When | Version | What landed |
|---|---|---|
| ~2017 | (unnumbered) | The author starts the program as a personal tool for a Christian youth group; GitHub repository only created in 2019-11 (roadmap post of 2023-02-01: "six years ago ... three years before I created this Github repository"). |
| 2020-05-28 | 1.1 | First public release, `cantara-1-1.exe` for Windows: bug fixes and Windows optimisation. |
| 2021-01-01 | 1.3 | English translation, small fixes; Linux tar.gz with `install.sh`. |
| 2021-01-02 | 2.0 beta | Multi-screen mode (presentation on one screen, controller on the other), search, English localisation. Planned for 2.0 final: more design settings incl. background image, copyright/CCLI metadata, bigger presentation console. |
| 2022-01-10 | 2.0.1 (release candidate) | Fixes; Arch Linux package and AUR; the author notes he has no macOS machine and no Microsoft code-signing certificate. |
| 2022-07-05 | 2.2.1 | "Version 2 released": lyrics copied to the clipboard by default (for small groups without a projector), jump to a song from the right-hand list, crash fixes. Windows installer. |
| 2022-07-20 | 2.2.3 beta | CCLI SongSelect file format; English becomes the main language, German a translation; project web page with documentation; macOS app zip. |
| 2022-08-02 | 2.3 | CCLI format, metadata displayed dynamically during a song; `.deb`. |
| 2022-08-12 | 2.3.1 | Background images with adjustable transparency/brightness; `ccli-licensenumber` tag spelling fixed; German translation completed. |
| 2022-11-10 | 2.3.2 | Traditional Chinese translation; ready for Flatpak (contributed by freundTech). |
| 2023-01-01 / 01-06 | 2.4.0 beta / 2.4.0 | Built-in song editor (create, edit, archive, clone, convert CCLI to song format), welcome assistant, automatic page break of long slides, SongTeX file format for exporting a selection with lyrics. |
| 2023-01-30 | 2.4.1 | Italian and Spanish translations. |
| 2023-02-01 | (blog) | Roadmap post: more than 120 individuals in 39 countries per Snap Store statistics; ideas for PPTX/reveal.js/LaTeX Beamer export, sheet-music PDFs via LilyPond, a possible Flutter migration; development paused until after April 2023 because of the author's master thesis. |
| 2023-08-21 | 2.5.0 | Large rewrite of slide generation and painting; settings preview; export to PPTX (PptxGenJS), pictures and markup text; full-text search; two-language presentation; more keys/remote controls; open a `.songtex` directly. |
| 2024-04-01 / 2024-05-31 | 2.6.0 RC / 2.6.0 | Move to BGRABitmap for slide drawing (groundwork for text effects); redesigned multi-screen controller listing every slide; context menu in the presentation window; "Select all songs"; PPTX escaping fix. |
| 2024-06-26 | (songlib) | Repository `cantara-songlib` created: the Rust song library for the rewrite. |
| 2024-07-20 | 2.6.1 beta | Dark mode on Windows; one bug fix (issue #27). |
| 2025-04-26 | (3.x) | First commit of the Rust/Dioxus rewrite (Tauri + Leptos was tried first in a separate repository, `cantara-tauri`, last pushed 2025-04-17). |
| 2025-05 to 2025-07 | 0.1 to 0.3 (crates.io) | Folder repositories, search, selection, settings, presentation windows, presentation designs with fonts, colours, background image and transparency, padding and alignment, F11 fullscreen. Licence changed to AGPL-3 on 2025-06-21. A crate `cantara` was published to crates.io (0.1.0 and 0.1.1 on 2025-05-11, 0.3.0 on 2025-07-17). |
| 2025-09 / 2025-11 | — | Line-height setting, drag and drop, move to Dioxus 0.7. |
| 2026-02-21 | 2.7.0 | Per-song style overrides (background, colours, font, transparency, alignment), per-song PPTX masters, cross-fade transition (default 150 ms), black screen on empty slide, JSON selection export/import, Windows dark mode, Inno Setup installer, third-party libraries dialog, XDG-portal file access for Flatpak, custom word-wrap, many crash fixes (SIGSEGV when starting after "Select all"/drag-drop/search). |
| 2026-02-27 | 2.7.1 | Toggle-to-black button and `B` key; right-to-left detection; fade transitions on by default; memory-leak fixes (fonts, canvas, image thread); crash on closing during a presentation. Last 2.x release. |
| 2026-03 | (3.x, 216 commits) | Many commits by the GitHub Copilot agent via pull requests: PDF display with PDF.js, web (WASM) build with bundled repositories, Android/mobile target (TLS fix with bundled Mozilla roots), Markdown and PDF-text indexing in search, presenter-console fixes, live update of running presentations, test suite. |
| 2026-05 to 2026-07 | — | Few commits (12 in three months). |
| 2026-08 | (3.x, 156 commits) | PDF export, PDF page selection, preview view, network streaming (feature branch `server-streaming`), new logo (2026-08-11), editor, `scale()` instead of zoom, multi-line slide settings field, Android CI via Gradle. `cantara-songlib` 0.2.1 to 0.3.0 on crates.io. |
| 2026-09 | (3.x, 62 commits) | Rendering the network stream with `dioxus-ssr`, scaling, video fixes, Playwright browser tests, specification documents 0001 to 0007 (duplicated code, remote control, monitor view, Playwright testing, info page, reordering, screen map); songlib 0.5.0. |
| 2026-10-20 | (3.x) | Move to Dioxus 0.8.0-alpha.3. |
| 2026-10-23/24 | 3.0.0-alpha1, alpha2, alpha3 (pre-releases) | Alpha 1: "covers all functions of version 2", plus lyrics with scores, PDFs/videos/images/Markdown, network streaming and presentation control over the local network, several export options, multiple and remote repository types. Alpha 2: Android permissions. Alpha 3: fixes undetected dark mode and non-working file export on Android. `cantara-songlib` 0.7.0 (chord display) released 2026-10-23. Release workflow and Android work in the last days are committed by a GitHub account named `claude`. |

Patterns:
- **Cadence.** 2.x: about two releases a year (2022 had six), with long gaps (2023-08 to 2024-04, 2024-07 to 2026-02). 3.x: bursts of activity (2025-05/06, 2026-03, 2026-08/09) separated by months of silence, then three alphas inside two days.
- **Channels.** Betas and release candidates are published as GitHub pre-releases (2.0 beta, 2.2.3 beta, 2.4.0 beta, 2.6.0 RC, 2.6.1 beta, 3.0 alphas). Snap has a `--beta` channel; the README says an "edge" version tracks the master branch.
- **Direction.** From a minimal lyrics-only slideshow (2020) towards styling, exports and multi-screen use (2.x), and then, in 3.x, towards a general service tool: songs with notation, PDFs, pictures, videos, Markdown, a phone/browser stream, a remote presenter console, monitor views for the stage, a screen map and a web build.
- **Recurring fix themes in 2.x.** Crashes and memory leaks on teardown (FreeAndNil, SIGSEGV), font/canvas leaks, text sizing and word wrap, Flatpak sandbox file access. In 3.x: Android TLS/permissions/dark mode, Windows drag-and-drop crash, timer/slide-advance bugs, macOS CI toolchain.
- **Ownership.** Single maintainer throughout; GitHub contributor counts: `reckel-jm` 381 commits on 2.x and 715 on 3.x; Copilot 4 on 2.x and 126 on 3.x; `claude` 7 on 3.x. Translations contributed by volunteers (Italian: albanobattistella; Spanish: haggen88; Traditional Chinese: primores-resugendi; Flatpak: freundTech).
- **Language shift.** Early notes in German, English main language since 2.2.3; the 3.x specification documents contain German UI labels (e.g. "Darstellungsart", "Jetzt übernehmen").
- **Transition plan.** The 2.x README says the repository "will still be maintained for a certain amount of time" while version 3 is written. The 3.x README says "Work is currently in progress"; the website still advertises 2.7.1 as the current version.
- **No controversies.** No pricing changes, subscriptions or company ownership; the author states no donations are needed and points to two charities instead.

## Features (current version)

Cantara 2.7.1 is described first; Cantara 3.0.0-alpha3 is described in a separate subsection because it is a different code base. Everything is free; there are no paid tiers.

### Cantara 2.7.1 (Lazarus)

#### Service planning
- Windows: song selection window, presentation window, presentation controller (multi-screen mode only), settings, and song editor.
- A **song repository** is one folder of files; the song list shows its contents, with search (and, since 2.5.0, full-text search of lyrics). Double-click or Enter moves a song to the right-hand list, where it is ordered or removed; drag and drop and "Select all songs" (File menu) work. `Ctrl+P` starts the presentation.
- A running order ("song selection") can be saved and loaded as `.songtex` (carries song names, file contents and order, so the receiver needn't have the songs) or, since 2.7.0, as `.json` (adds per-song styles and background images). A legacy export carries titles only. Cantara can be started by opening a `.songtex` file.
- The website suggests sharing the repository folder via Nextcloud or Git; a separate repository `cantara_songrepo` with public-domain lyrics was "under construction".

#### Songs and lyrics
- Two input formats: the plain **`.song`** format (lyrics in the order sung, repeats written out, slides separated by an empty line, optional `#tag: value` header lines such as `#author:` and `#title:`) and **CCLI SongSelect lyrics files** (`.txt` or `.ccli`). The song title is taken from the file name.
- CCLI parsing: Cantara guesses the order of Vers/Strophe, Chorus (repeated after every stanza and bridge until replaced), Bridge, PreChorus and Schluss; direct editing of CCLI files is not recommended, the editor offers a conversion to `.song`.
- Built-in editor (since 2.4.0): create, edit, archive, clone and convert songs. Songs remain plain text files and can be edited elsewhere.
- Two-language presentation and export (since 2.5.0). Per-song style overrides (2.7.0).
- Command line: `--convert <songfile>` converts a song file to the song format; a separate CLI project (`cantaracli.lpi`) exists in the source tree.

#### Metadata
- Metadata variables: CCLI files supply `author` (several authors separated by `|`), `ccli-licensenumber` and `ccli-songnumber`; `.song` files supply whatever `#tag:` lines contain.
- A template syntax controls the display: `{property}` prints a value; `{%property%}text{%end%}` prints text only if the property exists. Placement: a separate title slide, the first slide, the last slide.

#### Slides, text and backgrounds
- Settings: song repository path, empty slide between songs, "spoil next slides" (next part in smaller type below the current one when there is room), horizontal and vertical alignment with border/padding, automatic word wrap at a maximum number of lines per stanza, automatic page break of long slides, font dialog, text colour, background colour, background image with transparency or brightness (towards the background colour), settings preview (click advances).
- Black screen on empty slide (2.7.0); black-screen toggle (button and `B` key, 2.7.1).
- Cross-fade transition between slides, configurable duration, default 150 ms (2.7.0).
- Right-to-left text detection (2.7.1).

#### Presenting and output
- Single-screen mode and **multi-screen mode**: Cantara detects a second monitor at start and selects two-window mode automatically. The controller (usually on the first screen) lists songs and, since 2.6.0, every slide with content, and allows jumping to any slide or song or quitting.
- Keys: arrow keys, Enter/Space and mouse click move forward, `F5`/`F11` toggles fullscreen, `Esc` ends, `B` blanks. More keys and remote controls (for example presenter clickers) are supported since 2.5.0.
- The website suggests using Alt+Tab to switch between Cantara and a LibreOffice Impress or PowerPoint presentation running on the same screens.

#### Export
- **PPTX** (rendered with PptxGenJS inside the local browser; per-song PPTX masters since 2.7.0), **pictures** (one JPEG per slide into a folder), **markup text** with a LaTeX-style template language (`\header`, `\footer`, `\songloop`, `\betweensongs`, `\lineending`, `\newline`, `\lyrics`, `\title`, `\author`), used for WhatsApp/Telegram messages, HTML pages, or lists of song titles for CCLI reporting.
- Use with OBS for streaming is mentioned by the website (via exported slides); there is no NDI, alpha key or built-in streaming in 2.x.
- Lyrics copied to the clipboard on presentation start (configurable), for groups without a projector.

#### App, settings and languages
- Welcome assistant on first start (choose a repository, optionally add "Amazing Grace").
- UI languages: English, German, Traditional Chinese, Spanish, Italian per the website. The repository holds 18 `.po` files (ar, de, es, fa, fr, he, id, it, ja, kr, nl, pl, pt, ru, tr, uk, vi, zh), each with about 230 of 238 strings filled in a quick count (whether they are machine-filled or shipped in the UI language list was not verified).
- Windows dark mode; Linux can be built with GTK2, Qt5 or Qt6 widget sets (precompiled packages use Qt6 or Qt5).
- No telemetry: the imprint states Cantara does not collect or submit data and does not connect to the internet (this describes 2.x).

#### Licensing and pricing
- Free, GPL-3.0; no donations accepted; `pptxgen.bundle.js` is MIT-licensed (PptxGenJS by Brent Ely). The website says the app is "less than 10 MB" and runs on old PCs and Raspberry Pi; the Snap is 4.5 MB and the Flatpak "less than 4 MB" plus the KDE runtime.

### Cantara 3.0.0-alpha3 (Rust/Dioxus)

The 3.x README lists as implemented: song lyrics presentation, presentation styling, chord presentation, image presentation, PDF presentation, search, import and export of SongText files, export of pptx files. Items below are taken from the README, the packaging notes, the `docs/` specifications and the source tree; the specifications describe behaviour that was built, with a few items marked "not done".

#### Library, repositories and file types
- A library is made of **repositories**: local folders, a **remote ZIP** URL (downloaded and extracted temporarily, read-only) or a **GitHub repository** (zipball of the default branch via the API; optional personal access token for private repositories; read-only). Bundled repositories exist for the web build. Android needs "access to all files" permission for shared storage.
- File types recognised by suffix: `.song`, `.song.yml`/`.song.yaml`, `.ccli` (songs); `.png`, `.jpg`, `.jpeg` (pictures); `.pdf`; `.md` (Markdown); `.mp4`, `.m4v`, `.webm`, `.ogv`, `.mov` (videos). `.mkv`, `.avi`, `.wmv` and `.flv` are deliberately not offered because the web view cannot play them. Classic Cantara 2 songs, SongBeamer `.sng` and `.cssf` can be read through the song library.
- Selection sidebar filters for Songs, Pictures, Videos, PDFs and Markdown (the order can be changed); type icons in the list; search over names, lyrics, Markdown text and PDF text with fuzzy matching; file counts per repository; thumbnails for pictures.
- Elements can be added by drag and drop; running-order rows reorder by pointer drag (touch-capable, with a grip), and presentation designs and slide settings are reorderable by drag as well.

#### Songs, notation and chords
- Songs in the `.song.yml` format of `cantara-songlib` have structure (stanza, refrain, chorus, bridge, parts stored once, custom part orders), several languages, key/time signature, free-form tags, and per-part content blocks of type `lyrics`, `voice` (LilyPond notation) and `chords` (LilyPond `\chordmode`).
- Slides can stack **sheet-music notation** (rendered in the viewer with abcjs from ABC notation) with several lyric languages ("complex slides"); chord symbols are displayed (songlib 0.7.0); songs can be transposed (songlib command line `--transpose` with `up`/`down`/`nearest`).
- Slide division per song ("slide settings"): title slide, spoiler (next part preview), meta line on the title/first/last slide (Handlebars template, e.g. `{{title}} ({{author}})`), empty last slide, maximum lines, single or multi-language (`MultiLanguage(["de","en"])`). Named, reorderable divisions can be exported as `.cantara-slides.json`.
- **Tag mapping** (settings): rules such as `author → composer` that make a meta line fill from files that use other tag names, without changing any file; first-fill-wins, one step only.
- Import of Cantara 2 `.songtex` and Cantara 2 selection JSON (songs and order only; Cantara 3 ignores the Cantara 2 style object).

#### Other content types
- **PDF**: page display via PDF.js (`pdfjs-dist` 5.5.207), page selection ("specify PDF pages"), PDF text indexed for search and shown in the presenter console; damaged PDFs are tested via fixtures. `lopdf` reads PDFs natively. PDF **export** of a selection was added 2026-08-01.
- **Pictures**: PNG/JPEG, with thumbnails; used as slides and as backgrounds.
- **Markdown** files rendered as slides (with the design's colours); Markdown typed into the program ("inline markdown") is also stored in selections.
- **Video**: played in the web view `<video>` element, served with HTTP range requests so seeking works (an asset handler on Windows/macOS; a loopback HTTP server on WebKitGTK); remote transport (play/pause, mute, volume, seek) from the console; the phone stream mirrors the video position; audio is owned by one window at a time.

#### Designs, transitions and timers
- **Presentation designs** (named, many per installation): list of fonts (family, size in CSS units, line height, colour with alpha, weight/bold, italic, outline, shadow, horizontal alignment, language), headline/spoiler/meta font roles, background colour and image with transparency, padding, vertical alignment (and horizontal, including justify and justify with hyphenation), spoiler size factor and spacing, notation width/alignment/staff-line height/font size, bold titles. A colour picker, system font enumeration (`fontdb`) and bundled fonts exist. A live preview docks beside the editor. A "Custom" HTML/CSS design variant exists in code, marked not implemented.
- A design can be exported and imported as `.cantara-design.zip` (with its background picture and fonts).
- **Transitions** per element: None, Fade (default), SlideFromRight, SlideFromLeft, ZoomIn, Morph (text appearing on both slides travels to its new place).
- **Timer** per element: automatic slide advance after 1 to 3600 seconds (default 5), and after the last slide either go to the next chapter or restart the chapter.
- Black-screen toggle and fullscreen (`F11`); keyboard handling in the console (arrows, Page Up/Down, Enter, Escape, `F`).

#### Views, screens and stage monitors
- The old "projection" and "stream" outputs became **views**: any number of named views, each with a design, a slide division, an enabled flag, a focus (follow the presentation, pin a chapter, pin a slide) and an output that is either a **screen** (by monitor name) or a **network path**. One view is the reference whose slide sequence counts.
- **Monitor views** for the people on stage: a design of kind "Monitor" with layout *Slide list* (with context slides around the current one) or *Speaker* (next slide below or beside, taking 10 to 50 percent), plus widgets: **Clock** (optionally with date, locale-formatted) and **Chapter timer** (optional warning after N seconds), each in one of four corners. Monitor views cannot control the presentation.
- **Screen map**: the monitors are drawn at real proportions and windows (views, presenter console, presentation window) are placed by dragging onto the map; "Jetzt übernehmen" moves the windows of a running service to the screens shown. Marked "built" in spec 0007.
- Live windows can be moved while running; window state is remembered.

#### Presenter console and remote control
- **Presenter console**: text view or grid view (thumbnail column width, default 250 px), jump sidebar, live preview with the full renderer, video controls, size slider, black-screen toggle; can be a separate window or inside the main window; live update when the running order changes.
- **Remote presenter console in a browser** at `/console` on the same address and port as the stream: the actual console component runs on the presenting machine via `dioxus-liveview` in a helper process and the browser receives DOM patches over a WebSocket. A separate remote password protects control (empty = open; the UI says so); login cookie and rate-limiting are described in the spec. Desktop only; the Android APK offers streaming but not the remote console.

#### Streaming to phones and browsers
- A built-in HTTP server (default port **8420**, `axum`) offers a running presentation to browsers on the local network: address shown for an interface another device can reach (`local-ip-address`), optional viewer password (plain HTTP, "keeps the curious out"), a viewer page (`stream_viewer.html`), server-sent events for updates, and a state that carries the whole running order, design, position, black-out flag and video position. The page renders slides from the same components as the projector (`dioxus-ssr`). The stream may use its own design and slide division. The switch is deliberately not remembered between runs.
- Design intent: the stream is for audience phones; it is not NDI or a video signal. No NDI, SDI or alpha-key output was found in the sources.

#### Export
- Selection export: `.cantara.zip` (manifest `selection.json` plus `assets/`, documented format version 1; items carry file, md5, design, slide-settings, stream design, inline Markdown, timer and transition), Cantara 2 `.songtex` and JSON.
- Document exports: plain text, Telegram markup, Markdown, user-supplied Handlebars template, **LilyPond** (one `.ly` per song), **ABC** (one `.abc` per song), **PPTX** (generated in the web view with PptxGenJS), and PDF export of a selection.

#### App, platforms and languages
- UI languages: English and German (files in `locales/`, with tests that every key exists in both). Language follows the system locale.
- Dark mode follows the system (also on Android).
- About page generated from build data; "legacy import notice" for Cantara 2 settings; settings versioned with migrations (fixtures for 0.2, 0.3, 3.0 files).
- Packages attached to GitHub releases (per `packaging/README.md`): Windows 10/11 NSIS installers (one downloads the WebView2 runtime, one includes it), `.deb` (Debian 12+, Ubuntu 22.04+), AppImage (glibc 2.35+), Flatpak, macOS `.dmg` for Apple silicon and Intel (macOS 11+, signed ad hoc unless certificates are provided), Android APK (Android 7+; arm64 and x86_64). The alpha3 release actually carries the APK, two DMGs, two Windows installers and the Flatpak, with `SHA256SUMS.txt`; `.deb` and AppImage were not among its assets.
- Browser demo (limited features): https://cantaraproject.github.io/Cantara.
- iOS: "going to be implemented soon" per the README (no build exists yet).

#### Licensing and pricing
- Free. AGPL-3.0 (README, `COPYING`, GitHub, the about page). The `Dioxus.toml` bundle copyright string says "Licensed under the GPL-3.0" and the Flathub entry for 2.x lists GPL-3.0-only, so the two generations carry different licences and one string in the 3.x tree is inconsistent. `cantara-songlib` is AGPL-3.0.

## Innovative ideas

1. **Songs as plain files in a folder, Git or a ZIP URL.** A library is made of repositories: local folders, a remote ZIP (read-only), or a GitHub repository. Songs stay readable text (`.song`, `.song.yml`, CCLI files) that can be edited and shared outside the app.
2. **Self-contained running orders.** A `.songtex` running order carries song names, file contents and order, so the receiving computer doesn't need the songs installed.
3. **Template meta lines and tag mapping.** A Handlebars-style template controls credit lines (`{{title}} ({{author}})`), and tag-mapping rules such as `author → composer` fill those lines from files that use other tag names, without changing the files.
4. **Notation and lyrics on one slide.** Cantara 3 stacks sheet-music notation (ABC rendered with abcjs) with several lyric languages on "complex slides".
5. **Outputs as named views, and Morph.** Projection and stream outputs became any number of named views, each with its own design, slide division and focus. A Morph transition moves text that appears on both slides to its new place.
6. **"Spoil next slides".** When there is room, the next part is shown smaller under the current one, as a cue for the congregation.

## Tech stack

### Confirmed

**Cantara 2.x**
- Language and IDE: Free Pascal (`{$mode ObjFPC}`), Lazarus project files `lazarus.lpi`, `src/Cantara.lpi`, `src/Cantara.lpr`. Built with `lazbuild`; a `Makefile` calls `make.sh`.
- UI: Lazarus LCL forms (`src/forms/*.lfm`: present, settings, songselection, songeditor, welcome, imageexport, formmarkupexport, formsongstyle, formfulltextsearch, thirdpartylibraries). Widget sets: GTK2, Qt5, Qt6 on Linux (`--ws=` option); Windows and macOS native. The editor uses SynEdit; `TurboPowerIPro` and `LazControls` are in the project's package list.
- Slide drawing: BGRABitmap (`src/bgrabitmap` submodule, `BGRABitmapPack`, since 2.6.0). Dark mode: MetaDarkStyle (`src/metadarkstyle` submodule).
- Export: `src/exporters/pptx.pas` with `pptxgen.bundle.js` copied from PptxGenJS, run inside the system browser; also `markup.pas`, `songtex.pas`, `selectionjson.pas`. Images exported as JPEG.
- Storage: plain song files in a folder; settings stored locally. Translations as gettext `.po` files in `src/locals`.
- Packaging: Inno Setup (`cantara.iss`, installer `cantara-<version>_setup_win64.exe`), `.deb`, `.rpm`, Arch `.pkg.tar.zst`, tarball with `install.sh`, `snap/snapcraft.yaml` (core24, `kde-neon-6` extension, strict confinement, amd64 and arm64), Flatpak `app.cantara.Cantara` on Flathub (6,943 installs per the Flathub stats API at research time), AUR packages `cantara` and `cantara-bin`, winget package `cantara`, macOS zip (unsigned; the website describes making the binary executable by hand).
- No network access at runtime according to the imprint.

**Cantara 3.x** (from `Cargo.toml`, `Dioxus.toml`, source tree)
- Rust edition 2024; package `cantara` (version stamped from the release tag; `Cargo.toml` says 0.3.0 while releases are tagged 3.0.0-alpha). Release profile `opt-level = "z"`, LTO, `panic = "abort"`. The crate root denies `unwrap`/`expect` outside tests with the stated reason that a panic means "a black screen in front of a congregation".
- UI: **Dioxus** pinned to `=0.8.0-alpha.3` (`dioxus` with `router`, `dioxus-liveview` with `axum`, `dioxus-ssr`), `dioxus-motion` (animated route transitions) and `dioxus-free-icons` (Font Awesome regular/solid) vendored under `vendor/` and patched to the same Dioxus version. Desktop builds use the Dioxus desktop renderer, i.e. a **system web view** (WebView2 on Windows, WebKitGTK on Linux, WKWebView on macOS, Android WebView); the Windows installer bundles or downloads the WebView2 runtime and the `.deb` recommends GStreamer plugins because WebKitGTK plays video through GStreamer. Styling by hand-written CSS in `assets/` (`main.css` ~73 KB, `presentation.css`, `presenter_console.css`, `monitor_view.css`, `screen_map.css`).
- Rendering of slides: HTML/CSS in the web view; notation by abcjs (`assets/abc_render_inline.js`); PDF by PDF.js (`assets/pdf_renderer.js`, `pdf_viewer.js`); PPTX by PptxGenJS (`assets/pptx_export_inline.js`); morph transitions by `assets/morph_transition.js`; slide scaling by `monitor_slide_scale.js`.
- Video: HTML `<video>` in the web view; files served with range requests (`src/logic/video.rs`, `video_server.rs`, custom asset handler `cantara-video`).
- Song model, parsing, slide generation, LilyPond/ABC/text/SongBeamer export, chords and transposition: the separate crate `cantara-songlib` 0.7 (AGPL-3.0; dependencies `regex`, `serde`, `serde_yaml`, `handlebars`, `clap`; crate types staticlib, cdylib and rlib, with `cbindgen` for a C FFI). Also `cantara-slides` (slide content crate, last pushed 2025-12-25) and `CantaraSongScoreFileLib` (Pascal, the earlier `cssf` format, last pushed 2024-03-29).
- Other crates: `markdown`, `lopdf` (PDF), `zip`, `image` (PNG/JPEG, thumbnails), `fontdb`, `reqwest` 0.13, `regex`, `md5`, `fuzzy-matcher`, `uuid`, `serde`/`serde_json`, `rust-i18n` 4 (locale YAML files), `sys-locale`, `dirs`, `rfd` (file dialogs, with XDG portal on Linux), `dark-light`, `chrono`, `local-ip-address`, `tempfile`, `jni`/`ndk-context` (Android), `web-sys`/`gloo-timers` (web).
- Networking: `axum` 0.8 with `tokio`; the network side runs as a helper process (the same binary started with `--remote-console`) on desktop, because the LiveView and desktop renderers cannot share one process (a global event converter); on Android the same helper runs as a thread. Parent and helper talk over a loopback socket with a token; a password is checked in the helper. Server-sent events carry updates to the viewer page.
- Storage: JSON settings files with migrations (`settings.rs`, `settings_io.rs`, `settings_migration.rs`); no database; libraries are files. The web build uses `localStorage` and a build-time bundled virtual file system, and synchronises two browser tabs through `localStorage` (`sync.rs`).
- Cloud: none besides GitHub or HTTP downloads for remote repositories. No accounts, sync service or analytics were found.
- Build and CI: GitHub Actions (`dioxus.yml` for tests/clippy/build on several systems; `release.yml` builds all packages on a release and smoke-tests that each starts), Dioxus CLI `dx` at the same pinned version, `dx bundle` for NSIS/deb/macOS, Gradle after `dx build` for the APK, Flatpak with offline-prepared sources, AppImage via script. Tests: `cargo test`, `clippy -D warnings`, Playwright browser tests (`tests/browser/*.spec.js`) and a window geometry test, plus a `test-harness` feature that is deliberately not in the default build.
- OS requirements (from `packaging/README.md`): Windows 10/11 x64, Debian 12+/Ubuntu 22.04+, glibc 2.35+ for the AppImage, macOS 11+, Android 7+. Cantara 2.x: Windows 64-bit installer; Linux with qt5pas for the generic binary; macOS binary "not officially certified".

### Inferred
- The Lazarus-to-Rust change is a full rewrite rather than a port: the roadmap post of 2023 raised "migrating to Flutter?", and the 3.x repository first tried Tauri + Leptos before settling on Dioxus. A multi-platform goal (Android, web, desktop from one code base) is the stated reason in the README; no document gives the author's own reasoning for choosing Dioxus.
- Because Dioxus desktop renders in a web view, slide fidelity, fonts and video support depend on the operating system's web engine (Linux through WebKitGTK/GStreamer is the case the source comments work around). Output to a second screen is a second web-view window, not a dedicated GPU surface.
- There is no evidence of a bundled video decoder, NDI SDK, DeckLink/SDI library, MIDI or DMX code; the Cargo manifest has none, so live camera input, NDI, alpha keys and external control protocols are not present in the alpha.
- Usage numbers: the Snap Store figure (more than 120 individuals in 39 countries, early 2023) and Flathub's 6,943 total installs suggest a small user base; GitHub stars (16 and 4) point the same way. Windows and winget download counts were not available.
- Part of the 3.x code and CI was written with AI coding agents (GitHub shows Copilot with 126 and an account named `claude` with 7 commits, and the repository contains "copilot hints" and `.claude` in `.gitignore`). The share is inferred from commit authorship, not stated by the author.

## Sources
- https://www.cantara.app/ (home page; also /tutorial, /quick-start, /get-help, /contribute, /blog, /imprint, /releasenotes)
- https://www.cantara.app/tutorial/install-cantara/index.html
- https://www.cantara.app/tutorial/where-to-get-the-songs/index.html
- https://www.cantara.app/tutorial/how-cantara-works/index.html
- https://www.cantara.app/tutorial/how-to-use-it/index.html
- https://www.cantara.app/tutorial/meta-data/index.html
- https://www.cantara.app/releasenotes/index.html
- https://www.cantara.app/blog/2023-02-01-the-general-roadmap-of-the-project/index.html
- https://www.cantara.app/imprint/index.html
- https://github.com/reckel-jm/cantara (README, releases API, contributors, tree, `CHANGELOG.md`, `third-party-libraries.md`, `snap/snapcraft.yaml`, `cantara.iss`, `Makefile`, `.gitmodules`, `src/commandlineoptions.pas`, `src/locals/*.po`)
- https://github.com/CantaraProject/Cantara (README, `Cargo.toml`, `Dioxus.toml`, `packaging/README.md`, `docs/formats/*.md`, `docs/tag-mapping.md`, `docs/about/cantara-info-en.md`, `docs/specs/0002` to `0007`, `src/` files, `.github/workflows/release.yml`, releases, commits)
- https://github.com/CantaraProject/cantara-songlib (README, `Cargo.toml`, `docs/*.md`, releases)
- https://github.com/CantaraProject/cantara-slides
- https://github.com/CantaraProject/cantara-tauri
- https://github.com/CantaraProject/CantaraSongScoreFileLib
- https://github.com/reckel-jm/cantara-webpage
- https://cantaraproject.github.io/Cantara/ (browser demo, reachable)
- https://flathub.org/apps/app.cantara.Cantara (appstream and install stats API: https://flathub.org/api/v2/appstream/app.cantara.Cantara and https://flathub.org/api/v2/stats/app.cantara.Cantara)
- https://crates.io/crates/cantara and https://crates.io/crates/cantara-songlib (via crates.io API)
- https://lib.rs/crates/cantara
- https://alternativeto.net/software/cantara/ (listing only, the page blocked automated access)
- https://community.linuxmint.com/software/view/app.cantara.Cantara (listing, no reviews)
- https://sourceforge.net/projects/cantara.mirror/ (mirror, no reviews)
- https://aur.archlinux.org/packages/cantara/ and https://snapcraft.io/cantara (referred to by the README and website; not fetched)
- Web searches for reviews and forum discussion found no independent reviews, Reddit threads or press coverage.
