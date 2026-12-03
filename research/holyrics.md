# Holyrics

Holyrics is a church presentation program for projecting song lyrics, Bible verses, announcements, images, audio and video during services, with a stage ("return") view, a communication panel, a playlist/schedule system and a phone remote app. It is made by Lima Giran Ltda., a Brazilian company (site `holyrics.com.br`; the App Store seller is Vinicius Lima da Silva, copyright line "© 2016 - Lima Giran Ltda."). The desktop program is proprietary and free to use ("Holyrics is free" on the home page; third-party listings label it "Freeware" and "Proprietary"). Optional paid extras are a monthly online subscription called Holyrics Plan (US$ 2, 3 or 7 per month), a paid iOS remote app (US$ 0.99) and a separate paid background-content service, Worshipwide. It runs on Windows (32 and 64-bit), Linux (64-bit) and macOS (needs Java 8), with remote apps for Android and iOS. The first public release was v1.0.0 on 13/11/2016. The current version is 2.30.0, dated 15/09/2026. Researched on 2026-12-02 from the official site (home, software, app, download, about, terms, plan, changelog and tips pages), the official GitHub account `holyrics`, the iOS App Store listing and third-party download listings (Uptodown, APKPure, SoftDeluxe, OBS forum).

## Development history

Dates on the official changelog are DD/MM/YYYY. The changelog has 71 entries and every version is listed below (grouped where the content is small). The changelog marks items as News, Changes and Fixes; this table lists the notable ones. Only 2.0.0 and later have the desktop feature set described later in this file.

### 2016 to 2019 (v1.0 to v2.12)

