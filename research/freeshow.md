# FreeShow

FreeShow is a free, open-source desktop presentation and worship-projection application for displaying song lyrics, scripture, slides, media, and live video feeds on projection screens, stage monitors, and livestreams. It was created by Kristoffer Vassbø (`vassbo`), a developer based in Norway, and is published and maintained under ChurchApps (the volunteer-driven software initiative of Live Church Solutions, a US 501(c)(3) nonprofit organization). Distributed under the GNU General Public License v3.0 (GPL-3.0) with no paid tiers, subscriptions, watermarks, or feature paywalls, FreeShow is funded through voluntary donations and GitHub Sponsors. It runs on Windows (x64), macOS (x64 and arm64), and Linux (x64 and arm64), complemented by built-in browser-based remote interfaces and the native FreeShow Remote mobile/TV companion app (MIT-licensed, iOS, iPadOS, Android, Android TV, Fire TV). Development began in August 2021, the first public pre-release (`v0.0.1`) shipped on 2022-02-23, and as of 2026-12-02 the latest stable release is **v1.6.7** (2026-10-21) alongside active beta **v1.6.8-beta.7** (2026-12-01). Researched on 2026-12-02 from the official website (`freeshow.app`), the `ChurchApps/FreeShow`, `ChurchApps/FreeShowWeb`, and `ChurchApps/FreeShowRemote` GitHub repositories (source tree, package manifests, build configs, and all 189 GitHub Releases), Snapcraft/store listings, and public community threads.

## Development history

| When | Version | What landed |
| --- | --- | --- |
| 2021-08 | Repository created | `ChurchApps/FreeShow` GitHub repository created (2021-08-06) to build an open-source Electron + Svelte presenter. |
| 2022-02 – 2022-03 | `v0.0.1` – `v0.0.6` | Initial public pre-releases (first on 2022-02-23). Core slide/project workspace, countdowns, overlays, lyrics mode, presentation controller, slide transitions, clear actions, metadata display, SVG icons, stage displays, and PDF/TXT export. |
| 2022-03 – 2022-04 | `v0.1.0` – `v0.2.3` | Exited pre-release (`v0.1.0`, 2022-03-30). Copy/paste, camera improvements, PowerPoint (text) and PDF (image) import, templates, calendar, Vimeo player, update checker, manual output bounds/resolution, and importers for EasyWorship, VideoPsalm, ProPresenter, OpenLP, OpenSong, and `.show` files. |
| 2022-05 – 2022-07 | `v0.3.0` – `v0.4.1` | Rich text formatting, configurable server ports, background transitions, media filters, slide notes, custom XML Bible import, API.Bible integration, scripture templates and quick search, repeating calendar events, and stage slide auto-sizing. |
| 2022-08 – 2022-09 | `v0.5.0` – `v0.5.6` | Audio playback with volume slider and stereo analyser, 7 transition easings, draw/paint-on-output tool, multiple simultaneous outputs, system fonts, per-output line limits and style template overrides, global timers, locked overlays, media/mirror items, analog/digital clocks, project `.project` export/import, and unified `Documents/FreeShow` data folder. |
| 2022-11 – 2022-12 | `v0.6.0` – `v0.6.2` | Project sections, plain-text slide editor ("Text edit"), ghost backgrounds across subsequent slides, dynamic stage sizing, and stage fullscreen controls. |
| 2023-01 – 2023-03 | `v0.6.3` – `v0.7.2` | History menu with save rollback, MIDI I/O and MIDI input actions, basic chord support, presentation controller focus circle, Pixabay media search, `.ics` calendar import, SongSelect text import, web lyrics search, and multi-translation scripture collections. |
| 2023-04 – 2023-06 | `v0.8.0` – `v0.9.1` | Global group keyboard shortcuts, "next slide after media finished" action, history rewrite, Google Drive sync (service-account based), show messages, raw CSS text editing, list items, slide filters, timer overflow, video playback speed, output styles, alpha-key fill output, screen recording, output cropping, ProPresenter 7 (`.pro` protobuf) import, per-output item binding, EXIF metadata, video markers, audio visualizers, text scrolling, and item 3D tilt/perspective. |
| 2023-07 – 2023-11 | `v0.9.2` – `v0.9.9` | Rebranded logo/colors, find and replace, dynamic calendar event items, connection QR codes, multi-output preview, restore after clear all, audio gain, custom SVG icons, camera items, item animations, timed item show/hide, custom variables, backup/restore, NDI output (Windows/macOS, `v0.9.5`), website items, OpenLP SQLite import, audio fade-out, `.onsong` import, Lessons.church import, stage display as native output window, custom HTTP triggers, `.docx` Word import, and red-letter Jesus words highlighting in scripture. |
| 2023-11 – 2023-12 | `v1.0.0` – `v1.1.0` | **v1.0.0** (2023-11-29): video start/end trim points, full-text scripture content search, variables in stage display, custom user-data directory, Windows code signing, and auto-updates. **v1.1.0**: HTTP audio streams, custom color presets, global word capitalizer, screen identification overlay, and macOS app notarization. |
| 2024-01 – 2024-03 | `v1.1.1` – `v1.1.5` | NDI on Linux and Linux arm64 builds (`v1.1.1`), per-slide templates, item filters, dynamic text values (`{...}`), per-output slide binding, recommended media in show tools, WebSocket/REST API and Bitfocus Companion integration (`v1.1.5`), and stage video-time items. |
| 2024-05 – 2024-06 | `v1.1.6` – `v1.1.9` | Local chord transposition on stage screens, stage layout selection via URL query, audio playlists, action triggers, macOS arm64 + arm64 NDI support (`v1.1.7`), metronome, live captions, audio crossfade, Hymnary lyrics search, SoftProjector import, and theme/template export/import. Formal beta pre-release channel resumed starting with `v1.1.8` (2024-06-27). |
| 2024-07 – 2024-08 | `v1.2.1` – `v1.2.6` | Slide progress tracker item, multi-textbox plain-text edit, SongBeamer import, removal of legacy preview capture for performance (`v1.2.1`). `v1.2.4` (2024-08-09) marked the final build supporting Windows 7/8 and macOS 10.13–10.14. `v1.2.6` added advanced transitions and native PDF rendering. |
| 2024-09 – 2024-10 | `v1.2.7` – `v1.3.0` | Integrated PowerPoint/Keynote external presentation controller, auto show translation (240+ languages), Quick Search, quick-start guide, slide step recorder and music sync, "Wait" action, duplicate/empty show remover, RemoteShow tablet mode, automatic backups, song usage logging (`v1.2.9`), per-slide shortcuts, and Quelea/Easyslides importers. |
| 2024-11 – 2024-12 | `v1.3.1` – `v1.3.3` | Show category actions, project section navigation actions, project templates, RemoteShow inline group/text editing, visual output-option preview, template max-lines setting, and API slide thumbnail endpoint. |
| 2025-01 – 2025-03 | `v1.3.4` – `v1.3.9` | Auto-detect Bible import format, lower-third templates, weekly auto-backup enabled by default, **Planning Center** service sync (`v1.3.6`), media blur fill, locked output window bounds, action tag navigation, new Windows Azure code signing (`v1.3.8`), NDI audio output, and OutputShow audio streaming (`v1.3.9`). |
| 2025-04 – 2025-05 | `v1.4.0` – `v1.4.4` | New PDF renderer (`pdfjs-dist`), updated stage editor, spellcheck autocorrect, random-number variables, audio sound-effects board, interactive textbox press/release actions (`v1.4.0`), item display conditions, audio metadata dynamic values, `NowPlaying.txt`/`NowPlayingCover.png` generation, ChurchApps/Chums sync (`v1.4.1`), Quick Search (`Ctrl/Cmd+G`) navigation, gradient color picker, auto-break long lines, image cropping, and custom show action button. |
| 2025-06 – 2025-08 | `v1.4.5` – `v1.4.9` | Visual Effects layer, text gradients, Linux RPM packages (`v1.4.5`), media folders in projects, line-by-line and click-reveal item actions, weather forecast item, RSS feed input, MIDI Control Change (CC) I/O (`v1.4.6`), multi-user **Profiles** with granular access permissions (`v1.4.8`), upgraded UI, output state indicators, and NDI 6.2.1 + HX input (`v1.4.9`, last release supporting macOS 10.15 Catalina). |
| 2025-09 – 2025-12 | `v1.5.0` – `v1.5.5` | UI refinements, Focus Mode enhancements, black-output-keep-preview option, PDF next-slide timers, backup deletion UI, dynamic-value-driven scripture template overhaul (`v1.5.5`), and online media download progress indicator. Companion `ChurchApps/FreeShowRemote` React Native/Expo repository launched in October 2025. |
| 2026-01 – 2026-03 | `v1.5.6` – `v1.5.9` | Rebuilt ChurchApps **Cloud Sync** (`v1.5.6`), outset text outlines, Verse of the Day, **Timeline & Timecode** (LTC/MTC, `v1.5.7`), overlay actions, locked slide groups, NDI 6.3.1, PDF auto-convert to images, and Planning Center chord chart import (`v1.5.9`). |
| 2026-04 – 2026-06 | `v1.6.0` – `v1.6.3` | **Blackmagic Design** (DeckLink/UltraStudio) SDI I/O (`v1.6.0`), Slide Timeline, continuous scrolling text, **WebRTC (WHIP) streaming**, **Icecast** Opus audio streaming, StageShow Text-to-Speech (`v1.6.1`), **Audience Interactions** (Firebase-backed polls/quizzes) and Remote Clicker (`v1.6.2`), and **Tables & Charts** items (`v1.6.3`). |
| 2026-07 – 2026-10 | `v1.6.4` – `v1.6.7` | Built-in **RTMP streaming** via FFmpeg with hardware encoders and multi-destination relay (`v1.6.4`), media blend modes, **Audio Routing** matrix with stackable audio effects and Mesh Gradient Effects (`v1.6.5`), **Smart Mode** opt-in voice-to-scripture via local Nemotron/sherpa-onnx STT + optional LLM, **Open Media Transport (OMT)** support, **Audio Sidechaining**, and **Scenes** (`v1.6.6`). `v1.6.7` (2026-10-21; final release for macOS 11–12) refined cross-slide item transitions and cloud sync fixes. |
| 2026-10 – 2026-12 | `v1.6.8-beta.1` – `beta.7` | Electron 45 (Chromium 156) upgrade, GPU/OSR capture optimizations (`osr-capture`), multi-output simultaneous recording, **HID device** action triggers (`beta.5`), global websites, individual multi-channel audio routing, live stream FPS/bitrate stats & dynamic values (`beta.6`), and de-esser audio effect (`beta.7`, 2026-12-01). |

