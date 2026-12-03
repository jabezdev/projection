# Praisenter

Praisenter is a free, open-source church presentation program that shows Bible verses, song lyrics, custom slides and notifications on one or more secondary displays (projector, TV, monitor) or as an NDI video source. It is written by William Bittle, who is the publisher on the Snap Store and the seller on the Mac App Store; his country is not stated in any source read. The manual describes Praisenter as created by "a small team of contributors", but the GitHub contributors list shows a single login (`wnbittle`, 638 commits) and the commit log shows only his name under a few git identities, so it is effectively a solo project. It is licensed BSD-3-Clause (LICENSE.md: "Copyright (c) 2011-2026, William Bittle"); between March 2013 and 2021 the distributed binaries were GPL v3 because of a video library. It costs nothing: no registration, no trial, no ads, no paid tier. Platforms: Windows 10 22H2 x64 or later, Ubuntu 22.04 x64 or later, macOS 13 or later (Intel and Apple Silicon). The first public release (1.0.0) was announced on 2012-10-24; the first commit in the Git history is dated 2012-09-15. The current version is 3.1.14, released 2026-11-30. Product site: https://praisenter.org. Researched on 2026-12-03 from the project site, the Wayback Machine copy of the old WordPress site, the GitHub repository (source tree, pom.xml, commit history, releases, issues, discussions), the in-repo user manual, and the Microsoft Store, Snap Store and Mac App Store listings.

## Development history

Praisenter has three generations: 1.x/2.x (2012-2014, Java Swing, Java Web Start download, Xuggler for video), an unreleased-looking rewrite started in January 2016 on a `version3` branch (JavaFX), and the 3.x line that appears in the app stores from late 2023. Only 3.1.2 and later have GitHub releases; the older releases are documented by the old website's news posts and the `ReleaseNotes.txt` file in the 2014 source tree.