| When | Version | What landed |
|---|---|---|
| 13/11/2016 | 1.0.0 | First release. No notes listed. |
| 30/11/2016 | 1.0.1 | Footer for adding lyrics to a group profile only when a group exists. Fixes for adding video to a theme, saving video themes, updating Bible verses online. |
| 01/12/2016 | 1.0.2 | PowerPoint import fixes (one lyric per file; list refresh). |
| 10/12/2016 | 1.1.0 | Optimised video themes. Fixes: offline search, restart after backup import. |
| 17/12/2016 | 1.2.0, 1.2.1 | Scheduled alerts. More than one verse at the same time. Options for how the verse description appears. 1.2.1 fixed video-theme footer and loop conversion errors. |
| 03/01/2017 | 1.3.0 | Image presentation (Tools menu). Clock on the wallpaper. |
| 22/01/2017 | 1.4.0 | Create an image from a theme and typed text. Fade in/out at presentation start/end. Mobile app updated (alerts, announcements, phone-typed text, Bible version change). Link to the YouTube tutorial list. Alerts and clocks can have a transparent background. |
| 01/05/2017 | 2.0.0 | Audio and video playback. Transition effects between slides. Stage View. Favorites bar. Vertical/justified alignment and custom margins in themes. Automatic line break. Per-song theme. Media-specific playlist. Custom paragraph formatting. Title and artist on all slides. F9 blank / F10 black screen for the Bible. Reports and schedules saved to Excel (`.xlsx`). Countdown. Communication Panel. "LIVE" window. Option to disable remote control via the app. Side-scrolling alert. |
| 22/06/2017 | 2.1.0 | Automatic Presentation with audio. Create a video from an Automatic Presentation. Real-time slide editing. Projection position adjustment. Batch delete of songs. |
| 15/09/2017 | 2.2.0 | Chat between computer and mobile app. Freeze screen. Theme video playback speed. Update data over the internet. Scheduled tasks (start a presentation/media at a time). New slide transitions. First "Holyrics Plugin" (the HTTP server for browsers/streaming software). F8 to show background. Import lyrics from `.doc`/`.docx`. Theme video length limit raised to 600 seconds. |
| 26/12/2017 | 2.3.0 | Per-paragraph theme/background. Spell checker. "Go to" slide shortcut keys. HTML (text mode) transmission with shorter delay. Simulate Projection. Bible Responsive Reading. Two Bible versions at once. Activity Report. Import `.txt` and `.scct` (Super Songs). Chat inside the main window. Countdown in favorites. |
| 01/03/2018 | 2.4.0, 2.4.1 | Dark Mode. Save playlist to a file. System variables (time, date) in slide text. Auto-mark songs as played. Chat user list. Extended background. **Mac and Linux versions officially available on the website.** 2.4.1: plugin white treated as transparent in HTML streaming, so OBS Chroma Key is unnecessary. |
| 23/05/2018 | 2.5.0 to 2.5.2 | Role-based schedules. Logo layer (can be an animated GIF). Text outline/fill and character spacing in themes. MIDI communication. Scheduled tasks by weekday. Batch PowerPoint lyric import. 2.5.2 (08/08/2018): Bible Nova Versão Transformadora. |
| 26/10/2018 | 2.6.0 | First licensed Bible set from Sociedade Bíblica do Brasil (NTLH, NAA, ARA, ARC) and Sociedade Bíblica Trinitariana (ACF). Lyrics comments shown on return monitors. Split long verses. VLC video on return monitors. Compare-translations button. Shortcut list in Help menu. |
| 15/01/2019 | 2.7.0 | Bible KJA. Custom Message. Chat file transfer. Bible translation labels (shortcuts). Drag-and-drop to media tabs. Batch theme import. |
| 01/03/2019 | 2.8.0, 2.8.1 | Compatibility update for the new iOS app (the iOS app's first App Store entry is dated 03/01/2019). |
| 01/05/2019 | 2.9.0, 2.9.1 | Advanced slide editor. Create a video from images. Spanish interface. Batch theme export. Favorites-bar wallpaper option and shortcuts to features. Logo auto show/hide. VLC fade in/out. Presentation timer in the footer. |
| 09/07/2019 | 2.10.0 | Multiple Choice (quiz). Draw Lots. Highlight part of a verse. Saved text formatting. Image transparency. VLC skip 10/30 seconds and start at exact time. |
| 25/09/2019 | 2.11.0 | Share the lyric playlist online. Search media in subfolders. Logo with F9. VLC webcam listing. Italian translation. |
| 02/01/2020 | 2.12.0 | PowerPoint control from the program (beta, Windows only, needs PowerPoint). Text tab. Passwordless mobile access management. Online song search on holyrics.com. Support for very large and JPEG/CMYK images. List duplicate songs. Automatic updates announced for Linux and Mac. |

### 2020 to 2022 (v2.13 to v2.19)

| When | Version | What landed |
|---|---|---|
| 20/06/2020 | 2.13.0 | Redesigned components and windows. Multiple Choice scoreboard. Wallpaper per service. Basic media editor (cut audio/video, crop images). Scoreboard. News channel in the main window. Serbian translation. Privacy Policy link. ChordPro tag handling. |
| 01/02/2021 | 2.14.0 to 2.14.2 | NIV, NVI (Portuguese), NVI (Spanish) Bibles. Draw Lots and polls via Telegram; questions via Telegram. New HTML 3 output. Per-output choice of presentation types. 2.14.2 (19/02/2021): Russian translation. |
| 05/04/2021 | 2.15.0, 2.15.1 | Bible Almeida Século 21. Manual per-song translation. Per-screen translation and Bible version. Slide description on projection. Per-screen alert. Automatic Presentation for text. |
| 01/06/2021 | 2.16.0 to 2.16.4 | Download playlist and files from Planning Center. Triggers (automatic actions on events). Separate Verse Description and Verse Theme screens. Fixes for holyrics.com.br server communication (02/10/2021) and Google lyrics search (05/10/2021). |
| 13/04/2022 | 2.17.0, 2.17.1 | **Google Drive cloud sync and automatic backup.** Different formatting for current vs other Stage View slides. Show all slides of a song on the return screen. Quick Bible verse during PowerPoint. Image adjustments. Telegram short link and QR code. Archive instead of delete for lyrics. Animated GIF display. Linux JavaFX media error fixed. |
| 16/08/2022 | 2.18.0 | API Action items (URL or MIDI requests). **JavaScript** automation. Theme/background tags and rules. Lyrics key, BPM and time signature fields plus user-defined extra fields. Per-item MIDI shortcuts. Per-screen images. Video background BPM sync. Text item for the communication panel. 2.18.1 (12/12/2022): Nova Bíblia Viva and New Russian Translation. |
| 21/03/2023 | 2.19.0 to 2.19.2 | Bible LBLA and NBLA. **Some online features began to require a Holyrics Plan subscription.** Collapsible playlist Title items. Font texture/background/outline (solid, transparent, gradient, image). Character spacing, horizontal alignment. Saved template playlists. Background Hue control. Local and online WebService. URL receivers with POST and headers. JavaScript methods as system variables. Full-screen browser for URL items. 2.19.2 (18/04/2023): lyrics web search moved to holyrics.com; `copyright` field. |

### 2023 to 2026 (v2.20 to v2.30), detailed

| When | Version | What landed |
|---|---|---|
| 14/08/2023 | 2.20.0 | Folders/subfolders in the favorites bar. Streaming item (shortcut to a platform). Link an audio file or streaming URL to a song. Text subfolders. Map verses across languages when showing two versions. Styled text tags. **JSCommunity** online repository for sharing JavaScript. Custom status and dynamic input parameters for scripts. Webcam and PowerPoint slide-change triggers. Hymnal default order. Manual timezone. Per-screen wallpaper. Margin for VLC video. Played-songs report filter by service and "timeline" tab. RTL alphabet rendering fix. |
| 16/01/2024 | 2.21.0, 2.21.1 | Video background on an extra screen. Editable hotkeys. Event-specific wallpaper. Stage View shows next image (also for ppt/pptx). Draw Lots multiple items. Playlist schedule time per item from event start. Telegram notifications for Question, Poll and Draw Lots. Chat sync with a Telegram group. WEBP images. Typo-tolerant lyrics filter. Downloads-folder shortcut. Multiple Choice audio per question. 2.21.1 (23/01/2024): editor and report fixes. |
| 16/04/2024 | 2.22.0, 2.22.1 | Spanish NTV Bible. "Team" item for rosters. Telegram Files window. Telegram chat syncs media. **Three Bible translations at once.** Context Action scripts (right-click menu). PPT/PPTX progress on the return screen. Blur for aspect-ratio-mismatched images. Import video/image into a slide without adding to "my images". Plan "share" syncs in real time (basic data). Advanced schedule filters. Renaming a library file updates references. Images in the videos tab play as videos via VLC (default 10 s). 2.22.1 (19/04/2024): spreadsheet export and backup restore fixes. |
| 20/08/2024 | 2.23.0, 2.23.1 | **Modules** (Tools menu): JavaScript solutions that can be created or added. Find (Ctrl+F) and Replace (Ctrl+H) in editors. Run a `.txt` file as a presentation. Material Symbols icon list. Triggers for media from a folder and chat messages. "Multiple Actions" receiver. JS Monitor window. Script editor code suggestions (Ctrl+Space). Import lyrics via JavaScript. Arrow-function support. Bible window can open without closing the main window. 2.23.1 (23/08/2024): fix for high CPU use with many media files. |
| 10/12/2024 | 2.24.0 | Option to remove start and end slides. Conditional favorites-bar display. Remaining time of the current Automatic Presentation slide. Independent Bible book-grid language. Custom fields on Text items. Real-time chord tone on the return screen. Quick Bible verse during any presentation. VLC rotated-video support. Simulate Projection up to 3 screens (was 2). |
| 18/03/2025 | 2.25.0, 2.25.1 | **Custom Messages over the internet (needs Plan), accessible via Telegram.** Styled Model (CSS-like templates). Several slide sequences per song. Plain Text and Communication Panel insert types. Background-video resolution/bitrate limits. Middle-click media preview. Settings search box. 2.25.1 (22/03/2025): Automatic Presentation, countdown colour and slide order fixes. |
| 15/07/2025 | 2.26.0, 2.26.1 | Bible NLT, THE MESSAGE, BKJ 1611. Non-sequential verse selection with Ctrl/Shift. Rules with conditional execution and exact times. Display settings presets. Trigger/API receivers in one editor. Random announcements. Theme Tag, Background Tag, song group and Bible version triggers. Option to disable video file cache. Separate fade in/out per presentation type. Multiple Choice JSON import/export. Per-item-type and per-slide transition effects. Hide slide text on the public screen for video lyrics. Planning Center ServiceType by folder. 2.26.1 (18/07/2025): macOS VLC playback and audio progress bar fixes. |
| 28/10/2025 | 2.27.0, 2.27.1 | **Worshipwide content integration (subscription)** in the theme background window. "Holyrics Action" receiver type. Native "Actions" item (control VLC, open windows, change Bible version). Pause trigger execution. Alert text during VLC video. Ctrl+Shift+F verse-passage search. Fixes for receiver editor, custom colour, possible crash listing webcams. 2.27.1 (29/10/2025): image display on Linux/macOS, Worshipwide adjustment. |
| 14/04/2026 | 2.28.0, 2.28.1 | Stage View appends the beginning of the next verse. Per-item triggers and trigger delay. Countdown multi-text syntax by remaining time. **Multiview window** previewing several screens. Draggable collapsed Title items. Logo presets. Program start/end triggers. Automatic Presentation chaining. **MIDI Time Code sync for VLC.** Bible window grid/width settings. Wallpaper clock position. Hide presentation types per physical output. Verse reference alignment independent of Theme. Background-from-"my videos" item. **Interface languages translated automatically using AI.** 2.28.1: smooth transition fix for video backgrounds. |
| 15/07/2026 | 2.29.0 | **Volunteer-management integration** (asaph, LouveApp, Voluts) via File > Open. **Screen mapping with Vertex Mapper** (free licence included for Holyrics use). **NDI output (text layer only, not videos).** Cloud-sync permission management per device. Zoom of the displayed image. **Tags for lyrics, text, audio, video, images.** JavaScript development mode syncing `.js` files for external IDEs. "Manage access without password" shows last connection. Bible book name in uppercase. Planning Center items with multiple attachments. Plan login token. JavaScript logs saved to file. |
| 23/07/2026 | 2.29.1 | Fixes: VLC context menu blocking video scaling; dragging media onto a Text slide; custom Bible theme on NDI output. |
| 15/09/2026 | 2.30.0 | **User Data API** to list online program data. Google Drive cloud-sync conflict-resolution dialog. JSLib and Modules updates. Fix for cloud sync stopping when a symbolic link target was unavailable. |

### Mobile apps

| When | Version | What landed |
|---|---|---|
| 01/03/2019 (App Store entry; see 2.8.0 above) | iOS 0.0.1 | First iOS listing. |
| 06/11/2019, 23/11/2019 | iOS 0.0.2, 0.0.3 | iOS 13 keyboard search fix; fix for not opening on some old devices. |
| 04/03/2024 | iOS 1.0.0 | Dark theme, passwordless access, Spanish/French/Russian, lyrics editing and internet search, "Music on PC" and "Texts on PC" tabs. |
| 02/04/2024 | iOS 1.0.1 | Paste option in the lyrics editor, Spanish Bible books, Ukrainian translation. |
| 2026 (per third-party listings) | Android 2.19.4 (25/04/2026), 2.20.0 (07/07/2026), 2.20.2 (21/07/2026) | 2.20.2 notes: translated into new languages; select a verse from a text list in the verse grid. Dates are from Uptodown/APKPure, not from Google Play, which could not be read. |

iOS dates were shown as MM/DD/YYYY on the App Store page and are converted here.

### Patterns

- **Cadence.** Roughly 2 to 4 minor releases per year since 2017 (2.0.0 in May 2017 through 2.30.0 in Sept 2026), each followed by a patch release within days when needed. Releases from 2.13 onward are usually one big minor in the first half of the year and one in the second half. There is no public beta channel on the site; the 2.12.0 PowerPoint control was labelled beta inside the notes.
- **Direction.** 2016 to 2018 focused on core projection (themes, VLC media, stage view, scheduling). 2019 to 2021 added quizzes, Telegram audience participation, Bible licensing and per-screen settings. 2022 onward shifted to automation and extensibility: API items, JavaScript, Triggers, Modules, JSCommunity, an HTTP API server, MIDI, a "Rules" engine, plus cloud sync via Google Drive. 2025 to 2026 added integrations (Planning Center, volunteer apps, Worshipwide, NDI text output, Vertex Mapper) and AI-translated interface strings.
- **Monetisation.** The desktop program stayed free. Online features moved behind the Holyrics Plan subscription starting 2.19.0 (21/03/2023) and widened in 2.25.0 (Custom Messages over the internet), 2.29.0 (volunteer apps, cloud-sync permissions) and 2.27.0/2.29.0 (Worshipwide). The Plan page now shows three tiers. The iOS remote is a one-time US$ 0.99 purchase (stated in the FAQ as not a subscription).
- **Bible licensing.** Translations are added through publisher partnerships (Sociedade Bíblica do Brasil, Biblica, Tyndale, Lockman, Vida Nova and others) with a "thanks to" credit in each release note.
- **Recurring fix themes.** VLC and black screens with video backgrounds; Linux and macOS regressions (image display, Java media, links); HTML/Stage View output; cloud sync edge cases; mobile-app communication; Automatic Presentation; Planning Center import.
- **Ownership.** Single Brazilian company (Lima Giran Ltda.) throughout; the copyright line reads 2016 to 2026. No acquisition or ownership change was found.
- **Controversies.** None found in the sources read. The site notes a Holyrics Plan introduced in 2023 for features that previously did not exist online.
- **Open/community side.** From 2022 the vendor publishes GitHub repositories for the API server docs, JSLib docs, JSCommunity scripts, translations and plugin CSS (details under Tech stack).

## Features (current version)

Version 2.30.0. Items marked **[Plan]** need a Holyrics Plan subscription; **[Worshipwide]** needs the separate Worshipwide subscription; **[Windows]** is Windows only. Everything else is available in the free program. Sources are the home, software, features, FAQ and tips pages and the changelog. The site does not describe a trial or a feature-limited free edition.

### Service planning / playlist

- Services (recurring, e.g. "every Sunday 19h") and Events (one-off) with date and time. Recurring services generate playlists automatically; "Every" rules can hide specific weeks. Past playlists are kept as history.
- Each service/event has a lyric playlist and a media playlist. Media playlists hold lyrics, verses, text, audio, video, images, announcements, Automatic Presentations, countdowns, URL/streaming items and more.
- Title items that collapse/expand the items below them (dragging a collapsed Title moves its children). Per-item durations and a timeline showing estimated start times from the service start time.
- Save a playlist to a file; save template playlists ("saved lists") for reuse; share a lyric list online (viewable and downloadable in a browser); Ctrl+Z/Ctrl+Y in the service playlist.
- Favorites bar at the top of the main or Bible window with folders and subfolders; holds videos, images, announcements, actions, API items and scripts; items can be shown conditionally (only in a given window or service type); delay per item.
- Role/team scheduling: teams, roles and members; a member-based grid (yes/no per service) and a role-based grid. The page describes scheduling as basic, not a full team-management tool.
- Scheduled tasks (Tools): run an item on set weekdays/times; a notification appears one minute before with a cancel button; works only while the program is open; one-off tasks via right-click; seconds can be set.
- Reports: Songs Played (needs "played" marks or auto-marking), Schedule (count per member or song), Activity Report (must be enabled). Export to spreadsheet (`.xlsx`). A "timeline" tab in the exported played-songs worksheet. Merge history of duplicate songs.
- Announcements: background image plus text, auto-presentation of multiple announcements every X seconds, random order, archive.

### Songs and lyrics

- Library with search by title or excerpt (a "lyrics" checkbox is needed for excerpt search), grouping (e.g. by singer/group/hymnal), archive instead of delete, typo-tolerant filter, duplicate-song detection.
- Slide descriptions (verse, chorus, bridge, etc.) with shortcut keys (e.g. C jumps to the chorus) and aliases; sort/edit slide order without retyping; several slide sequences per song.
- Extra fields: key, BPM, time signature, author, copyright, notes, user-defined fields, streaming links, linked audio file.
- Manual translation per slide with display options: original on one screen and translation on another; same screen separated by a blank line; interleaved line by line. Multiple-language songs; AI-powered text translation in the translation feature **[Plan]**.
- Lyrics comments shown only on the return monitor (optionally with a video link).
- Editor features: "Corrector" button (strips commas/periods, trims lines), spell checker (some languages), Find/Replace, real-time editing from the main window, split paragraphs into lines, advanced editor with per-word font, size, bold, italic and underline, saved style presets, character spacing.
- Import: PowerPoint (batch), `.doc`/`.docx`, `.txt`, `.scct` (Super Songs), `.mufl`, ChordPro tags; lyrics web search on holyrics.com (pre-formatted as Standard 4 lines, Standard 2 lines, Widescreen 2 lines or Panoramic 2 lines); JavaScript can implement a custom web search; DMCA takedown contact on the site.
- Hymnal order: a group setting inserts the chorus between verses for every song in the group.
- Option to remove the opening title/artist slide and the end blank slide; Shift+F5 starts from the first lyric paragraph (F5/Shift+F5 can be swapped).

### Chords and music

- Real-time chord tone change on the return screen (footer, 3-dot menu); HTML output keeps repeated spaces (useful for chords); ChordPro tags can be converted to comments or removed.
- Song key, BPM and time signature fields; background video speed can follow the song BPM ("BPM Sync", e.g. lyrics 90 BPM and video 120 BPM give speed 0.75); the current BPM shows in the main window.
- MIDI input triggers slide changes (e.g. from a multitrack playback programme); MIDI output via API items; MIDI Time Code sync for VLC; per-song MIDI shortcuts. The MIDI page gives no note numbers or port details.
- Automatic Presentation with audio: lyric slides timed to an MP3 track; create a video from an Automatic Presentation.

### Bible / Scripture

- Many translations installed, via publisher partnerships plus public-domain texts, including NIV, NVI (Portuguese and Spanish), NTLH, NAA, ARA, ARC, ACF, KJA, A21, LBLA, NBLA, NLT, THE MESSAGE, NTV, BKJ 1611, Nova Bíblia Viva, New Russian Translation, Almeida Revista e Corrigida (Portugal), "a BÍBLIA para todos" and others (the About page lists the partners).
- Type a reference to show a verse ("a verse in 3 seconds/3 clicks"); Ctrl+F searches by excerpt; Ctrl+Shift+F searches within the selected book; non-sequential verse selection with Ctrl/Shift; history of recent verses.
- Show up to **3 translations at once**; different translation per screen; "compare translations" button; map verses between languages (Psalm 23 in English to Psalm 22 in Russian); optional separator line; verse numbers; reference only; book name uppercase.
- Split long verses across slides; multiple verses per slide; continue into the next chapter; alternating reading with a "church/leader" label; Responsive Reading mode; partial formatting of a verse (italic/underline part of a verse); verse reference position and per-screen description theme.
- Bible window with book/chapter/verse grids (configurable columns and width), favorites, preview panel and playlist, and the favorites bar.
- Quick verse display during any presentation without ending it (also during PowerPoint and from a Text item or `.pptx` containing a reference).

### Slides and presentations (PowerPoint/PDF/Keynote)

- **PowerPoint control [Windows]**: `.ppt`/`.pptx` run from the program, needs Microsoft PowerPoint installed; progress shown step by step on the return screen; quick Bible verse during PowerPoint.
- No PDF or Keynote presentation feature is described on the sources read. Other files open with the operating system's default application.
- Free Text items (title/search, subfolders, auto-split into slides, per-slide themes, custom fields, comments for the stage view). `.txt` files can run as presentations.
- Quiz tools: Multiple Choice (sequential or random, countdown, audio cues, scoreboard, JSON import/export) and Scoreboard; Draw Lots (number range or list, multiple items at once, audio, render settings).
- Full-screen website item **[Windows]** (needs Chrome or Edge installed; public screen only).

### Media (images, video, audio, backgrounds)

- Audio and video playback with VLC Media Player: repeat one/list, random, multi-screen video, margin and fill/extend/centre scaling, fade in/out, skip 10/30 s, start at an exact time, elapsed/remaining timer, rotated-video support, alert text over playing videos, logo in front of video. YouTube links cannot be played (per the FAQ, because of YouTube policy).
- Media libraries (audio, video, images, files) with subfolders, shortcut folders, drag and drop, search in subfolders, thumbnails, tags, middle-click preview, WEBP, animated GIF, very large and JPEG/CMYK images.
- Image slideshow from a subfolder; create a video from a sequence of images; per-screen images for different resolutions; brightness/contrast/hue adjustments, image zoom, blur on aspect-ratio mismatch; image transparency.
- Built-in editor: audio trim; video trim, resolution/bitrate change, audio extraction; image crop and resize. Background videos can be limited in resolution/bitrate. FAQ: 1920x1080 above 5000 kbps bitrate can overload a PC; test around 1920x1080 and 4000; the bundled VLC does not support H.265.
- Rename library files inside the program and references update.
- Theme backgrounds: solid, image, video, transparent; per-paragraph backgrounds; Hue control; wallpaper per service/event/screen; clock on wallpaper; video wallpaper; Worshipwide packs **[Worshipwide]**; backgrounds automated by rules (e.g. text contains "fire").
- Streaming item (shortcut to a platform), URL items opening a full-screen browser **[Windows]**.

### Live input (cameras, NDI, capture)

- Webcam via VLC (3-dot menu) and IP camera by pasting a stream URL; the FAQ warns of delay and recommends OBS Studio for the camera with Holyrics supplying text.
- **NDI output, text layer only (not videos)** (since 2.29.0); NDI settings list/get/set are exposed in the API Server.
- No capture-card or SDI features are described in the sources read.

### Text styling and themes/templates

- Themes (font, size, colour, outline, glow, shadow, bold, italic, margins, vertical/horizontal alignment, line and character spacing, per-line background and outline, uppercase, automatic wrapping, small caps proportion).
- Textures for font colour or background: solid, gradient (2+ colours, horizontal or vertical), image, transparent text.
- Theme tags and per-feature filters; theme per song, per slide, per paragraph; change theme or background during a show; export/import themes in batch; image from a theme and typed text.
- Styled text tags and Styled Models (CSS-like templates); advanced editor saved styles; system variables (`@hora_minuto`, date, JavaScript results via `@js{abc}`).
- Theme edits are separate from content: every content type uses a user-made Theme rather than per-slide formatting.

### Transitions and animations

- Slide transition effects (many options; default only on the public screen; extra screens in File > Settings > Advanced); per-item-type or per-slide transitions; fade merging; fade in/out when starting/ending a presentation; FPS setting; separate fade-in/out per presentation type; option to disable the effect between identical slides; smooth transition for video backgrounds.

### Audience output and multiple screens

- Public screen plus extra screens (return/stage, HTML outputs); per-screen display settings (margins, slide counter, description, title, copyright, Bible version, translation, alert, wallpaper, images); save and load display presets; hide presentation types per output; mouse pointer hidden by default.
- Simulate Projection: up to 3 virtual screens for rehearsal without hardware; Multiview window to preview several screens.
- Screen mapping with Vertex Mapper (2.29.0); position fine-tuning; panoramic projection supported through third-party edge blending (the program has no edge-blending itself); logo layer; freeze screen; F8 background, F9 blank/logo, F10 black screen.
- Video background can play on a second screen (extra screen set in Advanced settings).

### Stage/confidence display

- Stage View for return monitors with its own theme, layout, uppercase option, next-slide preview, slide counter, current vs other slides styled differently, "display all slides" (limited), next image for image lists and ppt/pptx, start of the next verse, comments, chords, countdown and alerts.
- Output as a physical monitor or as an HTML page over HTTP to browsers (e.g. a laptop or smart TV on the same network, link ending in `text` recommended).
- FAQ hardware notes: a separate stage monitor needs 3 outputs on a PC (2 on a notebook); USB-to-VGA/HDMI adapters can work but may overload the CPU.

### Remote control and mobile apps

- Holyrics mobile app (Android and iOS) controls the PC program over Wi-Fi: playlist of all songs with search, lyrics, notes and history; start presentations; selected playlist; Songs Played report; Schedule; Worship and Events; Members; Bible remote control (book/chapter chooser, history); "Get Stream" (mirror the slide playing on the PC, or receive a song from another phone); update phone data from the computer or over the internet; send files from phone to PC (Android); lyrics editing and internet search (iOS 1.0.0); dark theme; passwordless access; languages including Spanish, French, Russian, Ukrainian. Chat between PC and phone.
- Phone connects via QR code on the same Wi-Fi; the FAQ lists fixes for router "client isolation", firewall and antivirus exceptions; iOS can set the computer IP manually.
- The mobile app costs US$ 0.99 on iOS (one-time); the Android listing on third-party sites says free.
- Holyrics Plan apps are counted in the Plan limits (up to 30 or 100 apps connected).
- Web remote: the plugin HTTP server and the API Server (below) allow browser or third-party control.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)