### Patterns

- **Release cadence and volume:** Across 2022–2026, FreeShow shipped **189 GitHub releases** (97 stable, 92 pre-releases) totaling over **5.07 million asset downloads** (with `v1.6.7` alone accounting for >64,000 Windows `.exe` downloads and >11,700 macOS `.dmg` downloads). Stable releases land every 2–6 weeks (12–24 stable releases per year).
- **Beta channel:** After initial `v0.0.x` pre-releases in early 2022 and stable-only releases through 2023, a structured beta pre-release cadence (`-beta.N`) began in mid-2024 (19 pre-releases in 2024, 31 in 2025, 36 in 2026). Major features ship through 2–7 weekly betas before promotion to stable.
- **Development leadership:** GitHub commit history shows `vassbo` (Kristoffer Vassbø) as the primary author (564+ commits in the main branch history, with `jzongker` of ChurchApps at 22 commits and smaller community contributions). FreeShow Remote (`ChurchApps/FreeShowRemote`) is authored by Gladson Sam under ChurchApps.
- **Direction of development:** FreeShow evolved rapidly from a lightweight lyric/slide projector (2022) into a full broadcast and live-production suite (2025–2026), adding native SDI (Blackmagic), IP video (NDI and OMT), direct RTMP/WebRTC/Icecast streaming, multi-channel audio routing/DSP/sidechaining, LTC/MTC timecode timelines, audience polling, and local on-device speech-to-text scripture detection.
- **Recurring engineering themes:** Frequent fixes target offscreen rendering (OSR) capture stability and GPU/hardware-acceleration edge cases, video/timer memory leaks, Electron/Chromium major upgrades (requiring periodic OS support cutoffs: Win 7/8 & macOS 10.13–10.14 dropped after `v1.2.4`; macOS 10.15 after `v1.4.9`; macOS 11–12 after `v1.6.7`), cloud-sync conflict/merge edge cases, and PCO/PowerPoint/ProPresenter import quirks.
- **Ownership, licensing, and friction points:** FreeShow has had no ownership changes, licensing pivots, or monetization controversies—it has remained GPL-3.0 and free since launch. Notable practical friction points documented in official FAQs, GitHub issues, and Reddit (`r/freeshowapp`, `r/churchtech`) include: (1) inability to add direct CCLI SongSelect API import or automated CCLI reporting because CCLI discontinued public API access and restricts partnerships to fee-paying commercial apps; (2) occasional Windows antivirus false positives triggered by the external PowerPoint controller spawning a system shell (GitHub issue `#865`); (3) cloud sync conflicts or missing media paths when syncing via ChurchApps/B1.Church without a separate media folder sync tool; and (4) frame drops or high CPU load on lower-end hardware when screen-capture features (NDI, OutputShow, stage "Current output" mirror) are active.

## Features (current version)

All features below are included at **$0 / GPL-3.0** (FreeShow has no Pro or paid tier). Third-party external services (Planning Center, AmazingLife/APlay, Canva, commercial LLM APIs) require separate external accounts/keys. Coverage reflects **v1.6.7** stable and **v1.6.8-beta.7** where noted.

