# ProPresenter

ProPresenter is a proprietary live-presentation and production application for churches and other live venues (worship, broadcast, sports, business, education). It is made by Renewed Vision, LLC, a company headquartered in Alpharetta, Georgia, USA (about 57 employees, fully remote workforce, founded 2000 according to its own pages). The software started as a lyrics system built for Passion Conferences (1999), was launched officially in 2005, and runs on macOS and Windows. Since version 17 (mid-2024) it is sold only as a per-seat subscription (US$29/month or US$289/year for one seat); older perpetual licences and the ProPresenter+ maintenance plan still work with the last version released before they lapsed. The current release is **22.1 (build 369164326), published 1 December 2026**, preceded by 22 (5 November 2026) and 22.0.1 (12 November 2026). Version 22 introduces Cloud workspaces. The vendor's release-notes page labels the 17–22 releases "BETA" in its list; the support pages treat 21.x as the current release line and 22 as the newest. This dossier was researched on 2 December 2026 from Renewed Vision's website, support knowledge base, blog and press releases, FileHorse download listings, trade press (AV Network, Church Visuals, MacRumors) and job postings (full list under Sources). Release-note detail for versions 17–21.2 is thin on the vendor site; gaps are marked.

## Development history

Source quality notes: dates for 7.x come from vendor blog posts (written M.D.YYYY) and FileHorse's per-release dates. Dates for 20–22 come from the vendor's "Which Operating Systems Does Each ProPresenter Version Support?" article and the release-notes page. Versions 1–6 have almost no public detail.