- Holyrics Plugin: a built-in HTTP server giving links for browsers and streaming software; white is treated as transparent in HTML streaming, so OBS Chroma Key is not needed (2.4.1). OBS Studio uses the links as Browser Sources. The program does not stream by itself.
- NDI text-layer output (2.29.0, NDI is a Vizrt NDI AB trademark).
- API items can send OBS Studio WebSocket requests (change scene with transition) when an item is shown or removed, including Bible verses.
- The OBS forum lists a third-party plugin, Holyrics Finder 1.1.0 (Windows, OBS 32.0.0 or later), that rescans the network for the Holyrics plugin and updates browser-source URLs when the PC's IP changes.
- Custom CSS templates for the plugin are published in the official `HolyricsPlugin` GitHub repository.
- No SDI/hardware key/fill output is described in the sources read.

### Timers and messages

- Communication Panel (for the stage view): full-screen text, alert at top or bottom, clock, countdown and stopwatch/timer, remaining time of playing media, attention-call button, stored messages, countdown colours near end/negative, "attention color", an image shown from the communication panel.
- Countdown (Tools) with start time, custom text, multi-text by remaining time, automatic action at the end, favorites; public countdown font customisation.
- Alerts (top/bottom, scrolling, per-screen, height/colour/font).
- Custom Message with templates and placeholders (e.g. `{nome}`, `{local}`), history, to public or stage screen; internet delivery and Telegram access **[Plan]**.
- Chat inside the program, file transfer, optional sync with a Telegram group **[Plan]**.
- Telegram audience participation: Questions, Polls, Draw Lots through a chatbot (default `@HolyricsBot`; a custom bot name/photo **[Plan]**); short link and QR code; files sent to a custom bot appear in a window (20 MB direct-upload limit; Google Drive link for larger).

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)