### Service planning / playlist
- **Projects and nested folders:** Organize service playlists ("Projects") inside arbitrarily nested folders in the left panel; sort by date or name; duplicate projects/folders; auto-name new projects using localized upcoming weekday dates.
- **Project item types:** Shows, images, videos, audio files, online player videos (YouTube/Vimeo), PDFs, PowerPoint/Keynote files, cameras, screens, NDI feeds, overlays, visual effects, media folders, show placeholders, and color-coded **Sections** (dividers with optional notes and automated section actions triggered upon advancing).
- **Project templates:** Save any project structure as a reusable template, including show placeholders that can auto-duplicate when instantiated.
- **Focus Mode (`Ctrl/Cmd+Shift+F`):** Streamlined sequential service view that advances through project items and slides with single next/previous inputs and marks items as played.
- **Calendar & scheduling:** Built-in calendar supporting custom calendars, recurring events, `.ics` import, merging selected events into auto-timed announcement shows, and scheduled future actions (with a 1-minute advance warning notification while the app is open).

### Songs and lyrics
- **Shows, groups, and arrangements:** Slides belong to reusable **Groups** (default global groups: `Verse` [`V`], `Chorus` [`C`], `Bridge` [`B`], `Intro`, `Outro`, `Pre-Chorus`, `Tag`, `Break`, plus custom global groups and hidden `.`/`None` groups). Editing a group updates all instances; a single show supports multiple **Arrangements** (layouts) reusing the same slide pool.
- **Show views (`Ctrl/Cmd+Shift+V`):** Grid view, Simple view (hides icons/labels/disabled slides), List view (inline typo editing), and Lyrics view (unformatted text).
- **Text Editor & Quick Lyrics:** Plain-text slide editing using blank lines between slides, `[Group name]` labels, `[#1]`/`[#2]` multi-textbox markers, `[#3:en]` language tags, and `[_VB]` virtual line breaks (rendered as breaks on primary screens but skipped on lower-third/2-line stream styles). Supports `Alt+Enter` slide splitting, undo/redo, find & replace, spellcheck autocorrect, global word capitalization, auto-breaking long lines, and non-breaking hyphens (`v1.6.8-beta.6`).
- **Web lyrics search:** Built-in parallel lyrics lookup across **Genius**, **Ultimate Guitar**, **Letras**, and **Hymnary**.
- **Built-in translation:** One-click automatic song translation supporting over 240 languages, stored as secondary language textboxes/templates for bilingual display.
- **Metadata & CCLI tracking:** Per-show metadata fields (`number`, `title`, `artist`, `author`, `composer`, `publisher`, `copyright`, `CCLI`, `year`, `key`) displayable via customizable metadata templates on configurable slides. Optional **Log Song Usage to a File** writes timestamped JSON usage logs to `Exports/Usage` for manual CCLI reporting, toggleable via actions or API (e.g., off during rehearsal).
- **Library maintenance:** Show categories (including Archivable categories hidden from `All`/search), tags, locked shows/slide groups, and a built-in duplicate/empty show remover.

### Chords and music
- **Chord editor:** Click-to-place chords directly on lyric characters (middle-click to remove) or parse chord lines in Quick Text; imports chords from ChordPro, OnSong, VideoPsalm, and Planning Center chord charts.
- **Chord display:** Configurable chord color, relative font size, vertical offset, and left-alignment; independently toggleable on main audience outputs and stage displays.
- **Dual transposition:** Global show-level semitone transposition (and API actions `transpose_show_up`/`transpose_show_down`) plus independent local per-device transposition on browser-based StageShow displays (persisted in browser cache).
- **Metronome:** Integrated audio/visual metronome (wood and metal beat sounds, configurable BPM/time signature, auto-BPM from song metadata, draggable onto slides as an action, and visual `MetronomeVisualizer` item for stage displays).

### Bible / Scripture
- **Online & offline Bibles:** Direct access to **200+ (230+) Bible versions** via **API.Bible** (bundled defaults: KJV, ASV, WEB; custom API.Bible key supported in `v1.6.8-beta.5`), plus unlimited offline local Bibles stored in FreeShow's `.fsb` format.
- **Local Bible import:** Auto-detects and imports **Zefania XML**, **OSIS XML**, **Beblia XML**, **OpenSong XML**, JSON Bibles, and FreeShow `.fsb` files.
- **Fast search & navigation:** Reference autocomplete (`John 1:1-4`, `Genesis 1:1-2+5`), full-text scripture content search, keyboard verse navigation (`Ctrl/Cmd+Arrow`), multi-verse selection, double-click/Enter instant projection, and API/action next/previous verse controls.
- **Scripture Collections:** Combine multiple translations into a single Collection to project parallel multilingual/multi-version verses simultaneously, with per-collection templates and verse offsets.
- **Formatting & templates:** Dynamic-value scripture templates (`{scripture_text}`, `{scripture_reference}`, `{scripture_name}`, `{scripture2_reference}`), customizable verse-number styling, red-letter Jesus words highlighting, auto-splitting long verses, max-verses-per-slide pagination, Verse of the Day, and drag-and-drop into projects or shows.

### Slides and presentations (PowerPoint / PDF / Keynote)
- **Native PDF support:** Built-in PDF rendering powered by `pdfjs-dist` with high-resolution page-to-image conversion, next-slide timers on PDFs, and RemoteShow PDF previews.
- **PowerPoint import:** Imports `.ppt`/`.pptx` text, shapes, and text shadows natively into FreeShow shows (`pptToShow`), or converts `.ppt`/`.pptx` to styled PDF/images via locally installed **LibreOffice** (`soffice`) or **Microsoft PowerPoint** (`pptToPdf`).
- **External presentation controller:** Drives installed **Microsoft PowerPoint** (Windows/macOS) and **Apple Keynote** (macOS) directly from FreeShow via the `slideshow` connector, automatically suspending FreeShow's always-on-top output window during external playback.
- **Canva designs:** Connects to a user's Canva account via personal OAuth2 credentials (`http://127.0.0.1:5520/auth/complete`) to browse folders and drag Canva designs directly into FreeShow as images/presentations.

### Media (images, video, audio, backgrounds)
- **Supported local formats:**
  - *Video (13 extensions):* `mp4`, `webm`, `ogv`, `mov`, `m4v`, `3gp`, `3g2`, `avi`, `mkv`, `flv`, `mpeg`, `mpg`, `wmv`.
  - *Image (12 extensions):* `jpg`, `jpeg`, `png`, `gif`, `bmp`, `svg`, `webp`, `tiff`, `tif`, `jfif`, `avif`, `heic`.
  - *Audio (12 extensions):* `mp3`, `wav`, `ogg`, `aac`, `m4a`, `flac`, `wma`, `opus`, `aiff`, `aif`, `weba`, `mid`.