| When | Version | What landed |
|---|---|---|
| 1999 | Original lyrics tool | Brad Weston, then a video director for Passion Conferences, built a lyrics system for Passion; first version had 10 preloaded songs (Church Visuals; MacRumors quotes the company site saying ProPresenter "was written specially for Passion Conferences in 1999"). |
| 2000 | – | At Passion One Day (30,000 students), one laptop controlled all visuals, which "sparked further development" (Church Visuals). Renewed Vision's about page says the company was established in 2000. |
| 2005 | ProPresenter (launch) | "Official launch of ProPresenter in 2005 when Weston and partners formed Renewed Vision" (Church Visuals). Other sources give 2000 for the company's founding; the two accounts are not reconciled in the sources. |
| 2005–2015 | ProPresenter 1–5 | No per-version release notes found. Milestones named without dates or version numbers: layers, smooth cross-dissolves, an alpha module, a stage display. A 2012 article calls ProPresenter "now in its fifth release" and says it powered video screens at all 36 London Olympic venues. Legacy requirement tables show ProPresenter 3 for Mac on OS X 10.4–10.6.8; ProPresenter 4 on OS X 10.5.8–10.8.5 (Mac) and Windows XP (32-bit), Vista, 7; ProPresenter 5 on OS X 10.6.8–10.10.5 and Windows 7 through Windows 10 1607. |
| Jan 2016 | ProPresenter 6 | Press release (19 Jan 2016) shows 6 in use at Passion 2016 (40,000 attendees, three arenas, stage display with master clock, lower thirds, alpha-channel transitions). Described by trade press as "redesigned from the code up". Requirements: macOS 10.13–10.15; Windows 10 with OpenGL 3.2+ GPU. Windows build was 32-bit. |
| 31 Jan 2023 | ProPresenter 6 end of life | No more updates or support. Last builds: 6.5.3 (Mac), build 6162 (Windows). ProPresenter 6 Cloud discontinued 31 Jan 2024. |
| 5 Feb 2020 | ProPresenter 7.0 | Blog dated 2.5.2020 ("first major upgrade in five years"); AV Network article dated 8 March 2020. Announcements layer for multiscreen output (e.g. three-screen edge blend, IMAG, stage and lobby screens from one install); stage display editor with built-in multiviewer; SDI and NDI outputs with automatic detection; darker UI; faster song search and redesigned slide notes; new editor (dynamic text scaling, linked text boxes, guides/rulers, data-driven text boxes for countdowns, adjustable gradient shapes); several Bible translations shown at once; **Windows version rebuilt as 64-bit native** (previously 32-bit) and "rewritten from the ground up for platform parity"; seat licences (one per presentation computer, usable on Mac or Windows); ProPresenter+ (lower-cost annual plan for updates); free watermarked download. First 7.x entry in FileHorse listing: 7.0.7 on 16 Apr 2020, 7.0.8 on 13 May 2020. |
| 28–31 May 2020 | 7.1 "The Live Stream Update" | "Go Live" inside ProPresenter via RTMP / RTMP Secure (Facebook, YouTube, others); record the ProPresenter screen (multiple encodings, alpha recording depending on hardware/OS); live and record simultaneously. (Blog dated 5.28.2020; FileHorse lists 7.1.0 on 31 May 2020; 7.1.1 2 Jun, 7.1.2 8 Jul, 7.1.3 31 Jul 2020.) |
| 28 Aug 2020 | 7.2 "Live Stream Audio Made Easy" | Global audio input setup with Auto On / Auto Off; route individual channels; live preview of video inputs, custom thumbnails, audio source assigned to a video input; automatic mode detection (e.g. 1080p29.97); embedded audio in SDI and NDI. 7.2.1 (8 Oct), 7.2.2 (28 Oct 2020). |
| 11–12 Nov 2020 | 7.3 "ProPresenter Meets Resi" | Resi partnership: streaming through Resi's web platform using its Resilient Streaming Protocol instead of RTMP; scheduled streams to several destinations; manual audio transitions, audio-input actions (mode, volume), input monitoring; attach a playlist to a slide; group colors in the arrangement editor; new Bible format with 60+ new or updated Bibles. 7.3.1 on 25 Nov 2020. |
| 16–17 Dec 2020 | 7.4 "Hello World" | Native interface languages: English, Spanish, Portuguese, French, German, Korean, Russian, Norwegian; background videos no longer retrigger by default; line fills fit text width; stage-screen linked objects (current/next group name, current/next playlist item, remaining slides, go-to-next timer count); edit Bibles on an "inactive" computer; macOS Big Sur recommended, built for Apple Silicon (M1) using Metal. 7.4.1 (4 Feb 2021), 7.4.2 (31 Mar 2021). |
| 27–28 Apr 2021 | 7.5 | Show Controls sidebar (Props, Messages, Stage, Audio, Timers); Props and Messages split into separate layers (7 layers + 1 audio layer per press release); gradient text fills; custom underline and text background colors; new data links (audio countdown, presentation name, slide label text/color, video countdown for announcements); reorderable Looks presets; per-media-type audio clear behavior; Simplified Chinese and Czech; in-app trial activation; native NDI on Apple Silicon (no Rosetta); "over 40 improvements and bug fixes". 7.5.1 (13 May), 7.5.2 (9 Jun), 7.5.3 (12 Jun 2021). |
| 1–2 Jul 2021 | 7.6 | Scrolling text (horizontal/vertical, feathering, speed matched to tempo); macros triggered at startup, from slides, from communication devices (MIDI/DMX) or the Macros show control; macros can trigger other macros; draggable Show Controls; faster startup with large libraries; "over 25 bug fixes". 7.6.1 (Aug 2021). |
| 16 Oct / 21 Sep 2021 | 7.7 | Planning Center: placeholders in playlists, view plan attachments, hide plan items, add own presentations, upload documents to a plan; library search preview; text attributes preserved across alternate themes; custom Clear Groups; custom key mapping for props, macros and menu items. (Blog dated 9.21.2021; FileHorse lists 7.7.0 on 16 Oct and 7.7.1 on 9 Nov 2021.) Planning Center support article requires 7.7 or newer. |
| 15–17 Dec 2021 | 7.8 | MultiTracks.com lyric search/import, chords above words on stage screens; MIDI playback control of imported lyrics via the MultiTracks Playback app; **Network Link** (trigger across linked local computers, control all from any one). 7.8.1 (23 Dec 2021), 7.8.2 (13 Jan 2022), 7.8.3 (9 Mar), 7.8.4 (23 Mar 2022). |
| 6–7 Apr 2022 | 7.9 | **ProPresenter API** for third-party apps; **ProPresenter Control** (browser remote at control.propresenter.com, needs 7.9.1+); official Elgato Stream Deck plugin; custom NDI output resolution, extra static NDI IPs and NDI Receive Groups; Clear Groups can clear Next Slide on stage; toolbar shows live Audience Look; EasyView media thumbnails; MIDI note to clear Announcements. 7.9.1 (19 May), 7.9.2 (3 Jun 2022). |
| 9 Aug 2022 | 7.10 | Playlist Templates; video/audio Playback Markers; re-imagined Timeline with **SMPTE timecode**; H.264/H.265 (HEVC) hardware decoding on macOS; spell-check on by default; auto-refreshing Inputs preferences; refined Inspector. Free to ProPresenter+ subscribers per the press release. 7.10.1 (24 Aug), 7.10.2 (21 Oct), 7.10.3 (3 Nov), 7.10.4 (9 Dec 2022). |
| 7 Feb 2023 | 7.11 | Dates only from FileHorse. Support article notes: from 7.11 the background color layer moved above the Media layer (output layers article). macOS 10.15–13 support. |
| 8 Mar 2023 | 7.12 | Date only (FileHorse); no notes found. |
| 31 Mar – 18 Jul 2023 | 7.13, 7.13.1 (9 Jun), 7.13.2 (18 Jul) | ProContent integration (per FileHorse/secondary summary). |
| 13–22 Sep 2023 | 7.14, 7.14.1 | Multi-channel alpha output for hardware without native alpha (secondary summary; placement between 7.14/7.15 uncertain). macOS 11–13 support. |
| 22 Nov 2023 | 7.15 | Integrated ProContent search; macOS 14 Sonoma support; requires macOS 12+; "Helper Tool" now also gathers system data for in-app Support Integration. Release-note topic: "Enhanced media search, test patterns". |
| 28 Feb 2024 | 7.16 | Macro collections with icons. 7.16.1 (2 Mar), 7.16.2 (2 Apr), 7.16.3 (21 Jun 2024, "stability updates"; last 7.x). |
| Jul–Aug 2024 | 17, 17.1 | Subscription model launches with 17 (blog "ProPresenter is now available as a subscription!", 30 Jul 2024); the "7" is dropped from the name. User accounts (sign in with a Renewed Vision account, no unlock code), Prop Collections (Table/Grid views), Auto-clear Props, Single Prop Mode, TCP/IP control of the API from Network settings. Exact release dates not found. macOS 12–14. |
| late 2024 – 18 Feb 2025 | 18 (18.1, 18.2, 18.3 on 18 Feb 2025, 18.4, 18.4.1) | Windowed Output (outputs in a resizable window, floating preview or screen sharing); AirCast Receiver (AirPlay screen/audio as video and audio inputs); updated Editor toolbar; macOS Sequoia support. macOS 12–15. Dates for 18, 18.1, 18.2, 18.4 not found. |
| 2025 | 19, 19.0.1 | Release-note blurb: "Clean up media improvements". macOS 13–15. Dates not found. |
| 16 Sep 2025 | 20 (20.0.1 on 7 Oct 2025) | Release-note blurb: "Workspaces and ProPresenter Remote" (new Remote app requires 20+; "Remote Classic" supports up to 20). Adds macOS 26 Tahoe. |
| 18 Nov 2025 | 21 (21.0.1 26 Nov 2025; 21.1 9 Dec 2025; 21.2 3 Feb 2026) | Blurb: "PowerPoint importer, HDR and macOS Tahoe". Native .pptx importer; HDR outputs (HLG/PQ, 10-bit). Notes for 21.0–21.2 not published on the page. FileHorse shows 21.1 around 5 Dec 2025. |
| 17–18 Mar 2026 | 21.3 / 21.3.1 | View-menu options for slide views with custom key mappings; ~33 macOS and Windows fixes (hardware decoding default, slide labels, SDI/NDI audio routing beyond 8 channels, MultiTracks MTID, Planning Center Live repopulation, hangs on web fills, etc.). |
| 18 Jun – 15 Jul 2026 | 21.4, 21.4.1 (1 Jul), 21.4.2 | Planning Center songs with a custom sequence get the sequence applied on import; ~29 macOS and ~11 Windows fixes (line heights, drop-shadow rendering, fonts, HEIC grayscale, audio-over-SDI input, 4K output performance, API focus and PUT playlist endpoints). Release-notes page dates 21.4/21.4.2 as 1 July 2026; the OS support article gives 18 Jun (21.4), 1 Jul (21.4.1), 15 Jul (21.4.2) — the two sources disagree. |
| 5 Nov 2026 | 22 | **Cloud** (workspaces sync in near real time, backed up, recover on a new machine); **Text Animations** (build by character/word/line, pace, direction); **Stickers by ProContent** (searchable animated graphics); **Amazing** curriculum import via APlay; **HLS video and audio stream actions**; **Export to ProDisplay**; ability to disable screens; PowerPoint import with or without slide backgrounds; macOS 27 "Golden Gate" support; macOS 14 Sonoma minimum; seat types renamed Presenter / Cloud Editor / Local Editor; Local Sync and General Settings Logo option removed. 24 macOS and 21 Windows fixes listed. |
| 12 Nov 2026 | 22.0.1 | Fixes where choosing "Create New Workspace" or "Join a Cloud workspace" on the v22 upgrade screen could drop 21.x workspaces; blank "ProPresenter" workspace; blank thumbnails; Windows timer indicators; window-opening failure after repeated thumbnail rendering. |
| 1 Dec 2026 | 22.1 (build 369164326) | Six Christmas/winter text animations; faster startup; missing media shows blank tile instead of "?"; fixes for import hangs, smart playlists on third-party cloud folders, MIDI command edits reverting, Cloud workspace download crash, 21.0–21.3 upgrade opening a blank workspace on Windows. |