- Planning Center Online: download a plan and files; multiple attachments; ServiceType by folder; JavaScript can mediate the import.
- Volunteer apps asaph, LouveApp and Voluts: download a service order (File > Open) **[Plan]**.
- Worshipwide (subscription) integration in the theme background window **[Worshipwide]**.
- API Action items: HTTP (URL receivers with GET/POST and headers), MIDI, OBS Studio WebSocket, JavaScript, and "Holyrics Action" receivers; used with OBS, lighting consoles and PTZ cameras (examples on the site).
- Triggers (events such as a lyric shown, a media played, a webcam change, a PowerPoint slide change, chat message, program start/end, theme tag, background tag, song group, Bible version change, drawn item, alert) and Rules (conditional execution, times).
- JavaScript (ECMA-262 Edition 5.1 with arrow-function conversion): Include library, Startup/shutdown scripts, Script items, Modules, Context Actions, JSCommunity repository, JS Monitor, development mode with an external IDE.
- API Server (File > Settings > API Server), over the LAN and, with a Plan, the internet.
- Stream Deck, DMX, CCLI SongSelect: not mentioned in the sources read (generic HTTP/MIDI API items would be the stated route for external hardware).
- Hotkeys editable (Help menu).

### Cloud, sync and collaboration

- Google Drive cloud sync (Share menu): syncs all data and media except local settings; first connected computer uploads, later computers have local data erased and download the cloud copy (no merge); hidden app folder on Drive; login code for a second device without sharing the Google credentials; "Connected devices" view and remote disconnect; permission management per device **[Plan]**; conflict-resolution dialog (2.30.0); log file `logs/google_drive_sync_holyrics_files.txt`.
- Google Drive backup (one computer per Google user) and local backup/restore (`.hbac` files); runtime environments for deciding which computer runs triggers.
- Online sharing of song lists, playlists, schedule and history for the mobile app **[Plan]**; Basic-tier Plan data sync in real time (lyrics, playlist, services, events).
- Cloud data stays with Google Drive; the terms say third parties such as Google Drive are used for online sync and backup.