- **Media management:** Watch arbitrary local folders, remember last opened subfolder, favourites, tags, EXIF JPEG metadata reading, thumbnail caching, and automatic missing-file relocation across registered media folders.
- **Background vs. foreground media:** Single video/image dragged onto a slide defaults to looping muted background (persisting as a "ghost background" across subsequent slides until replaced/cleared); foreground mode (`images` and videos) plays once without carrying over. Per-folder media type defaults supported.
- **Video playback controls:** Start/end trim points (`fromTime`/`toTime`), video markers, playback speed, looping, mute/volume, play/pause/seek, media fit modes (`contain`, `cover` with custom cover position, `fill`, blur-fill), image cropping, horizontal/vertical flipping, CSS filters, and blend modes (`v1.6.4`).
- **Online media:** Embedded **YouTube** and **Vimeo** playback (with offline media download option), plus built-in **Pixabay** and **Unsplash** stock image/video search.
- **Visual Effects layer:** Dedicated Effects layer featuring animated presets (including Mesh Gradients in `v1.6.5` and bundled overlays/sprites) with adjustable opacity.

### Live input (cameras, NDI, OMT, capture, Blackmagic)
- **Cameras & Screen capture:** Unified **Inputs** tab enumerating local webcams/capture devices (`MediaDevices`), desktop screens, and application windows; usable as slide backgrounds, `camera` slide items, or Scene backgrounds. Built-in screen recorder saves to `Documents/FreeShow/Recordings`.
- **Network video inputs:** Receives **NDI** (including NDI 6.3.1 & NDI HX) and **Open Media Transport (OMT)** streams directly as live media sources.
- **Blackmagic capture:** Receives live SDI/HDMI video from Blackmagic Design DeckLink and UltraStudio capture hardware via `macadam`.
- **Audio & web inputs:** Live microphones (custom channel counts), HTTP/MP3 internet radio audio streams, RSS feeds, and live **Website** items (local HTML or remote URLs, interactive in output, persistent across clears, global websites in `v1.6.8-beta.6`).

### Text styling and themes / templates
- **19 slide item types:** `text`, `media`, `camera`, `timer`, `clock`, `button` (click press/release actions), `events` (calendar), `weather` (lat/lon current or 4-day forecast using bundled weather icons), `variable`, `web`, `qr_code`, `icon` (built-in + custom SVG import with shadow/color), `slide_tracker` (number, progress bar, or group list), `visualizer` (audio spectrum), `captions`, `metronome`, `current_output`, `chart`, and `table`.
- **Typography & layout:** Bundled **CMG Sans** (Medium/Bold/Italic `.woff2`), full OS system fonts, custom local fonts and Google Fonts, solid & gradient text/background fills, outset text outlines, shadows, line spacing, per-line background opacity, 3D tilt/perspective, raw CSS editing, snapping guides, and math expressions inside numeric inputs.
- **Auto-sizing & scrolling:** `shrinkToFit` and `growToFit` auto-sizing with configurable max font size; continuous text scrolling (`left_right`, `right_left`, `top_bottom`, `bottom_top`) with adjustable speed and gap.
- **Templates & Style Overwrites:** Live-linked show templates and per-slide templates; custom first-slide templates; non-destructive **Style Overwrites** supporting plain text and regular expressions (e.g., `/\(.*?\)/`) to emphasize specific words or parentheticals.
- **Dynamic values & Conditions:** Curly-brace dynamic placeholders (dates, show/project/audio/stream metadata, variables, local `.txt` file content, fallback syntax `{key|fallback}`) and nested boolean **Item Conditions** (based on timer values, audio volume, slide text, etc.) controlling visibility.

### Transitions, animations, and timelines
- **Transitions:** `none`, `fade`, `blur`, `spin`, `scale`, and directional `slide` (`left_right`, `right_left`, `top_bottom`, `bottom_top`), paired with 7 easing curves (`linear`, `back`, `sine`, `circ`, `cubic`, `elastic`, `bounce`). Configurable globally (defaults: text fade 500 ms sine, media fade 800 ms sine), per slide, or per individual item. Matching items/textboxes across consecutive slides crossfade text in-place without re-fading the container (`v1.6.7`).
- **Item animations & reveals:** Keyframed item/text/background style animations (`change`, `set`, `wait`, repeat), timed show/hide delays, **Click reveal** (reveal item on next press), and **Line-by-line reveal**.
- **Show & Slide Timelines:** Visual timeline editor (`v1.5.7` / `v1.6.0`) to sequence slides, slide lines, audio tracks, videos, actions, and cubic-bezier style keyframes against wall-clock time or external timecode; includes step recording, loop mode, and adjustable playback speed.

### Audience output and multiple screens
- **Unlimited independent outputs:** Add as many output windows as hardware/network allows, each with a custom color label, target display/coordinates, forced resolution, optional bounds lock, screen-identification overlay, always-on-top toggle, invisible/offscreen mode, and optional taskbar visibility.
- **5-layer architecture:** Visual layers (**Background**, **Slide**, **Overlays**, plus **Effects**) and non-visual layers (**Audio**, **Slide timer**), each individually toggleable, clearable (`F1`–`F4`, `Esc` for Clear All), and restorable via **Restore Output**. Overlays can be placed above or below slide content and locked across clears/restarts.
- **Output Styles:** Per-output overrides for background color/image, aspect ratio (default `16:9` or auto-fit), visible layers, max lines per slide (e.g., 2-line lower thirds), virtual-break skipping, template override, media fit, and metadata display rules.
- **Output geometry & keying:** Edge cropping, **edge blending** (left/right/rotate/opacity/offset for multi-projector setups), alpha-key / fill output, black-out-while-keeping-preview mode, per-slide/per-item **Specific outputs** binding, and Output Lock (`Ctrl/Cmd+L`).
- **Multi-output preview:** View multiple active outputs simultaneously in the preview pane with state indicators and right-click quick edit.

### Stage / confidence display
- **Visual stage editor:** Unlimited custom stage layouts with drag/resize/arrow-key positioning, custom background color, configurable aspect ratio/resolution, dynamic auto-stretch scaling, item layering order, and optional per-layout password protection.
- **Stage items:** Current slide text, next/offset slide text (with optional media/style preservation, max line count, and item inversion), slide notes, chords (with local per-device transpose), live mirrored **Current output** canvas, timers, digital/analog clocks, video remaining/elapsed time, variables, slide progress tracker, cameras, media, metronome visualizer, custom textboxes with dynamic values, interactive action buttons, and **Flash** visual alerts.
- **Delivery:** Served over LAN via the **StageShow** web server (default port `5511`), accessible in any browser or inside **FreeShow Remote** (supporting URL layout pinning `/?name=LayoutName` or `/?id=...`, operator push-all-devices-to-layout, and browser **Text-to-Speech** reading of current slide text added in `v1.6.1`). Stage layouts can also be assigned directly to a physical HDMI/NDI/SDI output window.