### Patterns

- **Cadence.** Version 7 shipped ~16 major updates in four years (vendor blog, July 2024: "about one every three months"). Version 7.x point releases ran at roughly 1–3 per month in 2020–2022 and slowed in 2023–2024. From 17 onward the numbering is a rolling integer (17 to 22 in about 27 months), with point releases for fixes; 21.x had at least six builds in 2025–2026.
- **Beta channel.** Settings has an update channel with Release and Beta builds; a support article "How to Get Beta Updates in ProPresenter" exists. The vendor's release-notes list tags nearly every 17–22 entry "BETA", which does not match the support pages' treatment of those versions as shipping releases. Release builds are described as more stable and meant for live production.
- **Direction.** 2020: multiscreen, SDI/NDI, new editor, native 64-bit Windows. 2020–2021: live streaming (RTMP, Resi), audio inputs, Apple Silicon/Metal. 2021–2022: macros, Planning Center, MultiTracks, API, Stream Deck, Network Link, timeline and timecode. 2023–2024: ProContent integration, macro collections. 2024: accounts and subscription. 2024–2026: props, TCP/IP API, windowed output, AirCast, workspaces, new Remote app, native PowerPoint import, HDR, Cloud, text animations, stickers, HLS streams.
- **Recurring fix themes.** Output text rendering and line heights, media thumbnails and linking, PowerPoint import text cutoffs, MIDI/macro persistence after relaunch, audio routing/device disconnection after relaunch, Planning Center sync and Live, stage-screen data links, API endpoint behavior, Windows "Helper Tool" processes blocking slide triggers or updates, and crashes on import/launch.
- **Business model.** Perpetual per-seat licences with modules (ProPresenter 6 and earlier), then seat licences plus the annual ProPresenter+ maintenance plan (7.0, 2020), then subscription-only (17, July 2024). The vendor says it was a response to faster OS and hardware change (founder Brad Weston quoted by Church Visuals). Legacy ProPresenter+ customers must migrate to a subscription; migration deadline stated in a support article as their ProPresenter+ expiry or 31 August 2025, whichever is earlier. A comment thread under a third-party video says the vendor's own YouTube announcement drew heavy negative comments and had comments disabled; this is a user claim, not confirmed by the vendor. Review sites (Capterra, G2) show a mix of praise and complaints, with subscriptions and support access mentioned as concerns.
- **Pricing drift for legacy users.** The July 2024 blog promised locked-in legacy pricing of US$189/year (seat) and US$469/year (campus) "for at least two years"; the later support article lists legacy rates of US$239/year and US$579/year. The two pages disagree and neither is dated beyond the blog.
- **Ownership.** Privately held; Brad Weston is named as founder/president and Greg Dolezal as co-owner (2012). No acquisitions found.
- **Product family growth.** ProVideoPlayer, ProVideoServer, ProScoreboard, ProContent, and (2026) ProDisplay and Cloud sit alongside ProPresenter.

## Features (current version)

Based on 22.1 and the vendor's feature page ("all-features"), the knowledge base (157 ProPresenter articles) and release notes. "(paid)" marks items needing a paid subscription or purchase beyond the base seat; everything in the base product needs a subscription to remove the output watermark (free download is watermarked and not for audience use).

### Service planning / playlist
- Playlists organize presentations, media, audio and headers in order; Library holds presentations; playlist folders and Playlist Templates (introduced 7.10; save a playlist as a template, keep placeholders for songs).
- Planning Center Services integration (requires 7.7+): sync plan order of service as a playlist; options to auto-check for plan updates, match presentations in Library, show historical plans, make arrangements from song sequences, auto upload/download presentations and media; link items to attachments, new presentations, imported files, or library/SongSelect/MultiTracks search results; hide plan items; Planning Center Live and Live stage timers.
- Continuous Playlist option; "Viewing My Full Playlist"; Go To Next timers auto-advance slides.
- Calendar (View > Calendar, Ctrl+Option+C Mac / Ctrl+Alt+C PC): one-time or recurring events trigger playlists, presentations, macros or Capture; Test button; used e.g. to loop announcements before service.
- Timeline: tracks for Slide, Media, Audio and Actions; record clicks while audio plays; SMPTE timecode follow; playback from any playhead position.
- Smart Playlists link a hard-drive folder to the Media Bin without importing.
- Search Paths for relinking media; Migrating data from ProPresenter 5/6 on same or different computers.