### Import/export and backup

- Backup/export/import (Tools menu) and manual backup by copying the `C:/Holyrics` folder; `.hbac` backup files may need WinRAR or 7-Zip to import (2.5.2 note).
- Export reports and schedules to `.xlsx`; export/import themes in batch; save a song presentation or verse list as video/image in a chosen resolution/format; save playlists to a file.
- Portable use: copy the install folder to a USB drive and run `Holyrics.exe`; it uses the data subfolder where it runs from.

### App, settings and languages

- Light and dark modes; layout options for the main window; editable hotkeys; settings search box; position/size of main and Bible windows saved; multiple languages for the interface (27 listed on the site; since 2.28.0 some are AI-translated); non-Latin alphabet support option.
- Updates: on start with internet, a message offers an automatic update; data is kept.
- System requirements from the FAQ: 2.5 GHz processor, 4 GB RAM, any video card; an SSD is a "big improvement".
- Windows 64-bit (203 MB download, recommended), Windows 32-bit (201 MB), Linux 64-bit (250 MB), macOS (176 MB, needs Java 8 installed, or 196 MB with Java included). The download page claims "2.000.000+ downloads". Third-party listings name Windows 7/8.1/10/11.
- Windows firewall, antivirus and administrator-rights notes appear in the FAQ.