### Remote control and mobile apps
- **Built-in LAN web servers (Express + Socket.IO, mDNS/Bonjour auto-discovery, QR-code pairing, configurable max connections default `10`):**
  - **RemoteShow (port `5510`):** Password-protected mobile (tabbed touch UI) and full **Tablet/Desktop** layout mirroring the main app. Supports projects, shows, Quick Play, arrangements, inline group/text editing, scripture search/collections, media playback controls, thumbnails, overlays, audio, clear buttons, and live slide/lyrics preview.
  - **StageShow (port `5511`):** Stage/confidence display client.
  - **ControlShow (port `5512`):** Simplified presenter clicker with remote **Draw** mode (spotlight focus circle / paint annotation on output).
  - **OutputShow (port `5513`):** Streams captured live output video and Opus audio over LAN to browsers/smartphones.
- **FreeShow Remote native app (`v1.1.1`):** Official free companion app on **Apple App Store** (iOS/iPadOS), **Google Play** (Android), and Amazon Appstore / **Android TV & Fire TV**. Supports Zeroconf/Bonjour auto-discovery, QR/manual IP pairing, RemoteShow, ControlShow, StageShow, dark mode, wake lock, and quick actions for recent servers.
- **Remote Clicker (`v1.6.2`):** Lightweight internet-reachable remote clicker workflow alongside audience interactions.

### Broadcast, streaming, and recording
- **NDI (Network Device Interface):** Sends (and receives) multiple NDI outputs (`FreeShow NDI - <name>`) with configurable FPS (up to 60 fps, default 30 fps; throttles to 1 fps when unconnected), transparent alpha channel support, NDI group assignment, and 48 kHz stereo audio output (Windows, macOS x64/arm64, Linux).
- **Open Media Transport (OMT, `v1.6.6`):** Open-source IP video/audio transport (`FreeShow OMT - <name>`) with configurable quality profiles and receiver support.
- **Blackmagic Design SDI/HDMI (`v1.6.0`):** Native DeckLink and UltraStudio output and capture via `macadam` with SD/HD/2K/4K/8K display modes, 8/10/12-bit pixel format conversion, audio embedding, and alpha keying support.
- **Direct RTMP livestreaming (`v1.6.4`):** Built-in single-encode multi-destination RTMP streamer powered by FFmpeg (`b6.1.1` auto-downloaded on demand or system FFmpeg). Supports hardware encoders (**Apple VideoToolbox**, **NVIDIA NVENC**, **Intel Quick Sync**, **AMD AMF**, **Linux VAAPI**) with automatic **x264** software fallback, CBR/VBR bitrate modes, exponential-backoff auto-reconnect, live FPS/bitrate telemetry, and dynamic stream-status values.
- **WebRTC / WHIP streaming (`v1.6.1`):** Low-latency browser-standard WHIP push streaming with bearer token auth, HTTP DELETE teardown, and up to 30 fps canvas/audio streaming.
- **Icecast audio streaming (`v1.6.1`):** Streams 48 kHz stereo Ogg/Opus audio directly to Icecast servers (default port `8000`) with silence-frame pacing and live song metadata.
- **Multi-output recording:** Records outputs directly to local video files using the shared FFmpeg encoder (so streamed outputs are encoded once); supports recording multiple outputs simultaneously (`v1.6.8-beta.3`).
- **Scenes (`v1.6.6`):** Preset broadcast layouts binding permanent background inputs (camera/screen/network stream), an Output Style, and persistent Overlays (such as logos) that survive Clear All and can be scoped to specific outputs or triggered from slides.
- **OBS Studio control:** Direct OBS WebSocket v5 client (`ws://ip:port`) to switch OBS scenes and start/stop OBS livestreams and recordings from FreeShow's Functions tab or slide actions.

### Timers, messages, variables, and audience interactions
- **Timers:** Four timer modes—countdown/count-up (`counter`), count to clock time (`clock`, up to 24h), count to calendar event (`event`), and **Planning Center Live** (`pco_live`: end-on-time, full-length, or end-service). Render as digital text, progress bar (`line`), or radial (`circle`); support warning thresholds/colors/flashing, overflow mode/flashing, tags, and timer-start action triggers.
- **Show messages:** Persistent banner/message text displayed across all slides of a show with dynamic-value support.
- **Variables:** Global **Text**, **Number** (increment/decrement/counters), and **Random Number** variables with tags, usable in slide/stage items, dynamic text, and API queries.
- **Audience Interactions (`v1.6.2`):** Live polls and quizzes hosted over **Firebase Realtime Database** (`freeshow-net`, 5-digit session IDs), with auto-next timers and interaction history export (`v1.6.8-beta.4`).

### Audio engine, routing, effects, and metronome
- **Playback & playlists:** Concurrent multi-track playback (`Alt`-click to layer songs), dedicated **Audio Effects** soundboard (clips under 30 s default to polyphonic effects), audio playlists with crossfading and configurable fade-out durations, gain/volume sliders, stereo VU/spectrum analyzers, waveform display, and `NowPlaying.txt` / `NowPlayingCover.png` export.
- **Audio Routing matrix (`v1.6.5`):** Route inputs (`drawer_audio`, `mic`, `metronome`, `output_window`, desktop audio) through color-coded virtual bus channels to outputs (`speaker`, `network` [NDI/OMT/Blackmagic/RTMP/WebRTC], `icecast`), with optional individual multi-channel routing (`v1.6.8-beta.6`).
- **Audio DSP & Sidechaining:** Stackable Web Audio / AudioWorklet effects chain including **Equalizer**, **Filter**, **Compressor**, **Limiter**, **Noise Gate**, **De-esser** (`v1.6.8-beta.7`), **Reverb**, **Delay**, **Stereo Shaper**, and **SoundTouch** pitch/time processing, plus **Audio Sidechaining** (`v1.6.6`) for automatic ducking across routing buses.

### Automation, actions, timecode, and Smart / AI mode
- **Actions & Emitters:** Reusable multi-step automation sequences (including `Wait` delays, category actions, slide actions, overlay actions, show action buttons, project section actions, startup actions, and custom event activations). Built-in **Emitters** send templated outbound **HTTP** and **OSC** messages.
- **Timecode (`v1.5.7`):** Send and receive **LTC** (Linear Timecode via audio using `libltc-wrapper` + AudioWorklet) and **MTC** (MIDI Timecode), with configurable frame rates (default 25 fps), driving Show Timelines.
- **Smart Mode / AI (`v1.6.6`, opt-in, local-first):**
  - *On-device Speech-to-Text (STT):* Downloads pinned `int8` **NVIDIA Nemotron 3.5 streaming ASR (0.6b, ~682 MB, ~40 languages)** + **Silero VAD** running locally via **sherpa-onnx** (`v2.0.1`; supported on Windows, Linux, and Apple Silicon macOS—not Intel macOS).
  - *Auto-Scripture detection:* Matches spoken Bible references (e.g., "John three sixteen") and spoken verse content against local XML Bible caches with mishearing/number normalization and configurable auto-present confidence threshold.
  - *Optional LLM integration:* Connects to local **Ollama** (recommended model: `gemma3:4b`) or BYOK cloud APIs (**OpenAI**, **Anthropic**, **Google**) for contextual assistance and API-Bible scripture matching.