### Songs and lyrics
- Presentations contain slide groups (verse/chorus) and Arrangements; groups can be reordered and repeated; group colors in the arrangement editor.
- SongSelect by CCLI: import songs (requires CCLI licence and Advanced SongSelect subscription); search by title, author, keywords or CCLI number via Ctrl/Cmd+F; auto-reporting (once per day per song when a slide with a CCLI number is triggered) with colored status (green reported, yellow pending, red offline/not signed in, white auto-report off); CCLI reporting file export/reset; "Show House of Worship Integrations" must be enabled.
- MultiTracks.com integration: import lyrics, chord charts, MIDI cues; MultiTracks "MTID" lookup; chords shown on stage screens (Multitracks stage layout).
- Reflow Editor shows all presentation text for bulk text edits and slide-break insertion (Ctrl/Cmd+R).
- Quick Edit (right-click text fix), Quick Search (Ctrl/Cmd+F, searches any library), custom copyright display ("How to Display Copyright Information").
- Display of a Planning Center song sequence converted into an arrangement.
- Slide notes (bottom of screen), editable slide labels.

### Chords and music
- Chords from MultiTracks displayed on stage screens (a 21.4 fix mentions the Multitracks stage layout showing chords in the wrong key). No native chord-chart editor is described in the sources.
- Audio playback with Audio Bin, audio playlists; audio formats mp3, aac, WAV; per-channel audio routing; MultiTracks Playback MIDI cues.

### Bible / Scripture
- Bibles mode (Ctrl/Cmd+B); scripture lookup field; multiple translations at once.
- "130+ translations across 25+ languages" (product page); the industries section says "125 Bible translations" (page text disagrees).
- Free Bibles: KJV, WEB, BSB, ASV, BBE, Darby, Geneva, YLT, Weymouth (15 free English entries) plus Louis Segond (French), Elberfelder (German), Korean Revised Version, Reina-Valera Antigua (Spanish). Paid Bibles: US$15 each per licence, one licence per computer that uses it (e.g. ESV, NIV, NIV11UK, NLT, NKJV, NASB 1995 and 2020, CSB, NRSV/NRSVUE, CEB, MSG, TPT, AMP, Chinese Union 2010, NBV21, Lutherbibel 2017, Nueva Versión Internacional). Bibles are attached to the account and manageable in the account portal ("How to Manage Your Bibles"). Bible requests via a web form.
- Holman Christian Standard Bible is no longer available; NIV 1984 not obtainable.

### Slides and presentations (PowerPoint / PDF / Keynote)
- Native PowerPoint importer (from 21, expanded 22): imports .pptx as editable presentations (text, objects, media, notes, simple animations, transitions, builds); also "as Images" (each slide an image) and, on macOS, the older "as Objects and Text". Drag-and-drop into Playlist, Library or Placeholder; v22 adds import with or without slide backgrounds. Unsupported: .ppt files, advanced gradients, 3-D text/shape effects, text reflection, text glow, SmartArt, charts, some transitions and in/out animations, Emphasis animations. PowerPoint does not need to be installed.
- PDF import is not supported (file-types article). Keynote screens: a "Show Keynote Screens" setting exists in Screens Settings (macOS).
- Editor: dynamic text scaling, linked text boxes, guides and rulers, shapes with gradients, masks, custom objects (shapes, text, media, video inputs), data-driven text boxes (timers, Current/Next text), gradient text fills, underline/background colors, advanced text fill options, text with media fill, scrolling text (feathering, tempo-matched speed), builds, Text Animations (22, by character/word/line; six Christmas animations in 22.1), Stickers by ProContent (22), effects and fills (background effects, video input as fill), layout toolbar (updated in 18), Single/Multiple selection with copy/paste text style, Edit/Show/Reflow modes.
- "8 layers of content" are advertised for the slide editor; the output layer stack is described in Audience output below.
- Slide Destination, Slide Actions (change inputs, clear media, trigger macros, trigger props, media or audio playlists), Slide View Options with custom key mappings per view (21.3).
- Themes: consistent styling, apply a new theme to all slides in one click, alternate themes, Look transitions; Themes can include media actions.

### Media (images, video, audio, backgrounds)
- Media Bin (lower-left; Ctrl/Cmd+V toggle): playlists, Outline and Content views, thumbnail/list views, filter field, global media transition, Playlist Folders, Smart Playlists, Media Inspector, Media Scaling options (Scale to Fit, Scale to Fill, Stretch to Fill, Scale and Blur), Media Import Presets (foreground/background, duration none/specific/random, video stop/loop, audio stop/loop/next), automatic media management, Download Manager (Windows shortcut Ctrl+J).
- Supported files: images JPEG, PNG, TIFF, HEIC; video .mov and .mp4 with H.264, H.265 (HEVC), ProRes 422 family, ProRes 4444 / 4444 HQ (alpha), HAP, HAP Q, HAP Alpha; audio mp3, aac, WAV. Only RGB colour space. Recommended: H.264/H.265 at ≤30 Mbps (HD) or ≤50 Mbps (4K); ProRes 4444 for alpha.
- ProContent integration: "over 50,000 visuals and assets" (marketing page); "1,000 free assets" with the subscription / limited library access; ProContent Premium US$199/year plus US$99 sign-up fee for first-time buyers (paid); Stickers and search inside the app.
- HLS video and audio stream actions (22): .m3u8 HTTPS URLs; validated on entry; video on Media layer, audio on Audio layer; no In/Out points, Play Rate, Soft Loop or Markers; YouTube/Vimeo watch pages not accepted.
- Video/audio Playback Markers (7.10), in/out points, loop, hardware decoding (Automatic/Disabled setting), 4K output performance work (21.4).
- Test patterns, Calibrating HDR screen brightness, background color / presentation background color layers.
- Props: save media or text as a Prop and overlay with one click; Prop Collections, Single Prop Mode, Auto-clear Props, Props Editor.
- Image paste from other programs; custom thumbnails for video inputs.