### Licensing and pricing

- Desktop program: free to use; proprietary. The terms (last changed 20/09/2026) grant a non-exclusive, revocable licence; forbid using the program for purposes against Christian values, redistribution outside the official download page, source modification and reverse engineering; users under 13 may not use the services.
- Holyrics Plan (monthly, US$, from the plan page; no annual price or trial shown):
  - **Basic US$ 2/month**: online sharing for the mobile app, Telegram poll/questions/draw, custom chatbot, Telegram chat sync, Custom Message over the internet, volunteer-app integration, cloud-sync permission management, AI translation; up to 3 computers and 30 Plan apps.
  - **Advanced US$ 3/month**: Basic plus Online API (HTTP requests from other networks); up to 10 computers and 100 Plan apps.
  - **Advanced + Worshipwide US$ 7/month**: Advanced plus the full Worshipwide gallery and new packs; no limit listed.
- iOS remote app: US$ 0.99 (one-time).
- Subscriptions are managed at `account.holyrics.com.br`.

## Tech stack

### Confirmed

- **Java application.** Evidence: the macOS install page says to extract `Holyrics.zip` and open `Holyrics.jar`, install Java 8, and gives Java 8 cleanup commands; the download page says "Java 9 does not work" and offers a Mac build with Java included; FAQ items refer to a bundled JRE folder (`C:\Holyrics\Holyrics\jre\lib\fonts`, `/opt/Holyrics/Holyrics/jre/lib/security/cacerts`); a Linux error cited is `javax.net.ssl.SSLHandshakeException`; the changelog (2.17.0) cites `com.sun.media.jfxmedia.MediaException: Could not create player`, a JavaFX media class (so at least some past versions used JavaFX media); the translations repository `holyrics/i18n` ships `.properties` bundles (`app/es.properties`, etc.); the JSLib docs describe returned objects as Java 8 `ArrayList` etc.
- **Embedded JavaScript.** The jslib README says scripts use ECMA-262 Edition 5.1, with arrow functions converted to anonymous functions in real time (since 2.23.0), a `h` / `jslib` global object and `h.j.list()` style helpers that create Java collections. JSLib classes include `Stream`, `Optional`, `WebSocketClient`, `TCPClient`, `FileUtils`, `ImageUtils`, `MidiSequence`, `ByteBufferReader`, `DBUtils`, `ChordUtils`, `Process`.
- **Video and audio playback: VLC.** The site and FAQ state it is built on VLC Media Player; the bundled VLC is updatable from the player's 3-dot menu > About; the bundled VLC does not support H.265 (FAQ 6); VLC extraction on Linux is mentioned in the changelog (2.13.0); VLC context-menu and rotation fixes are in the changelog.
- **Output windows and HTML output.** Physical screens plus HTML outputs ("HTML 1/2/3", the plugin) served by a built-in HTTP server; browsers and OBS use the links. The custom CSS templates for the plugin are in `HolyricsPlugin` (CSS).
- **Remote protocol.** The mobile app talks to the PC over the local network (QR code, `PING` item, Wi-Fi); the API Server documentation shows `POST http://[IP]:[PORT]/api/{action}?token=...` with `Content-Type: application/json`, a hashed alternative (`dtoken = sha256(nonce:rid:token:data)` with `sid`, `rid` and an `Auth` action), tokens with per-token permissions, ETag support since 2.25.0, and an internet relay at `https://api.holyrics.com.br/send/{action}` and `/request/{action}` with `api_key` and `token` headers. 231 action headings are listed (some are aliases of the same action) (songs, texts, media, playlists, Bible, communication panel, display settings, NDI settings, triggers, cloud sync status, quiz, etc.), each tagged with the version it appeared in.
- **Cloud backend.** Google Drive (hidden application folder) for sync and backup; the vendor's own servers at `holyrics.com.br` / `holyrics.com` / `api.holyrics.com.br` for lyrics web search, online sharing, account, Plan and the API relay; Telegram Bot API for polls/questions/draw/chat/custom messages (BotFather token); Google Drive login code flow.
- **Packaging.** Platform-specific downloads: Windows 64-bit 203 MB, 32-bit 201 MB, Linux 64-bit 250 MB, Mac 176 MB (system Java) or 196 MB (bundled Java); default install folder `C:\Holyrics`, `/opt/Holyrics` on Linux; program updates itself on start when online; portable use by copying the folder.
- **Native components.** FAQ 42 cites `LoadLibrary failed with error 126` from generic AMD drivers, indicating native library loading (VLC and/or graphics). The Windows-only features (PowerPoint control, full-screen website through Chrome/Edge) rely on Windows components.
- **Hardware requirements.** 2.5 GHz CPU, 4 GB RAM, any GPU; a 64-bit build is recommended for background video stability.
- **NDI.** Output of the text layer (2.29.0); NDI settings appear in the API; Vertex Mapper for screen mapping with a bundled free licence.
- **Mobile apps.** Android package `com.limagiran.holyrics` (third-party listings: Android 5.0+, ~8.8 to 20.6 MB XAPK depending on source); iOS app id 1451668865, 36.5 MB, iOS 11.0+, also runs on Apple Silicon Macs (macOS 11.0+) and Vision, category Utilities. Privacy labels declare usage data and device ID for analytics.
- **Data storage.** User data is kept in the program folder (portable); a `*.dll` database file is mentioned in the 2.0.0 fixes ("The *.dll database file created temporary files that were never deleted"); the JSLib has a `DBUtils` class. The site does not name the database engine.
- **Public repositories** (GitHub account `holyrics`, created 2018): `API-Server` (docs, last push 2026-09-15), `jslib` (docs in English/Portuguese, 2026-09-15), `JSCommunity` (JavaScript, 17 stars, 2026-09-15), `Scripts` (2026-10-22), `i18n` (translations, 2026-10-30), `HolyricsPlugin` (CSS templates, 2024-09-07). The application's own source code is not public.