### Integrations
- **Planning Center Online (PCO):** OAuth2 (`localhost:5501`) sync of upcoming service plans (1 week ahead by default or single-plan refresh), folder/service-type tree browser, song lyric/chord-chart import (with option to keep local show edits), and **Planning Center Live** real-time timers via Pusher (`pusher-js`).
- **ChurchApps / B1.Church (formerly Chums):** OAuth2 (`localhost:5502`) bidirectional song export, service plan import, content library access, and free Cloud Sync.
- **Lessons.church:** Native lesson import downloading media and building full shows from ChurchApps' free curriculum library.
- **OnStage:** PKCE OAuth2 (`localhost:5503`) integration for syncing worship team plans and songs with multi-team switching.
- **AmazingLife (APlay):** OAuth2 (`localhost:5502`) content library integration (Modules → Products → Libraries).
- **Canva:** Personal OAuth2 (`127.0.0.1:5520`) design library browser.
- **MIDI & HID:** Bidirectional MIDI Note On/Off and Control Change (CC) via `jzz` (default channel mappings: Ch 1 Show, Ch 3 Clear, Ch 4 Style, Ch 5 Index select). USB **HID device** triggers (`v1.6.8-beta.5`) via `node-hid` and Windows Raw Input (`hid-input-helper.exe`) for clickers, foot pedals, and control surfaces.
- **Bitfocus Companion & External API:** Official `ChurchApps: FreeShow` Companion module plus open **WebSocket (port `5505`)**, **OSC (port `5505`)**, and **REST (port `5506`)** APIs with optional Bearer/token authentication exposing **165 API actions** (`API_ACTIONS`) covering shows, projects, slides, outputs, styles, audio, timers, timelines, OBS, Spotify, RTMP/WebRTC/Icecast, interactions, and live state/thumbnail queries.
- **Spotify controller:** Local playback control (play/pause/fade-pause/next/prev/seek/volume/album art) on Windows via optional `libspotifyctl` bridge.
- **CCLI SongSelect:** No direct API integration (per official FAQ, CCLI discontinued public API onboarding); supports SongSelect text/ChordPro file import and clipboard paste, plus local JSON usage-log export.

### Cloud, sync, and collaboration
- **ChurchApps Cloud Sync (`v1.5.6` rewrite):** 100% free team-based cloud sync using a B1.Church Serving Team account. Syncs shows, projects, templates, overlays, stage layouts, local Bibles, and settings automatically on startup, autosave, and exit. Supports **Merge** (item-level ledger merging across shows/projects/templates/overlays/stage/settings collections; last-write-wins for edits to the exact same show), **Download**, **Upload**, and **Read-only** mode.
- **Legacy Google Drive Sync:** Service-account JSON key authentication (`@googleapis/drive`) targeting a shared Google Drive folder.
- **Media sync:** Large media files are excluded from ChurchApps cloud zips; FreeShow provides a configurable **Media sync folder** (default `Documents/FreeShow/Media`) that auto-relocates used media for pairing with external folder sync tools (OneDrive, Google Drive Desktop, Dropbox, Syncthing).

### Import / export and backup
- **Imports (20+ formats):**
  - *Presentation software:* FreeShow (`.show`, `.project`, `.fstemplate`, `.fsoverlay`, `.fstheme`, `.fsaction`, `.fsstage`, `.fsb`), ProPresenter (4/5/6/7+ `.pro`/`.pro4`/`.pro5`/`.pro6`/`.probundle`/JSON), EasyWorship (6–7 SQLite `Songs.db` + `SongWords.db`), VideoPsalm (`.vpc`/JSON), OpenLP (OpenLyrics XML & `.sqlite`), OpenSong, MediaShout (`.mdb`), Quelea (`.qsp`), SoftProjector (SQLite), SongBeamer, Easyslides, VerseVIEW, Lessons.church.
  - *Documents & music:* Plain text (`.txt`), clipboard (`Ctrl/Cmd+Alt+I`), CSV, ChordPro / OnSong, Microsoft Word (`.docx`/`.doc`), PowerPoint (`.ppt`/`.pptx`), PDF, and Calendar (`.ics`).
- **Exports:** `.project` bundles, `.show` files, `.txt` (including chords as of `v1.6.5`), `.pdf` (A4 lyrics/slides or 16:9 media slides via Chromium `printToPDF`), individual `.fstemplate`/`.fsoverlay` (including bundled media), `.fstheme`, `.fsaction`, `.fsstage`, and JSON CCLI usage logs.
- **Backups & History:** Manual "Backup everything" `.zip` archives, weekly automatic backups enabled by default (pruned automatically, excluding show bodies in auto-backups to save space, deletable in-app), **Bundle all media files**, configurable `Data` and `Show` directories (with optional portable `Config` storage inside `Data`), and an undo/redo **History** menu (`Ctrl/Cmd+H`) with save-point rollback.

### App, settings, profiles, shortcuts, and languages
- **Profiles (`v1.4.8`):** Multi-user local profiles with role-based permissions (including per-action-tag permissions), password-protected Admin profile, auto-open last profile, CLI launch selection (`--profile=Name` / `-p=Name`), and recovery override files (`ADMIN_PROFILE`, `DISABLE_KIOSK_MODE`).
- **UI & Customization:** 10 settings tabs (`general`, `display_settings`, `styles`, `audio`, `connection`, `files`, `profiles`, `theme`, `ai`, `other`), customizable UI themes, resizable saved panels, Quick Search (`Ctrl/Cmd+G` or `F8`), GPU device selection, hardware-acceleration toggle, and opt-out Sentry crash reporting.
- **Key shortcuts:** `Ctrl/Cmd+O` (Toggle Output), `Ctrl/Cmd+L` (Lock Output), `Ctrl/Cmd+R` (Update Output), `Ctrl/Cmd+D` (Duplicate / Toggle Drawer), `Ctrl/Cmd+T` (Toggle Panels), `Ctrl/Cmd+G` / `F8` (Quick Search), `Ctrl/Cmd+Shift+F` (Focus Mode), `Ctrl/Cmd+Shift+V` (Slide View), `Esc` (Clear All), `F1`–`F4` (Clear Background/Slide/Overlays/Audio), `←`/`→` (Slides), `↑`/`↓` (Project items), `Ctrl/Cmd+Alt+I` (Clipboard import), `F11` (Fullscreen).
- **Localization (31 locales in `src/frontend/utils/languageData.ts` / `public/lang/`):** English (US, GB, ZM), Norwegian, Slovak, Spanish, Brazilian Portuguese, Portuguese (PT), German, Italian, Polish, Hungarian, Serbian, Slovenian, Ukrainian, Turkish, French, Russian, Korean, Dutch, Chinese (Simplified & Traditional), Romanian, Czech, Finnish, Arabic, Lithuanian, Japanese, Swedish, Vietnamese, and Indonesian. Community-translated on Transifex.