| When | Version | What landed |
|---|---|---|
| 2012-09-15 | (first commit) | "Initial import." in what became the GitHub repository (earlier hosting was Google Code; issues were later migrated to GitHub on 2015-03-14). |
| 2012-10-24 | 1.0.0 | "Praisenter is Available!": first public release. Bible verses (Unbound Bible import), songs with a song editor, notifications, transitions, default templates, error-reporting panel. The 2014 release notes list it as "initial release" with no detail. |
| 2013-03-16 | 2.0.0 | Video and audio support (experimental, via Xuggler/FFmpeg), media library, custom standalone slides, slide templates for Bible/song/notification, slide/template editor and library, resolution targeting, import/export of slides and templates, borders, gradients, text outline, preferences manager, render-quality settings, new "Back" easing, application folder moved to the user home directory. Licence changed: binaries GPL v3 (because Xuggler is GPL), core source stays New BSD. Ubuntu was unusable because of a Java per-pixel translucency bug (Java 1.7). |
| 2013-05-30 | 2.0.1 | Song library UI, OpenLyrics song importer, video preview when adding media, sortable tables, search highlighting, multi-select bulk actions, copy verse text, multi-add from search results, blank-slide button for songs, Windows XP SP3 tested, many Mac OS X and Linux fixes, Launcher.jar fixes and log file, webstart JNLP changes. |
| 2013-08-05 | 2.0.2 | Text shadow, snap to grid in the slide editor, supported-media-formats dialog; fix for a rendering artifact when clearing a slide too fast. |
| 2013-08-31 | 2.0.3 | Eight new transitions: horizontal blinds, vertical blinds, swipe counter-clockwise, swipe clockwise, swipe wedge down/up, zoom in/out. |
| 2014-01-27 | 2.0.4 | Import of several OpenLyrics songs at once; an alert post explains that Java 7u51 (2014-01-14) blocked the self-signed Web Start app unless the user lowered Java security or added praisenter.org to the exception site list. Last release of the 2.x line (Softpedia mirror dates it 2015-02-17). |
| 2014-06 to 2015-03 | (no release) | Last 2.x commits (release notes updated 2014-06-26); README created 2015-03-14, the same day 24 roadmap items were filed as GitHub issues (undo/redo, countdown component, service schedule, song queue, multi-stop gradients, spell checking etc.). |
| 2016-01-10 | (version3 branch) | "Initial checkin of new version. No where close to complete." Rewrite to JavaFX, Maven, JAXB/XML then JSON, Lucene search. 188 commits in 2016. |
| 2016-10 | (branch) | Bible storage moved to XML plus Lucene for searching; Bible editor. |
| 2017-08-13 | (branch) | Storage moved from XML to JSON; Humble Video dropped "due to size". |
| 2018-07 to 2019-11 | (branch) | "Major refactor", UI rebuild, slide editor and bulk edit work (few commits per year). |
| 2021-06 to 2021-10 | 3.0 (branch work) | Bug-fix burst; jpackage installers for Windows (2021-06-05); workspaces and a partially complete service queue (2021-09-02); Windows and Linux build pipelines (2021-10-19); `version3` merged to master via PR #31 (2021-10-20); update to Java 17/JavaFX 17 and dark mode (2021-10-28); light theme and new icons (2021-11-06). No GitHub release object exists for 3.0.x; the source has an `Upgrade300OrEarlier` handler. |
| 2021-12 to 2022-10 | (maintenance) | Dependency updates only: log4j fixes (2021-12, 2022-02, 2022-04), Jackson and Commons Text CVE bumps. |
| 2023-10 | (3.1.x, untagged) | AtlantaFX themes and accent colors (2023-10-09/13), grid snapping in the slide editor, Java 21 (2023-10-26), GitHub Discussions opened (2023-10-04). Issue #34 (2023-09-27) reported all download links on the old site returning 404. |
| 2023-11 to 2023-12 | (pre-3.1.2) | New import mechanism, Raw/Praisenter export formats, Duplicate/Create-from actions, tiled images (2023-11-19), Microsoft Store/MSIX packaging started; "limited NDI support" added 2023-12-09 for video only (requested in discussion #37 on 2023-11-11 and built within a month). |
| 2024-01-13 | 3.1.2 | First GitHub release. Snap for Linux (core22), cleanup of old package files, build pipeline overhaul (many commits titled "Another attempt to fix the build"). |
| 2024-01-20 | 3.1.3 | NDI cleanup moved to a separate thread (fix for NDI hang on Ubuntu); appx build fixes. |
| 2024-02-27 | 3.1.4 | commons-compress update; export and import bug fixes. |
| 2024-07-07 | 3.1.5 | Fix for issue #40 (HDMI hot-plug error), owner error on startup, export defaults; screen add/remove detection and scale fixes; workspace list sorting; dependency updates. |
| 2025-10-19 | 3.1.6 | "Linking" displays so one controller drives several (asked in discussion #42 on 2025-10-12, shipped a week later); Java 25, JavaFX 25, Lucene 10 upgrade; upgrade handling for old indexes. |
| 2025-10 to 2025-11 | (commits) | ffmpeg moved to Git LFS and back; SongSelect and ChordPro song import (2025-10-31); Save As; song search matching specific sections; countdown "stop at zero"; embedded manual page; manual.praisenter.org site. |
| 2025-11-30 | 3.1.7 | Sound playback fix in the snap; ChordPro and SongSelect import and OpenLyrics/ChordPro export documented "as of 3.1.7"; audio volume setting; many snapcraft packaging commits. |
| 2025-12-22 | 3.1.8 | Version bumped in the source; not tagged separately (changes appear in the 3.1.10 release). Adds duration-based countdown mode, arrow-key component moving, progress bars on tasks, "create slide from queued slide", revamped workspace selection with last-open tracking and removal. |
| 2026-01-06 | 3.1.10 | macOS Maven profile and App Store preparation, pkg build scripts, NDI sending fix for macOS, deadlock fix for macOS, entitlements work. |
| 2026-01-15 | 3.1.11 | Fix for NDI on Windows/Ubuntu not sending content (native library loading order), entitlement clean-up; Mac App Store review follow-ups on 2026-01-16. A "latest" release object was also published that day. |
| 2026-01-27 / 2026-02-07 | 3.1.12 / 3.1.12-alpha | Mac App Store listing shows 3.1.12 on Jan 27; the GitHub alpha (Feb 7) builds a DMG, adds architecture to the MSI file name, and generates the change log from commits. |
| 2026-07-25 | 3.1.13 | Dependency updates, better support for output-device scaling, README links to all three stores. |
| 2026-11-07 to 2026-11-30 | 3.1.14-alpha, 3.1.14 | Native tools (NDI, FFmpeg, macOS security-bookmark bridge) moved to Maven artifacts; universal macOS (Intel + ARM64) build; roughly 60 stability fixes (stream closures, deadlocks on close, ImageCache invalidation, Lucene index upgrade for very old workspaces, atomic file writes, temp-folder staging, bookmark release on workspace switch); media default scale mode changed to "keep aspect ratio" (uniform); video sizing fix for scale mode None; fix for wrong thumbnails after slide import. Released 2026-11-29 (alpha) and 2026-11-30. |

Patterns:
- Cadence is uneven. 2012-2013 had five releases in a year; 2014-2020 had one release and then long gaps (one commit in 2020); the 2016-2019 branch work was mostly small "meh"/"lazy" commits. Activity picked up again in 2021 and 2023, and 2026 has 163 commits (the most since 2016).
- Releases cluster around packaging and distribution channels: Snap (Jan 2024), Microsoft Store/MSIX (Jan 2024), Mac App Store (Jan-Feb 2026), universal macOS build (Nov 2026). Many commit messages in release notes are about CI scripts.
- Release notes since 3.1.2 are auto-generated lists of commit hashes and messages; there is no hand-written changelog. Version 3.1.9 and 3.1.8 were never published as separate GitHub releases. A rolling "latest" release object exists.
- There is a pre-release ("-alpha") channel on GitHub (3.1.12-alpha, 3.1.13-alpha, 3.1.14-alpha); the in-app update check reads `release-version.txt` from the master branch, which at research time contained 3.1.13 while 3.1.14 was already released.
- Direction: from a Swing/Web Start tool for Bible and songs (2012) to a JavaFX slide-and-template engine with workspaces; then outputs and distribution (NDI, display linking, app stores) in 2023-2026. The 2015 roadmap issues (fade-out audio on transition, component rotation, multi-stop gradients, video start/end times, spell checking, web-video link, additional text formatting, "honorizing" songs) are still open; undo/redo, countdown, drop shadow, rename media, service schedule (as a queue) and OpenLyrics export were later done.
- Recurring fix themes: video and audio (Xuggler sync and looping bugs in 2013; transcoding and volume in 3.x), Linux/Ubuntu quirks (translucent windows, snap confinement, audio), macOS (Gatekeeper in 2013, App Store entitlements in 2026), multi-screen detection and scaling, dependency CVE bumps.
- Ownership: solo project. The repository moved from the `wnbittle` user account to a `praisenter` GitHub organization (account created 2023); the update URL in code still points to `wnbittle/praisenter`. The Unbound Bible site (unbound.biola.edu) was discontinued; the developer archived the Bibles he used for testing in the `praisenter/unbound-bible-archive` repository.
- Controversies: none found. The only licence event is the 2013 GPL v3 requirement for the video library; the 3.x line is BSD-3-Clause again. The 2014 Java Web Start signing issue (self-signed app blocked by Java 7u51) was acknowledged on the site as a cost question.
- Community size is small: 46 GitHub stars, 10 forks, 8 open issues (all from the 2015 roadmap), three discussion threads with outside users. GitHub download counters on 3.1.13 assets were 13 (MSIX) and 17 (DEB). Capterra shows one 5.0 review; G2 and AlternativeTo show none.

## Features (current version)

All items below come from the 3.1.14 source tree, README, the in-repo user manual (`manual.html`, Nov 2025 onward) and the store listings. Everything is free; there are no paid tiers.

### Workspaces and library
- A workspace is a folder the user picks at every launch (drop-down of previous ones, folder browser, remove-from-list trash icon). It holds Bibles, songs, slides, media, search index, logs and settings. Several workspaces can exist on one computer (e.g. main services, youth, Bible study) and can be switched via File > Switch Workspace. The folder must be empty when created; an existing workspace from an older version is upgraded automatically.
- Library page shows all assets (Bibles, song lyrics, slides/templates, images, audio, video) with name/tag search, filter by type, sort by name/type/etc. and ascending/descending toggle; preview pane with name, created/modified date and tags (add/remove tags).
- Select one, several (Shift, Ctrl/Command, Shift+arrow keys or rubber-band drag) assets; Duplicate ("Copy of..." prefix; not available for media), Copy/Paste (pasting into File Explorer or a text document works), Rename (references in slides and display controllers stay valid), Delete (permanent, with a warning if another asset uses it).
- "Create Slide" from an image or video: makes a black slide sized for the primary screen with a media component that covers the slide and keeps aspect ratio.
- Sample content on new workspaces: a few templates, one sample Bible, one sample song (`new-workspace-samples.zip`). Praisenter ships no Bibles, songbooks, videos or backgrounds, on purpose, citing copyright and download size.
- Lucene index of everything in the library; File > Reindex rebuilds it.
- Drag and drop files anywhere on the window to import; zip files with any mix of supported files import too. The originals are copied and left untouched. A Tasks page and status bar show progress, with a task log (name, operation, type, status, duration, description, error message and a copy-error button; cleared at exit).

### Songs and lyrics
- Song model: a song holds one or more "lyrics" (each its own language/translation), each lyric has authors, songbook references and ordered sections (verse 1, chorus, bridge and so on). Two lyrics of the same song can be shown side by side. Song comments (for section order, cues) show on the controller.
- Editing: tree editor (drag, copy, cut, paste nodes within and between songs) and a plain-text bulk editor (title line, blank line, then section name line followed by lines, sections separated by blank lines). "Import from PDF" in the bulk editor extracts text from a PDF with PDFBox (text only, not formatted; encrypted PDFs fail with an error).
- Import formats: Praisenter, OpenLyrics, ChordPro (3.1.7+), CCLI SongSelect files (3.1.7+), ChurchView, and songs from earlier Praisenter versions (1.x and 2.x providers exist in source). Export: Praisenter, OpenLyrics, ChordPro (3.1.7+).
- No chords, music notation, text styling or markup inside lyrics ("Praisenter does not support styling, chords, music notation"); a request for notation support (discussion #38, 2024-03) was discussed by the developer, with open questions about a rendering library, and not implemented.
- Search covers lyrics, song names, titles and keywords; results show a Section column ("Metadata" when the match was not in a section); fuzzy and exact matching; double-click picks the song and sets the preview to the matching section.
- The controller lists a song's sections as buttons; clicking one previews that section.

### Bible / scripture
- Bible structure: Bible > books > chapters > verses; a verse is one plain paragraph (no red-letter, italics or study aids). One Bible equals one language or translation.
- Import: Unbound Bible files (menu Help > Download Unbound Bibles opens the list; the Unbound site is discontinued and an archive repo exists), Zefania XML (SourceForge), OpenSong Bibles; native Praisenter format. Export: Praisenter format only. Bibles can also be created and edited in the app: tree editor, bulk text editor for a book or chapter (not a whole Bible), drag reordering, copy/cut/paste of books, chapters and verses (also between Bibles), "Sort by Number" and "Number by Order" commands, Save As.
- Presentation: choose a template, a primary Bible and optionally a secondary Bible (shown side by side when the template has Secondary placeholders), then jump by book/chapter/verse and press Find, or step with Previous/Next buttons (they show chapter and verse counts); Previous/Next verse boxes show the neighbouring verses. Ctrl/Command with Next appends verses to the same slide.
- Bible search: Lucene-based, up to 100 results ("Found 100+ matching results"), a relevance Score column, highlighted matches, one Bible at a time, optional restriction to one book, search type Phrase / All words / Any words, match type Exact / Fuzzy (default Phrase + Exact). Ctrl/Command with double-click appends several verses. A copy icon copies reference and text.
- Notifications use the same templates (see Timers and messages below).

### Slides and presentations
- Slide editor (Editor page): multiple documents open as tabs (Bibles, songs, slides), unsaved tabs show a different colour, Save/Save All/Save As, undo/redo per editor (history lost when the editor closes), copy/cut/paste of elements, toolbar plus right-hand Side Pane with instant property changes.
- Two kinds of slide: ordinary slides and slide templates; a slide with at least one placeholder component is a template that Bible, song and notification presentation can use. The slide has name, an unused "Time" (duration, "Not currently used"), opacity, target size and a standard-size picker, and a transition. Slides are not imported from PowerPoint, Keynote or PDF ("Praisenter does not support import of slides from other applications"). PDF is only used as a text source for songs.
- Components: Text, Placeholder (Type Title or Text; Variant Primary or Secondary, with six variants defined and only two used), Date/Time (Java SimpleDateFormat patterns with presets such as `EEEE MMMM, d yyyy h:mm a z`), Countdown, Media (image, video, audio). Date/time and countdown formats are typed patterns; the countdown supports Y/M/D/h/m/s tokens, three modes (to a target date and time; time-only recurring such as service start; duration that restarts every time it is shown), a "Stop at zero" switch, and negative values when it is off.
- Layout: move by drag or arrow keys, 8 sizing handles, snap-to-grid (grid lines not drawn), layers (move up, down, to front, to back), opacity, delete.
- Styling per slide and per component (details under Text styling below). A slide or component has a single background: none, colour, gradient, image or video. A slide with placeholders animates the placeholder text but not the slide background, so a video background keeps playing.
- Scaling: when a slide's size differs from the display, Praisenter "fits" the slide and its components to the display; a primary display lets new slides take the right size.
- Show/Hide: Show uses the new slide's transition and transitions the old one out; Hide uses the shown slide's transition. Same slide shown again animates only the placeholders. Show during an in-progress transition cancels it (setting can make it wait instead).
- Preview Transition toggle previews the transition in the controller before showing. Auto-show toggle: pressing Next sends the next verse or section straight to the display.
- Queue: each display controller has a queue; Add to Queue saves the slide being previewed; queued Bible/song items remember Bible/book/chapter/verse or song/section, so clicking returns the controller to the right tab and Next/Previous continue from there. Reorder by dragging, delete (key, menu, Remove Selected, Remove All), copy/paste or Ctrl/Command-drag to duplicate, also between display controllers. A queued slide can be turned into a new standalone slide (keeps its templated text). Queues are saved with the application state, but there is no save/load of a queue as a service file and no auto-advance ("no auto-play yet").

### Media (images, video, audio, backgrounds)
- Images: PNG, JPG/JPEG, BMP/WBMP, TIFF, WebP, GIF (TwelveMonkeys ImageIO plugins for JPEG, TIFF, BMP, WebP; metadata-extractor for EXIF). Images can be tiled, scaled (None, uniform / keep aspect ratio, non-uniform / stretch) and colour adjusted.
- Video and audio: on import, files are transcoded by a bundled FFmpeg 8.1 into mp4 (video) and m4a (audio) by default, with the FFmpeg command lines editable in settings; "hundreds of formats" are accepted that way. Transcoding can be turned off, in which case only formats JavaFX Media plays natively work. Audio volume is measured with `mean_volume` and adjusted toward a target dB level during transcoding (3.1.7+, applies to media with audio). Video thumbnails are extracted with FFmpeg (default: 10 frames at 2 fps). If frame selection fails a fallback image is generated.
- Per-media options: loop, mute, scale mode, colour adjustment (hue, brightness, contrast style adjustments), tile image. Audio only plays through a Media component.
- Backgrounds: video or image as slide/component background. Borders: none, colour or gradient with width, style (dash patterns), radius, line cap and join.
- Colour picker: default palette plus custom colour in HSB, RGB or web mode with opacity. Gradients: two-stop linear or radial with draggable stops, cycle and offset settings.

### Live input (cameras, capture)
- None. The manual and site do not mention cameras, capture cards or screen capture as inputs.

### Text styling and templates
- Any installed system font, weight (normal/bold), style (normal/italic), size in points, horizontal and vertical alignment, fill as colour or gradient, text border (stroke), padding per edge, shadow or glow (inner or outer, X/Y offset, radius, spread), border radius.
- Font scaling modes: None, Reduce size only (shrink when text overflows) and Best fit (grow or shrink to fill). All text in a component has one style; no per-word formatting.
- Templates for Bible, song and notification are ordinary slides with placeholders, so the same editor is used. Placeholder variants allow three-component layouts (title, primary text, secondary text).

### Transitions and animations
- Transition functions in source: Swap, Fade, Push, Split, Swipe, Zoom, Shape (circle) and Blinds, each with In/Out type, direction (up, right, down, left, clockwise, counter-clockwise, wedge up, wedge down), orientation (horizontal/vertical), operation (expand/collapse), duration and easing. Easing functions: Linear, Quadratic, Cubic, Quartic, Quintic, Sinusoidal, Circular, Exponential, Bounce, Back, Elastic, each with In/Out/Both.
- Each slide carries its own transition; component animations are part of the same animation model (animations on slides, "animations" listed among slide features on the site).
- Settings: "Wait for in-progress transitions to complete" (default: cancel and switch) and "Placeholder transition behavior" (Placeholders only, All content, Entire slide).

### Audience output and multiple screens
- Each connected display gets a display controller on the Present page, so different content can go to different screens (example in the manual: congregation and a minister's TV). The number of outputs is limited only by what the system exposes.
- First run detects displays, hides the command (taskbar) display, and picks the next one as primary. Add Display lets the user add screens or NDI outputs; Hide removes a display from use; Rename (default name `# ID=2 (-1920,0) 1920x1080`); Identify shows the display number on that screen for a few seconds.
- Linking (3.1.6): one controller drives several displays; a linked display's own controller still works and its content is replaced when the master sends again. One master can link many displays; no chains and no two masters for one display.
- Display changes (add/remove/resolution) are watched at runtime and may clear a display. macOS needs "Displays have separate Spaces" off; Windows needs Extend, Ubuntu Join Displays.
- Slides can be fully or partly transparent (checkerboard indicates it), which blends with whatever is under the window.

### Stage/confidence display
- No dedicated stage display. A separate display controller can show different content on another screen, and the 2015 request for a lyrics/chords-only output (issue #29) was closed without a documented feature.

### Remote control and mobile apps
- None found. The app is controlled from the operator's computer only; the manual and site do not mention a web remote, phone app or MIDI input.

### Broadcast and streaming (NDI, alpha key, OBS)
- NDI output (since 2023-12-09, 3.1.2 timeframe): create NDI displays with a source name, frame rate and size; video only, no audio (JavaFX does not expose the audio stream). Default NDI frame rate setting is 60 FPS; 24 FPS is described as the lowest smooth value. "Render optimizations" skip redundant frames for static content (on by default). NDI displays can be linked, hidden and deleted. Intended use per the manual: combine Praisenter content with other sources in OBS or similar tools (a user asked in discussion #37 for lyrics and Scripture as a transparent overlay for live streams; whether alpha is carried in the NDI frames was not verified).
- On Ubuntu snaps, the user connects the `avahi-control` plug for NDI; the README describes testing with OBS Studio, DistroAV and the NDI runtime snaps.
- No SDI, capture-card or Decklink output is documented.

### Timers and messages
- Date/time and countdown components (see Slides). The countdown can count to a date, to a recurring clock time or for a duration.
- Notifications: overlay text over whatever is showing, using a notification template (needs a placeholder with Type = Text, Variant = Primary), with their own controls (not Show/Hide). The 2.x notes mention a notification wait period and an on-screen position; whether these survive in 3.x's controls was not verified in the manual.

### Integrations
- File-only: CCLI SongSelect song files, ChordPro, OpenLyrics, ChurchView, Unbound/Zefania/OpenSong Bibles, NDI. There is no Planning Center, CCLI reporting, MIDI, DMX, Stream Deck, ProPresenter or EasyWorship import (EasyWorship and other tools are not in the manual's import list).
- Links to Unbound Bibles download page, GitHub issues/discussions and manual from the Help menu; Check for Update compares the installed version with `release-version.txt` on GitHub.

### Cloud, sync and collaboration
- None. There is no account, cloud or sync. The way to move content between computers is export/import (zip in Praisenter format; "build at home, export, import at church"). Praisenter collects no data (Mac App Store privacy: "Data Not Collected"). The "Raw" export format returns the original files and can duplicate assets on re-import.

### Import/export and backup
- Export of any selection to a zip. Formats per type: Bibles (Praisenter), songs (Praisenter, OpenLyrics, ChordPro), slides (Praisenter), media (Praisenter or Raw). Always use Praisenter format between workspaces to avoid duplicates.
- Backup is manual (copy the workspace folder, or export). Workspaces are plain folders with JSON files.
- Atomic file saving with copy-before-write (3.1.14) and an upgrade archive folder for old data.

### App, settings and languages
- Menus File/Edit/Window/Help; hotkeys: Save Ctrl+S, Save All Ctrl+Shift+S, Undo Ctrl+Z, Redo Ctrl+Y (Ctrl+Shift+Z on Ubuntu), Copy/Cut/Paste Ctrl+C/X/V, with Command on macOS; Delete removes the selected element in the editor; arrow keys move components. Zoom (Window menu) scales the whole interface for touch screens.
- Settings are saved per workspace: Theme (AtlantaFX themes with light and dark variants; default Primer Dark), Accent colour (blue, purple, pink, orange, green, yellow), Language (English only is shipped; users can add `messages_<lang>.properties` files in the `.praisenter3/locales` folder), Debug mode, slide-transition behaviour, Bible confirmation dialogs, media transcoding (audio extension m4a, video extension mp4, FFmpeg commands, target volume) and NDI options. A "Reload styles" button supports user-edited CSS.
- Application and workspace logs open from the Help menu. Help > About shows the version, NDI and FFmpeg attribution.

### Licensing and pricing
- Free for any use, any number of computers, no registration. BSD-3-Clause source. Installers: Microsoft Store (free), Snap Store (free, `sudo snap install praisenter`), Mac App Store (free, Utilities category, 143.9 MB, macOS 13+), and GitHub release assets (MSI 199 MB, DEB 191 MB, snap 553 MB, DMG 196 MB, MSIX 254 MB for 3.1.14). The site says the store versions are the safest official builds and that MSI/DEB installs "require more steps".
- Stated hardware: 4 GB RAM or more, a recent multicore CPU, at least two video outputs (one is enough for NDI-only use); video processing and NDI benefit from stronger hardware.

## Innovative ideas

1. **Workspace folders.** Everything (Bibles, songs, slides, media) lives in a folder chosen at launch, so a church can keep separate workspaces or share one.
2. **Templates are slides with placeholders.** Any slide containing a placeholder component becomes a template that Bible, song and notification content flows into. One editor serves both slides and templates.
3. **Transcode on import.** A bundled FFmpeg converts video and audio to mp4 and m4a on import, so playback is predictable live.
4. **Per-display queues and transition preview.** Each display controller has its own queue, and a Preview Transition toggle shows the transition before going live.
5. **Primary and secondary Bibles side by side.** When the template has secondary placeholders, a second translation is shown next to the first.
6. **Lucene-indexed library.** Lyrics, Bibles and slides are indexed together, with a relevance score and highlighted matches.

## Tech stack

### Confirmed
- Language and runtime: Java. `pom.xml` sets `maven.compiler.source/target` 25; README requires JDK 25 or higher and builds with Azul Zulu 25 with JavaFX. GitHub language bytes: Java 2.27 MB, CSS 0.40 MB, HTML 0.19 MB (manual), shell and PowerShell for packaging.
- UI: JavaFX. `pom.xml` declares `javafx-base`, `javafx-controls`, `javafx-media`, `javafx-swing` and `javafx-web` at 26.0.1 (the property `javafx.version` still says 25) with platform classifiers; the macOS profile leaves out `javafx.web` because of an App Store issue (JDK-8289521). Theme library: AtlantaFX 2.1.0 (`atlantafx-base`). Styling through JavaFX CSS (`base.css`, `accent.css`, `icons.css` in resources; a Reload styles button for user CSS). Source package layout: `data/` (model, persistence, search), `ui/` (display, library, slide editor, bible, song, themes, undo, upgrade).
- Rendering of output: JavaFX scene rendering per display (`ScreenDisplayTarget`), slides are JavaFX nodes (`SlideView`, `JavaFXSlideRenderer`), animations built from JavaFX transitions (`SwapTransition`, `PushTransition`, `SplitTransition`, `SwipeTransition`, `BlindsTransition`, `ShapedTransition`, plus custom interpolators). NDI output renders frames from the scene (`NDIVideoFrame`, `FramesPerSecondTimer`) and sends them with the NDI SDK.
- Video/audio playback: JavaFX Media (`javafx-media`); import transcodes with an FFmpeg/FFprobe executable run as a child process (manual: "communicates with it using shell commands"; command templates such as `{ffmpeg} -v error -i {source} -y -ignore_unknown {volumeadjust} {target}`). FFmpeg 8.1 static builds are distributed as the Maven artifact `org.praisenter:ffmpeg` (built from BtbN for Windows and Linux, Martin Riedl for macOS) and located via `-Dpraisenter.ffmpeg.dir`. FFmpeg and its GPLv3 licence text ship with the app.
- NDI: `org.praisenter:ndi-bridge` (Java 22+ Foreign Function & Memory bindings, no JNI) loads the NDI runtime, which comes from `org.praisenter:ndi` 6.3.2.0 (Processing.NDI.Lib.x64.dll, libndi.so, libndi.dylib). Earlier versions (2023-12 to 2026-01) used the Devolay Java wrapper (named in commit messages). The About dialog carries NDI attribution; the manual notes the trademark.
- macOS sandbox: `org.praisenter:macos-ssb-bridge`, Java FFM access to app-scoped security bookmarks, used for Mac App Store sandboxing.
- Storage: plain files in a workspace folder (`workspace.json`, `bibles/`, `songs/`, `slides/`, `media/`, `_index/`, `logs/`, `temp/` from `WorkspacePathResolver`). Items are JSON written with Jackson (`jackson-databind`); a `@format` and `@version` property is written in every file. Media thumbnails are PNG-encoded in JSON serializers. App-level data lives in `~/.praisenter3/` (logs, locales, styles, upgrade). Export files are zips made with Commons Compress.
- Search: Apache Lucene 10.5 (core, memory, highlighter, queries, backward-codecs) for fuzzy and phrase search with highlighting; the index is rebuilt automatically when an old index version is detected (3.1.14).
- Other libraries: Apache PDFBox 3.0.8 (PDF text import), Apache Tika core 3.3.3 (MIME detection), commons-io, commons-lang3, commons-text, log4j 2.26.1 with SLF4J bridge, metadata-extractor, javax.activation. JUnit 6 (junit-bom 6.0.0) for tests (`src/test`).
- Packaging and updater: `jpackage` with a custom jlink runtime image (`-Xms1g`, JavaFX internal exports); Windows MSI (WiX 6) and MSIX (Visual Studio `.wapproj`) for the Microsoft Store; Ubuntu `.deb` plus a strictly confined snap on base core22 with the gnome extension and plugs (`home`, `network`, `opengl`, `audio-playback`, `avahi-control`, `x11`, `wayland`, `removable-media` and others); macOS app-image to signed `.pkg` (App Store) and adhoc pkg and DMG, with Intel, Apple Silicon and a universal build. CI is GitHub Actions (`build-all.yml`, composite actions per platform). Update behaviour: store builds update through the store; MSI/DEB users must reinstall; "Check for Update" reads a version file over HTTPS.
- OS requirements: Windows 10 22H2 x64+, Ubuntu 22.04 x64+ (snap works on other distributions that support snaps; snap is amd64 only), macOS 13.0+ (Mac App Store). Older generation (2.x) required Java 7, 512 MB free RAM and Windows XP SP3/Vista+, Mac OS X 10.7.3+ and Ubuntu 11.04+.
- Older generation (2012-2014): Swing GUI, Xuggler 5.4 (an FFmpeg wrapper) for media, JAXB for preferences, a Java Web Start JNLP download plus a zip archive, an embedded database zip for songs/Bibles, JOGL binaries tried but unused; Xuggler's GPL v3 forced the GPL distribution.
- Networking: only outbound HTTPS for the update check and browser links; NDI uses the NDI runtime on the LAN (mDNS through Avahi on Linux). No remote control server.
- Cloud backend: none.

### Inferred
- The display output is a borderless JavaFX stage per screen; high-resolution output scaling in 3.1.13 ("better support for output device scaling") and the 3.1.12-era Windows/macOS display fixes suggest it relies on JavaFX `Screen` APIs with DPI scaling handling. Not verified in the code read.
- Large installers (about 190 to 250 MB; manual quotes ~500 MB unpacked/"large download") follow from bundling a jlink JVM with JavaFX, FFmpeg and the NDI runtime, which in turn explains the 4 GB RAM recommendation and `-Xms1g`.
- NDI frames are captured by snapshotting the JavaFX scene at the configured frame rate (the code has a frame timer and frame queue with 3.1.14 notes about an "unbounded frame queue" fix), so NDI cost grows with FPS and resolution; the manual's advice to lower FPS and the render-optimization option are consistent with this.
- "No audio over NDI" follows from JavaFX Media not exposing decoded audio (the developer states this in discussion #37).
- Workspace-per-folder with JSON and a Lucene index suggests the whole library is read at start; the 3.1.14 fixes for temp-staging, partial writes and index upgrades fit that design. No database engine appears in the dependencies.

## Sources

- https://praisenter.org/
- https://praisenter.org/manual/
- https://manual.praisenter.org/pages/quickstart.html
- https://github.com/praisenter/praisenter
- https://github.com/praisenter/praisenter/releases
- https://github.com/praisenter/praisenter/issues
- https://github.com/praisenter/praisenter/discussions (threads 37, 38, 42)
- https://raw.githubusercontent.com/praisenter/praisenter/master/README.md
- https://raw.githubusercontent.com/praisenter/praisenter/master/pom.xml
- https://raw.githubusercontent.com/praisenter/praisenter/master/LICENSE.md
- https://raw.githubusercontent.com/praisenter/praisenter/master/src/main/resources/org/praisenter/manual/manual.html
- https://raw.githubusercontent.com/praisenter/praisenter/master/packaging/linux64/snap/snapcraft.yaml
- https://raw.githubusercontent.com/praisenter/praisenter/master/packaging/windows64/msi/jpackage.args
- https://raw.githubusercontent.com/praisenter/praisenter/master/packaging/macos64/app/jpackage.args
- https://raw.githubusercontent.com/praisenter/praisenter/master/src/main/java/org/praisenter/ (Constants.java, Version.java, data/workspace, data/slide/animation, data/media, ui/display, ui/themes, ui/upgrade)
- https://api.github.com/repos/praisenter/praisenter (repository, releases, tags, contributors, commits, git tree, languages)
- https://github.com/praisenter/praisenter/tree/b061198eb268a730fe359e2d0e64180a22762cd7 (ReleaseNotes.txt for 1.0.0 to 2.0.4, 2014 snapshot)
- https://github.com/praisenter/ndi-bridge
- https://github.com/praisenter/ndi-natives
- https://github.com/praisenter/ffmpeg-natives
- https://github.com/praisenter/macos-ssb-bridge
- https://github.com/praisenter/unbound-bible-archive
- https://web.archive.org/web/2014/http://www.praisenter.org/ (old WordPress home page)
- https://web.archive.org/web/2016/http://www.praisenter.org/news/ (2.0.x release posts, 1.0 announcement)
- https://web.archive.org/web/2016/http://www.praisenter.org/features/
- https://web.archive.org/web/2016/http://www.praisenter.org/download/
- https://web.archive.org/web/2016/http://www.praisenter.org/faq/
- https://web.archive.org/web/2016/http://www.praisenter.org/license/
- https://snapcraft.io/praisenter
- https://apps.apple.com/us/app/praisenter/id6756894623
- https://apps.microsoft.com/detail/9phhwb94w800 (JavaScript-only page; used as a link target, no content read)
- https://linux.softpedia.com/get/Religion/Praisenter-103105.shtml (2.0.4 mirror)
- https://www.capterra.com/p/170171/Praisenter/ (one 5.0 review, per search summary)
- https://toolradar.com/tools/praisenter (listing, per search summary)
- https://g2.com/products/praisenter/reviews (no reviews, per search summary)