### Inferred

- The UI toolkit is most likely Java Swing or JavaFX (the Java requirement, JavaFX media errors, the "jre/lib/fonts" fonts and a "LoadLibrary" native error), but the sources do not name it.
- The ES 5.1 scripting is consistent with Java 8's built-in Nashorn engine (ECMA 5.1, and the arrow-function pre-processor is needed because Nashorn on Java 8 lacks ES6). The site never names the engine.
- Video backgrounds on the public screen are probably rendered through VLC's player surfaces plus a theme compositor, since themes combine text over video and "video themes" are limited to the public screen by default for performance; the notes do not describe the compositor.
- The HTTP server for plugin/stage/API output is likely an embedded Java HTTP server; the JSLib `WebSocketClient`, `TCPClient` suggest in-process networking libraries.
- Data likely lives in local files under the install folder (backup is "copy the folder", sync copies files to a Drive folder, `.hbac` is an archive); no external database server is needed.
- The Google Drive sync, Plan and API relay imply an account system and web service at `holyrics.com.br`/`account.holyrics.com.br`; its stack is not published.
- A Windows installer that creates `C:\Holyrics` and a zip distribution for Mac (with an optional Java-bundled variant) suggests a packaging process built around a bundled JRE; the exact installer tool is unknown.
- iOS and Android apps are probably native or cross-platform apps developed by the same author; the Android package name `com.limagiran.holyrics` matches the author's handle, the framework is not stated.