### Licensing and pricing
- **FreeShow desktop:** Free and open source under **GNU General Public License v3.0 (GPL-3.0)**; **$0 USD** (as of 2026-12-02) with no license keys, seat limits, watermarks, or paid tiers.
- **FreeShow Remote mobile/TV app:** Free and open source under **MIT License**; **$0 USD** on App Store, Google Play, and Amazon Appstore.
- **Cloud Sync (ChurchApps / B1.Church):** **$0 USD** free tier provided by Live Church Solutions; funded by voluntary donations (`churchapps.org/partner`) and GitHub Sponsors (`github.com/sponsors/ChurchApps`).

## Tech stack

### Confirmed

All items below are directly evidenced in `ChurchApps/FreeShow` (`package.json`, `config/building/electron-builder.yaml`, `config/building/snapcraft.yaml`, `src/`), `ChurchApps/FreeShowRemote` (`package.json`), and GitHub release notes:

- **Desktop runtime & language:** **Electron `^45.1.0`** (Chromium 156 as of `v1.6.8-beta.1`; `v1.6.7` notes Electron/Chromium 138 in docs), **Node.js `>=22.12.0`**, **TypeScript `^4.9.5`** (`package.json`). Main entry point `build/electron/index.js` (`src/electron/index.ts`). Enlarges `UV_THREADPOOL_SIZE=32` at startup to avoid serializing 4K capture/NDI work.
- **UI framework & frontend build:** **Svelte 3 (`^3.59.2`)**, **Vite `^4.5.14`** (`@sveltejs/vite-plugin-svelte`), and **Rollup `^4.46.2`** (`config/building/rollup.config.mjs`, `config/building/vite.config.servers.mjs`). Testing uses **Vitest** and **Playwright** (`config/testing/`).
- **Output rendering & frame capture pipeline:** Outputs render inside Electron `BrowserWindow` HTML/CSS/DOM surfaces (`src/frontend/MainOutput.svelte`, `src/electron/output/Output.ts`). For captured/networked outputs (NDI, OMT, Blackmagic, RTMP, WebRTC, Stage mirror, OutputShow), FreeShow uses Chromium Off-Screen Rendering (`osr`) paired with the native **`osr-capture`** addon (`github:meros-co/osr-capture`) for GPU shared-texture readback and shared-memory ring buffers (`src/electron/streamLink.ts`), dispatching work to a dedicated Node.js `worker_threads` sender thread (`src/electron/capture/SenderCapture.ts`, `SenderThread.ts`, `senderWorker.ts`). JPEG frame encoding for Stage/thumbnail streams uses **`@julusian/jpeg-turbo`**. On Linux, Chromium switches enable VA-API hardware decode/encode (`AcceleratedVideoDecodeLinuxGL`, `AcceleratedVideoEncoder`) and disable occlusion/vsync throttling for offscreen capture (`src/electron/utils/commandLineSwitches.ts`).
- **Video & media playback:** Chromium HTML5 `<video>`/`<audio>` synchronized by `src/frontend/components/media/video/videoPlayer.ts` (audio element acts as master clock with `TimeInterpolator` for online videos), **`mp4box`** for MP4 metadata/parsing, **`youtube-player`** and **`@vimeo/player`** for online video embeds, **`pdfjs-dist` (`^6.5.438`)** + `public/assets/pdf.worker.min.mjs` for native PDF rendering, and **`music-metadata`** / **`exif`** for media tags.
- **Audio DSP & streaming:** Web Audio API + custom **AudioWorklet** processors (`public/assets/ltc-processor.js`, `noise-gate-processor.js`, `pcm-worklet.js`, `soundtouch-processor.js` via **`@soundtouchjs/audio-worklet`**, `stereo-shaper-processor.js`, `stt-processor.js`), **`@discordjs/opus`** (48 kHz stereo Opus encoding for Icecast/OutputShow), custom Ogg/CRC32 muxer (`src/electron/audio/IcecastSender.ts`), and **`chord-transposer`**.
- **Broadcast, video I/O, and hardware:**
  - *NDI:* **`grandiose`** (`github:ChurchApps/grandiose`, NDI 6.3.1 SDK bindings).
  - *OMT:* **`openmediatransport`** (`github:meros-co/openmediatransport-node`).
  - *Blackmagic SDI/HDMI:* **`macadam`** (`github:vassbo/macadam`).
  - *RTMP & Output Recording:* Static **FFmpeg `b6.1.1`** binary (`ffmpeg-static` downloaded on demand to `userData/bin` or system FFmpeg, `src/electron/streaming/ffmpegManager.ts`) driven by `src/electron/streaming/RtmpStreamer.ts` with `x264`, `h264_videotoolbox`, `h264_nvenc`, `h264_qsv`, `h264_amf`, and `h264_vaapi` profiles.
  - *WebRTC:* Hidden Electron `BrowserWindow` host (`src/electron/streaming/WebRtcHost.ts`) performing WHIP SDP HTTP POST/DELETE from Node main process.
  - *Timecode / MIDI / OSC / HID / Presentations / Spotify:* **`libltc-wrapper`** (`github:bitfocus/libltc-wrapper`), **`jzz`** (MIDI), **`osc-js`**, **`node-hid`** + bundled Windows helpers (`aero-peek-helper.exe`, `hid-input-helper.exe`), **`slideshow`** (`github:vassbo/slideshow`), and optional **`libspotifyctl`** (Windows).