### Live input (cameras, NDI, capture)
- Video inputs: cameras and capture devices, SDI inputs (Blackmagic DeckLink / UltraStudio), NDI inputs (NDI Input Discovery, static NDI IPs, NDI Receive Groups), AirCast Receiver (AirPlay) as video + audio input (18), live video on the Video Input layer; video input can fill shapes; custom thumbnails; audio source assignment per input.
- Audio inputs with Auto On/Auto Off, mode and volume actions, input monitoring.
- Permissions article for camera and microphone on macOS.

### Text styling and themes/templates
- Themes, alternate themes, Maintaining Text Attributes (bold/underline/builds preserved across themes), gradient and media fills, Advanced Text Fill Options, drop shadow, line fills fit text width, tab/list formatting, line spacing, character spacing, 10+ built-in interface languages for text (OS-driven).
- Playlist Templates, Look Transitions, Clear Groups (custom), scrolling text, Current/Next text.

### Transitions and animations
- Global transitions per layer and per theme; Look transitions; slide builds; Text Animations (22); background effects; media transitions with duration; video transitions; PowerPoint transitions and simple animations imported.

### Audience output and multiple screens
- Screens vs outputs model: Screen types Single, Mirror, Grouped (wall of displays), Edge Blend. Outputs: System (VGA/DVI/HDMI/DisplayPort), Blackmagic (SDI), NDI (virtual), Syphon (Mac only), Placeholder.
- "Up to 8 unique outputs" advertised; DeckLink Duo2 up to 4 outputs, Quad2 up to 8; video outputs recommended over graphics outputs when more than 2 outputs (support article).
- Output layers: 8 fixed layers controlled in the Looks window: Mask, Messages, Props, Announcements, Slide (incl. slide/presentation background colour), Media, Video Input, Screen Color. Audio is a separate layer.
- Looks control which layers show on each screen; Look transitions; Audience Looks toolbar indicator; Announcements layer (separate presentation running at the same time; cleared on its own with the megaphone icon or F7).
- Windowed Output (18), disable screens (22; local only), Screen color, performance statistics overlay, rendering bit depth Normal 8-bit or Enhanced 10-bit, HDR (SDR / Rec. 2100 HLG / Rec. 2100 PQ; HDMI and DisplayPort only; Windows displays limited to SDR and PQ; not supported on Intel Macs, NDI or capture/streaming).
- Clear shortcuts: F1 Clear All, F2 Slide, F3 Media, F4 Props, F5 Audio, F6 Message, F7 Announcements.
- Calendar scheduling for announcement loops.
- Operator views: a multi-view of everything going in and out; a Multiviewer output can be created.
- Shortcuts: Cmd/Ctrl+1 toggle output screens, Cmd/Ctrl+2 toggle stage screens, Shift+Cmd/Ctrl+1 Edit Looks, Cmd/Ctrl+4 Edit Layouts, Option+Cmd+1 (Mac) / Ctrl+Alt+1 (Windows) Configure Screens.

### Stage / confidence display
- Stage screens (also called confidence monitors, foldback, DSMs) with own layout editor and multiviewer; layouts with linked objects: current/next slide text and group name, current/next playlist item, remaining slides, timers, clocks, messages, Planning Center Live, chords; datalinks for time, countdowns, video countdowns.
- Stage messages appear only on stage displays; Show Slide on Stage Display Only (Ctrl/Cmd+0); live screen previews of audience output; stage layouts changed by macros or Network Link; Current/Next Text.

### Remote control and mobile apps
- ProPresenter Remote (iOS App Store, Android Google Play package `com.renewedvision.propresenterremote`, also on Apple Silicon Macs; requires ProPresenter 20+; included with active subscriptions): Presentation tab with Library and Playlist views, Clear options, Timers, Messages, Props, and More (Audio Bin, Stage layouts, Looks, Macros, Settings); connect automatically from "Available Connections" or by IP/port/password. No technical limit on remote connections is stated.
- ProPresenter Remote Classic for versions ≤ 20; separate control and observe passwords.
- ProPresenter Control: browser remote (control.propresenter.com or View menu offline copy) via IP and port (example port 1025), 7.9.1+.
- Stream Deck (Elgato) plugin; custom key mapping; MIDI control.
- Network Link: peer group of computers sharing an index-based trigger (no master); covers Library, playlists, media, show controls.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)
- NDI output (HDR not supported), virtual NDI screens, SDI output (key/fill), alpha key (premultiplied vs straight keying articles), Blackmagic DeckLink / UltraStudio cards, Syphon (Mac), custom NDI resolution, SDI/NDI audio (embedded audio; routing beyond 8 channels fixed in 21.3).
- Capture Settings: record to file (H.264/ProRes, alpha depending on hardware) or stream RTMP to one destination (Facebook, YouTube, Vimeo help links), plus Save Local Copy; Resi streaming (Resilient Streaming Protocol, stereo AAC 128 kbps 48 kHz, up to 2 audio channels); status indicator green/yellow/red; H.264 and RTMP need GPU encoder support (NVENC, AMF or Intel QSV).
- Resi (7.3+), Lyric Banner hardware (ProPresenter Lyric Banner by Formetco: LED banner ~80 lb per section; setup in a separate configuration article).
- SMPTE timecode follow in the Timeline (7.10) and a Timecode article for timecode-triggered playlists.
- OBS: no dedicated OBS integration article in the knowledge base; NDI and virtual outputs are the documented route.