## Sources

- https://holyrics.com.br
- https://holyrics.com.br/software.html
- https://holyrics.com.br/app.html
- https://holyrics.com.br/download.html
- https://holyrics.com.br/about.html
- https://holyrics.com.br/holyrics_plan.html
- https://holyrics.com.br/changelog
- https://holyrics.com.br/terms
- https://holyrics.com.br/tutorial.html
- https://holyrics.com.br/tips/features.html
- https://holyrics.com.br/tips/faq.html
- https://holyrics.com.br/tips/cloud_sync.html
- https://holyrics.com.br/tips/midi.html
- https://holyrics.com.br/tips/panoramic-projection.html
- https://holyrics.com.br/tips/api_item.html
- https://holyrics.com.br/tips/holyrics_script.html
- https://holyrics.com.br/tips/runtime_environment.html
- https://holyrics.com.br/tips/custom_bot.html
- https://holyrics.com.br/tips/fullscreen_website.html
- https://holyrics.com.br/tips/bpm_sync.html
- https://holyrics.com.br/tips/multiple_languages.html
- https://holyrics.com.br/tips/websearch.html
- https://holyrics.com.br/tips/setup-tutorial.html
- https://www.holyrics.com.br/go.php?action=api_server_doc&lang=en (redirects to the API-Server README)
- https://github.com/holyrics/API-Server (README-en.md)
- https://github.com/holyrics/jslib (README-en.md, doc/en/JavaUtils.md)
- https://github.com/holyrics/JSCommunity
- https://github.com/holyrics/Scripts
- https://github.com/holyrics/i18n
- https://github.com/holyrics/HolyricsPlugin
- https://apps.apple.com/us/app/holyrics/id1451668865
- https://apkpure.com/holyrics/com.limagiran.holyrics
- https://holyrics.en.uptodown.com/android
- https://softdeluxe.com/Holyrics-4380875/
- https://obsproject.com/forum/resources/holyrics-finder.2325/

Not retrieved: the Google Play listing (rendered empty), account.holyrics.com.br (subscription portal), and any Reddit or forum threads (a search found none). No Worshipwide pricing or product page could be found, so its details come only from the Holyrics Plan page and the 2.27.0 changelog entry.