- **Local storage & file parsers:** No central relational DB for FreeShow's own data—configuration and portable state are stored as JSON files via **`electron-store` (`^8.2.0`)** (`src/electron/data/store.ts`: `settings.json`, `settings_synced.json`, `projects.json`, `stage.json`, `overlays.json`, `templates.json`, `themes.json`, `events.json`, `shows.json` cache, `history.json` capped at 30 MB, etc.), individual `.show` JSON files, and `.fsb` Bible files in `Documents/FreeShow` (app data in `%AppData%/freeshow`, `~/Library/Application Support/FreeShow/`, or `~/.config/freeshow`). Importers use **`better-sqlite3`** (EasyWorship, SoftProjector, OpenLP SQLite), **`mdb-reader`** (MediaShout Access DB), **`protobufjs`** + 21 `.proto` schemas in `public/proto/` (ProPresenter 7), **`fast-xml-parser`** / **`xml2js`**, **`word-extractor`**, and **`yauzl`/`yazl`** (ZIP compression).
- **Networking for remotes & APIs:** Embedded **Express `^4.21.2`** HTTP servers + **Socket.IO `^4.8.1`** (ports `5510`–`5513` for Remote/Stage/Controller/OutputStream, `5505` WebSocket API, `5506` REST API), **`ws`**, **`osc-js`** (port `5505`), **`qrcode-generator`**, and **`bonjour-service`** (Linux/Windows mDNS; native `dns-sd` subprocess on macOS to avoid `mDNSResponder` hostname conflicts, `src/electron/data/bonjour.ts`). The web remote/stage clients (`src/server/`) are compiled Svelte SPAs with a Service Worker (`sw.js`).
- **Cloud, sync, AI, and telemetry:**
  - *ChurchApps Cloud Sync:* Zip-packaged sync (`current.zip`) uploaded/downloaded via ChurchApps API (`api.churchapps.org`) backed by **AWS S3 / CloudFront** (or external church-hosted storage such as Google Drive) with MD5/ETag caching and an item-level `SyncLedger` (`src/electron/cloud/ChurchAppsSyncManager.ts`, `syncManager.ts`).
  - *Legacy Google Drive Sync:* **`@googleapis/drive`** service account API.
  - *Audience Interactions:* **Firebase Realtime Database** (`firebase` `^12.15.0`, project `freeshow-net`, `europe-west1`).
  - *Planning Center Live:* **`pusher-js`**.
  - *On-device AI / STT:* **`sherpa-onnx`** (`v2.0.1`, downloaded on demand from npm) executing quantized `int8` ONNX **NVIDIA Nemotron 3.5 ASR** (from Hugging Face) and **Silero VAD** (`src/electron/ai/setup/models/nemotron.ts`, `sherpa-onnx.ts`).
  - *Crash reporting:* **`@sentry/electron`** (opt-out via `autoErrorReporting`).
- **Packaging, signing, and auto-updater:** Built with **`electron-builder` (`^26.18.0`)** and auto-updated via **`electron-updater` (`^6.6.7`)** against GitHub Releases (`latest*.yml` + `.blockmap` differential updates). Targets: Windows **NSIS `.exe`** (x64, signed via **Azure Trusted Signing** under publisher `Live Church Solutions`) and WinGet (`ChurchApps.FreeShow`); macOS **`.dmg` & `.zip`** (x64 & arm64, hardened runtime, notarized via `@electron/notarize`); Linux **AppImage**, **`.deb`** (depends on `libfontconfig1`, `uuid-runtime`, `libltc11`, `libavahi-client3`, `avahi-daemon`), **`.rpm`** (x86_64 & aarch64), **Snap** (`snapcraft.yaml`, `core26`, strict confinement, amd64 & arm64), AUR `freeshow-git`, and preinstalled on **Ubuntu Studio** and **UbuntuCE**.
- **Mobile/TV companion (`ChurchApps/FreeShowRemote`):** **React Native (`react-native-tvos@0.88`)**, **React 19.3**, **Expo `~58.1`**, TypeScript, `socket.io-client`, `freeshow-api`, `react-native-webview`, `i18next`, built/submitted with Expo EAS.
- **OS requirements:** Any OS supported by current Chromium/Electron: **Windows 10/11 (64-bit)** (`v1.2.4` last for Windows 7/8); **macOS 13+** on `v1.6.8-beta` (`v1.6.7` last for macOS 11–12, `v1.4.9` last for macOS 10.15, `v1.2.4` last for macOS 10.13–10.14); **Linux x86_64 or arm64** (modern desktop distributions, including Chromebook Linux container).

### Inferred

- **Rendering performance envelope:** Because slide composition runs in Chromium's HTML/CSS/Blink compositor and networked outputs perform GPU-to-CPU or shared-texture readback via `osr-capture` before handing buffers to NDI/OMT/Blackmagic/FFmpeg, sustained 4K60 multi-output + capture workloads are bounded by GPU readback bandwidth and Chromium's software/hardware compositing path (consistent with the official FAQ advising users on older hardware to disable unused NDI/OutputShow/stage-mirror captures and toggle hardware acceleration).
- **Single-writer local architecture:** Because user state is persisted to local JSON files via `electron-store` and synced via coarse `current.zip` snapshots merged on startup/autosave/close, FreeShow is designed as an offline-first single-operator workstation with asynchronous multi-computer sync rather than real-time CRDT multi-user co-editing (confirmed by the Cloud Sync FAQ noting that simultaneous edits to the exact same show keep only the latest write).
- **Documentation & website stack:** `ChurchApps/FreeShowWeb` uses **SvelteKit** (evidenced by `src/routes/**/+page.svelte`, `+page.md`, `$app/environment`, and `kit-docs.css`).

## Sources

- https://freeshow.app/
- https://github.com/ChurchApps/FreeShow
- https://github.com/ChurchApps/FreeShow/releases
- https://github.com/ChurchApps/FreeShow/blob/main/package.json
- https://github.com/ChurchApps/FreeShow/blob/main/README.md
- https://github.com/ChurchApps/FreeShow/blob/main/config/building/electron-builder.yaml
- https://github.com/ChurchApps/FreeShow/blob/main/config/building/snapcraft.yaml
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/index.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/servers.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/utils/api.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/data/store.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/data/defaults.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/data/import.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/data/export.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/data/backup.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/data/bonjour.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/cloud/ChurchAppsSyncManager.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/cloud/syncManager.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/cloud/drive.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/streaming/RtmpStreamer.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/streaming/encoderProfiles.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/streaming/ffmpegManager.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/streaming/WebRtcHost.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/streaming/OutputRecording.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/ai/setup/models/nemotron.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/ai/setup/sherpa-onnx.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/ai/llm/llmProviders.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/audio/IcecastSender.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/blackmagic/BlackmagicManager.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/ndi/NdiSender.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/omt/OmtSender.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/capture/CaptureHelper.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/capture/SenderCapture.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/output/ppt/presentation.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/output/ppt/pptToPdf.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/timecode/timecode.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/utils/midi.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/utils/hid.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/utils/spotify.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/utils/LyricSearch.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/utils/commandLineSwitches.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/electron/contentProviders/ContentProviderRegistry.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/frontend/components/actions/api.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/frontend/components/drawer/pages/firebaseUtils.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/frontend/utils/languageData.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/frontend/utils/transitions.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/frontend/values/extensions.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/types/Show.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/types/Output.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/types/Stage.ts
- https://github.com/ChurchApps/FreeShow/blob/main/src/types/AudioRouting.ts
- https://github.com/ChurchApps/FreeShowWeb
- https://github.com/ChurchApps/FreeShowWeb/tree/main/src/routes/docs
- https://github.com/ChurchApps/FreeShowRemote
- https://github.com/ChurchApps/FreeShowRemote/blob/main/package.json
- https://github.com/bitfocus/companion-module-churchapps-freeshow
- https://snapcraft.io/freeshow
- https://apps.apple.com/app/freeshow-remote/id6754222577
- https://play.google.com/store/apps/details?id=app.freeshow.remote
- https://churchapps.org/partner
- https://www.reddit.com/r/freeshowapp/