### Timers and messages
- Timers and Clocks: Time of Day, Countdown to time, Timer, Elapsed time, video countdowns; Planning Center Live timers; timers on stage screens and in slides; Go To Next timers.
- Messages (audience) with tokens, Props and Messages layers separate; stage messages; Show Controls (Props, Messages, Stage, Audio, Timers, Macros).

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)
- Planning Center Services/Live; CCLI SongSelect and auto-reporting; MultiTracks; Resi; Amazing (APlay curriculum, 22); ProContent; ProDisplay export (22); Elgato Stream Deck; MIDI (system setup and ProPresenter setup, MIDI troubleshooting); DMX; CITP; AMP; GlobalCache; RossTalk (communication devices); Timecode; macros triggered by devices; HTTP/JSON API (documentation button in Settings > Network) and raw TCP socket API (one line JSON ending CRLF; fields url, method, body, chunked; response fields url, data, error); Calendar events can run macros that change Looks, stage layouts or send MIDI lighting cues.
- Macros: ordered action sequences, macro collections with icons, triggered at startup/slides/devices/other macros; Action Palette (Ctrl/Alt+C).
- Network Link between machines. API 404/response fixes in 21.4 and 22 show the focus, playlist active and playlist PUT endpoints.

### Cloud, sync and collaboration
- Cloud (22; subscription includes 50 GB shared across the organization): workspaces sync in near real time; whole workspace syncs (no partial sync); needs Presenter or Cloud Editor seat to own; smart playlists converted to standard playlists when a workspace converts; Pause Cloud Sync (1 hour, end of day, 24 hours); status popover shows workspace and sync state; Organization Owners and Admins manage storage; ProContent does not count toward storage; screen/output configuration is per computer and not synced; Bibles, sign-ins and media outside the workspace are not synced.
- Seat types: Presenter (formerly "active", no watermark), Cloud Editor (22+, watermark, 2 included per subscription), Local Editor (formerly "inactive", free and unlimited, watermark).
- Workspaces (introduced in 20): multiple workspaces with a switcher; "Create New Workspace", "Upgrade Workspace" paths on first launch of 22; Local Sync removed in 22.
- Account portal: seats, devices, Bibles, admins and users.

### Import / export and backup
- Import: ProPresenter 5 and 6 data, PowerPoint (see above), SongSelect, MultiTracks, Planning Center .pro/.proBundle, text files into presentations, HEIC and other images.
- Export: ProDisplay (22); ProPresenter bundles (.proBundle) via Planning Center; Save/Export presentations and playlists; Download Manager.
- Backup: Cloud workspaces (see above) are not a full computer backup. Data migrates to a new machine via a documented process ("Migrating ProPresenter Data to a New Machine").
- ProPresenter 6 data migration articles exist for same and different computers.

### App, settings and languages
- Menu structure: ProPresenter (Settings Cmd/Ctrl+,), File, Edit, View, Presentation, Screens, Window, Help; Action Palette, Media Bin, Calendar, Timers, Messages, Props, Stage, ProContent, Planning Center views.
- Settings tabs include General, Screens, Import, Network, Integrations, Account; Network tab enables ProPresenter Control, Remote, Network Link and the API; update channel (Release/Beta).
- Interface languages follow the OS: English, Spanish, Portuguese, French, German, Korean, Russian, Norwegian, Simplified Chinese, Czech (support article lists ten but says "eight"). Windows: Settings > General "Preferred Language" menu (restart required). Others can be requested.
- Spell-check on by default; Find My Mouse; Warning Signs; Recording ProPresenter screens; Logo option removed in 22 ("How to Clear To A Logo" article exists).
- Helper Tool: installed on first launch (asks for an admin password); used for Bibles, registration, support data.
- Languages listed per OS; Windows requires the .NET Desktop Runtime ("You must install .NET Desktop Runtime to run this application" error article).

### Licensing and pricing
- Subscription only for new users (since 17, July 2024). US$29/month or US$289/year for seat 1 (vendor page shows "US$24.08/mo billed annually"); annual seats 2–4 are US$189 each; seats 5–10 US$149 each (totals: 2 seats US$478, 3 seats US$667, 4 seats US$856, 5 seats US$1,005, 10 seats US$1,750); 10+ seats custom; the product page says "Enterprise pricing for 11+ seats". Monthly plans get no volume discount. Cancelling ends access at period end; new users who never had ProPresenter+ lose access entirely.
- 14-day free trial (the page also says "$0 trial"); free watermarked download.
- Legacy ProPresenter+ users: migrate to US$239/year per seat or US$579/year Campus (discount lasts while the subscription is kept). Campus licence no longer sold. If they cancel, they keep the last version released up to their ProPresenter+ expiry. ProPresenter 6 users who never moved to 7 are not eligible for legacy pricing.
- Cloud storage: 50 GB included; upgrades 200 GB US$5/mo or US$49/yr, 1 TB US$14/mo or US$149/yr, 3 TB US$24/mo or US$249/yr; auto-upgrade after 30 days over quota.
- Extra Cloud Editor seats: US$5/month or US$29/year each (two included).
- Related paid products: ProContent Premium US$199/year plus US$99 first-time fee; Bibles US$15 each per computer; ProScoreboard US$2,500 one-year subscription per machine; ProVideoPlayer US$999 single licence per machine; ProDisplay first screen free for the first year, then US$19/month or US$149/year per screen (tiers 1–9 US$149, 10–49 US$125, 50–99 US$105, 100+ custom).
- Prior pricing: Church Visuals states the previous upfront cost was US$399 per seat; ProPresenter+ was US$189 (seat) / US$469 (campus) per year in July 2024 (blog).
- Short-term licences for events and camps are mentioned (Church Visuals).

## Tech stack

### Confirmed
- **Operating systems.** From the vendor support articles: version 22 supports macOS 27 Golden Gate, 26 Tahoe, 15 Sequoia, 14 Sonoma and Windows 11 and 10. The current minimum page says macOS 14 (Sonoma) minimum, macOS 26+ recommended; Windows 10 version 1903 (build 18362) minimum, Windows 11 recommended. Earlier versions: 21.4 on macOS 13–26; 19: macOS 13–15; 18: macOS 12–15; 17: macOS 12–14; 7.15–7.16.3: macOS 12–14; 7.0–7.9.2: macOS 10.14.6–12.5.1. Windows has required Windows 10 1903+ since 7.0.
- **Hardware.** Apple Silicon Macs (M1 and up) recommended; HDR/enhanced bit depth not supported on Intel Macs; Windows 11 with Intel i5 or equivalent for one HD output; Intel i7/i9 (or AMD equivalent), 16 GB RAM and dedicated 8 GB GPU for 4K single output; dedicated GPU recommended for >4 HD screens (except Apple Silicon). Internet required only to install, register, verify subscription and update.
- **Languages and frameworks (job postings).** Windows Software Engineer posting: "C# and WPF", C# interop with C/C++, OpenGL/DirectX rendering; a Chicago-area listing names Windows App SDK, WinUI, XAML. macOS posting: Swift, Objective-C, SwiftUI, AppKit, Xcode, XPC, C/C++, OpenGL, Metal. Core Software Engineer postings: modern C++ and Rust ("Develop and enhance infrastructure using Rust and C++"), actor frameworks, async/await, low-level rendering. Senior Render Engineer posting (3 Jul 2026): C++ primary, OpenGL, Metal, DirectX, FFmpeg, AAC, ProRes, H.265, MPEG-DASH, HLS, SRT; Windows, macOS and Linux; rendering described as "the cornerstone of all our products". Web/mobile postings: React, Next.js, React Native, TypeScript, WebSockets/WebRTC, Node.js; a staff web role names PHP, React, TypeScript, MySQL. The vendor describes ProPresenter as "a technically complex, real-time rendering application that runs on macOS and Windows".
- **.NET.** A support article reports the Windows error "You must install .NET Desktop Runtime to run this application" and links the .NET 8.0 download page (the article does not name the required version).
- **Rendering and outputs.** macOS uses Apple's Metal (7.4 notes); Windows ships DirectX/OpenGL per the job postings; all content composited on the GPU (support article); NDI, SDI (Blackmagic DeckLink/UltraStudio), Syphon (macOS only), HDMI/DisplayPort/DVI/VGA through OS display outputs; HDR Rec. 2100 HLG/PQ; 8-bit or 10-bit rendering; "ProPresenter Helper" processes on Windows (support article titles reference helper processes failing to stop and slide triggering).
- **Video/audio.** H.264/H.265 hardware decoding on macOS (7.10); H.264 recording and RTMP depend on GPU encoder support: NVIDIA NVENC, AMD AMF, Intel QSV; ProRes and HAP supported; audio mp3/aac/WAV; stereo AAC 128 kbps 48 kHz for Resi.
- **Networking for remotes and API.** Local-network control through the Network tab: enable network to get an IP and port (example 1025); HTTP/JSON API with documentation in Settings; raw TCP socket API with CRLF-terminated JSON lines; Remote and Control over the same local network; Network Link by IP/port with macOS "Local Network" privacy permission; NDI over Ethernet.
- **Storage.** Local "workspace" containing library, playlists, media, themes, macros; Cloud workspaces synced to a vendor service with per-organization 50 GB+ storage. The vendor warns against keeping ProPresenter files inside iCloud Drive, Google Drive, OneDrive or Dropbox folders.
- **Packaging / updater.** Downloadable installers per platform; in-app update box with Release/Beta channels; Windows needs .NET Desktop Runtime; "Helper Tool" installed on first launch with admin credentials (macOS); Mac bundle id `com.renewedvision.propresenter` (from a third-party listing URL path). Downgrading from 22 has a documented procedure.
- **Cloud backend.** A Renewed Vision account/portal with seats, storage tiers and workspaces; implementation not published.

### Inferred
- **Shared C++ core with native UI shells.** Postings for Rust/C++ "core" engineers alongside macOS (Swift/AppKit/SwiftUI) and Windows (C#/WPF, WinUI) roles, plus the 7.0 claim of rewriting both platforms "from the ground up for platform parity" and a 64-bit native Windows build, suggest a shared cross-platform engine with separate native UI layers. The sources never state this architecture directly.
- **Rust adoption.** The Rust core-engineer posting (removed Aug 2026) suggests Rust is used or being introduced in newer infrastructure, but no release note names it.
- **Database.** No source names a database engine for the local library; it is plausibly files plus indexes. Cloud sync of a "whole workspace" suggests file-based syncing rather than record-level sync. Unverified.
- **Cloud backend.** Account portal and Cloud likely run on vendor-hosted infrastructure; the web job posting lists PHP/React/TypeScript/MySQL for web properties, but it is not tied to the Cloud service.
- **Remote apps.** The Remote app is a React Native app inferred from the React Native posting and a single package name for iOS/Android/Mac; the postings do not say Remote is built with it.
- **Video playback.** FFmpeg appears in render-engineer postings, so decoding for codecs without hardware support may use it; no release note names a decoding library.

## Sources

- https://renewedvision.com/propresenter
- https://renewedvision.com/propresenter/release-notes/
- https://renewedvision.com/propresenter/download
- https://renewedvision.com/propresenter/all-features
- https://www.renewedvision.com/about-renewed-vision
- https://renewedvision.com/blog
- https://www.renewedvision.com/tags/propresenter-7
- https://renewedvision.com/tags/propresenter
- https://renewedvision.com/tags/updates
- https://renewedvision.com/blog/propresenter-7-from-renewed-vision-now-available
- https://renewedvision.com/blog/propresenter-7-1-the-live-stream-update
- https://renewedvision.com/blog/propresenter-7-2-live-stream-audio-made-easy
- https://renewedvision.com/blog/propresenter-7-3-propresenter-meets-resi
- https://renewedvision.com/blog/propresenter-7-4-hello-world
- https://renewedvision.com/blog/propresenter-7-5
- https://renewedvision.com/blog/propresenter-7-6
- https://renewedvision.com/blog/propresenter-7-7
- https://renewedvision.com/blog/propresenter-7-8
- https://renewedvision.com/blog/propresenter-7-9-release
- https://renewedvision.com/blog/propresenter-7-10/
- https://renewedvision.com/blog/propresenter-6-takes-center-stage-passion-2016-christian-conference
- https://renewedvision.com/blog/whats-new-in-propresenter-22
- https://renewedvision.com/blog/propresenter-is-now-available-as-a-subscription
- https://www.avnetwork.com/news/renewed-vision-releases-propresenter-7
- https://www.24-7pressrelease.com/press-release/493406/renewed-vision-launches-latest-major-update-to-industry-leading-software-propresenter
- https://www.24-7pressrelease.com/press-release/481494/renewed-vision-releases-propresenter-75
- https://www.filehorse.com/download-propresenter/old-versions/
- https://mac.filehorse.com/download-propresenter/old-versions/
- https://churchvisuals.com/article/the-evolution-of-propresenter
- https://churchvisuals.com/article/propresenter-moves-to-a-subscription-model
- https://covchurch.org/2012/07/25/olympics-venues-use-npu-grads-software-company/
- https://www.macrumors.com/2008/01/16/renewed-vision-creates-a-display-with-provideoplayer-propresenter/
- https://propresenter7.com/propresenter-current-version-and-release-history/ (third-party, treated as unverified)
- https://learn.renewedvision.com/propresenter (redirects to the support KB)
- https://support.renewedvision.com/hc/en-us/categories/360001071753-KnowledgeBase
- https://support.renewedvision.com/hc/en-us/sections/360002412274-ProPresenter (pages 1–6)
- https://support.renewedvision.com/hc/en-us/sections/360002436013-Legacy-ProPresenter
- https://support.renewedvision.com/hc/en-us/sections/360002436033-Mobile-Apps
- https://support.renewedvision.com/hc/en-us/articles/35579747176083-Renewed-Vision-Pricing-and-Renewal-Process
- https://support.renewedvision.com/hc/en-us/articles/31800299361427-ProPresenter-Subscription
- https://support.renewedvision.com/hc/en-us/articles/360042186713-What-are-the-minimum-system-requirements-for-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/360011789833-What-are-the-minimum-system-requirements-for-older-versions-of-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/55683662214675-Which-Operating-Systems-Does-Each-ProPresenter-Version-Support
- https://support.renewedvision.com/hc/en-us/articles/10589582923027-ProPresenter-6-End-of-Life-Frequently-Asked-Questions
- https://support.renewedvision.com/hc/en-us/articles/23670309528467-What-is-a-Helper-Tool
- https://support.renewedvision.com/hc/en-us/articles/40118232923923-Troubleshooting-a-NET-Error-in-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/360058902173-What-file-types-work-with-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/31606866768147-TCP-IP-Connections-with-ProPresenter-API
- https://support.renewedvision.com/hc/en-us/articles/6024791423763-Connecting-to-ProPresenter-Control
- https://support.renewedvision.com/hc/en-us/articles/42892551789843-How-to-Connect-the-ProPresenter-Remote-App
- https://support.renewedvision.com/hc/en-us/articles/43051104879379-ProPresenter-Remote-App-Interface
- https://support.renewedvision.com/hc/en-us/articles/43163349444755-ProPresenter-Remote-Classic
- https://support.renewedvision.com/hc/en-us/articles/13634000690323-ProPresenter-Output-Layers
- https://support.renewedvision.com/hc/en-us/articles/45240760314003-Using-HDR-in-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/55701696829715-Getting-Started-With-Cloud-in-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/45519344429587-Best-Practices-for-ProPresenter-Cloud
- https://support.renewedvision.com/hc/en-us/articles/56274782609427-ProPresenter-Seat-Types
- https://support.renewedvision.com/hc/en-us/articles/45377042213011-Importing-PowerPoint-files-Natively-within-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/54342607234451-Media-Bin-Overview
- https://support.renewedvision.com/hc/en-us/articles/34512245702035-Media-Import-Presets-in-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/54346597579027-What-Is-A-Smart-Playlist
- https://support.renewedvision.com/hc/en-us/articles/55087512188947-Using-Timelines-in-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/55789101197587-How-to-Use-Video-and-Audio-Stream-Actions-in-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/55626795390867-Using-the-Calendar-in-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/360041879173-Screen-Configuration-in-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/360041879993-What-s-the-Difference-Between-Screens-and-Outputs
- https://support.renewedvision.com/hc/en-us/articles/360053271833-Graphics-vs-Video-Outputs
- https://support.renewedvision.com/hc/en-us/articles/360049229013-Streaming-a-ProPresenter-Screen-to-An-RTMP-Server
- https://support.renewedvision.com/hc/en-us/articles/360058942613-Setting-up-Resi-Streaming-in-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/360052024413-Why-can-t-I-record-to-H-264-or-use-RTMP-Live-Stream
- https://support.renewedvision.com/hc/en-us/articles/360042123293-Keyboard-Shortcuts-in-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/4412193892627-Network-Link
- https://support.renewedvision.com/hc/en-us/articles/360060742733-Using-ProPresenter-7-in-Different-Languages
- https://support.renewedvision.com/hc/en-us/articles/33122394289043-Bible-Translations-Available-for-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/38675816653843-Setting-Up-Your-ProPresenter-Lyric-Banner
- https://support.renewedvision.com/hc/en-us/articles/360041809953-The-Announcement-Layer
- https://support.renewedvision.com/hc/en-us/articles/4402663090323-Using-Macros-in-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/360041815033-SongSelect-and-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/4408670102419-Using-Planning-Center-with-ProPresenter
- https://support.renewedvision.com/hc/en-us/articles/360011789813-YouTube-and-ProPresenter
- https://builtin.com/job/windows-software-engineer/3959982
- https://builtin.com/job/macos-software-engineer/3966268
- https://builtin.com/job/core-software-engineer-rust/3958688
- https://builtin.com/job/core-software-engineer-c/3957558
- https://builtin.com/job/software-engineer-react-next-js-react-native/8659395
- https://jobgether.com/offer/6a4702bbac00a71a5a7793b7-senior-render-engineer-rendering-metal-directx-opengl-ffmpeg
- https://www.g2.com/products/renewed-vision-propresenter/reviews
- https://www.capterra.com/p/170172/ProPresenter/reviews/
- https://www.espinoinsurance.com/video/HQHZUnQalqG/ProPresenter-just-got-more-expensive-and-now-its-a-subscription.html
