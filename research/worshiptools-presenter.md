# WorshipTools Presenter

Presenter by WorshipTools (earlier sold as Worship Extreme) is a desktop church presentation application for Windows and macOS, with a beta/legacy Linux build, that shows song lyrics, Scripture, slides and media on audience, stage and stream outputs. It is one of five apps in the WorshipTools suite (Presenter, Planning, Charts, Community, Rehearse), all tied to one cloud account. The vendor site names the owner as "A SESAC Music Group Company" with a "© 2015-2026 WorshipTools" footer. The app stores list the developer as Blue Circle Lab LLC, and the company is US-based (the exact city is not confirmed by any official page). Presenter is free forever on macOS and Windows with a capped feature set (15 items per service, 500 MB cloud storage, 10 users); the Pro plan costs $19/month and the Pro Plus plan $29/month (USD, per the vendor pocket guide). The first release year is not stated by any source I could read. The vendor's copyright range begins in 2015, and the oldest dated item I found is the Presenter Remote iOS app (January 2021); the official change log starts at version 2022.1.3 (February 3, 2022). The current stable version is 2026.1.14, released November 30, 2026; the 2026 line left beta on August 31, 2026 (2026.1.0). Researched on 2026-12-02 from the official site (product, pricing, docs, change log, forum threads, careers, licensing pages), the App Store listing for Presenter Remote, faith.tools, Nerdisa, El Roi Digital and Wikipedia (SESAC). Reddit, Capterra, Softpedia and Google Play could not be read.

## Development history

The official change log (https://www.worshiptools.com/en-us/presenter/download/change-log, 18 pages, about 130 entries) is the main source. Versions use a year.minor.patch scheme. Before 2022.1.3 there is no public record I could find. Beta builds are listed with a `-beta.N` suffix in the same log. Dates below are as printed in the log.

| When | Version | What landed |
|---|---|---|
| 2015 (copyright start) | not documented | The vendor footer reads "© 2015-2026". No release notes, product page or press item from this period were readable. The product was then called Worship Extreme. |
| Jan 2021 | Presenter Remote 1.0 to 1.3 (iOS) | The Presenter Remote iOS app first appears (1.0 on 01/13/2021, 1.2 "brand new Presenter Remote" on 02/04/2021, 1.3 on 02/16/2021 with a "Simple View" and Bluetooth pedal support). |
| Mar 2021 to Dec 2021 | Remote 1.4, 1.5 (iOS) | Miscellaneous fixes and improvements (03/30/2021, 12/14/2021). |
| Feb 3, 2022 | 2022.1.3 | First entry in the change log. Adds "lines per slide" and a default SongSelect key; fixes cue thumbnails and slide count. |
| Mar 2022 | 2022.1.5, 2022.1.6; Remote 1.6 | Fixes for PowerPoint thumbnails on macOS 12.3, Google auth, YouTube, PowerPoint order. Presenter Remote release notes (03/29/2022 and 04/27/2022) read "Worship Extreme is now WorshipTools!", the only dated trace of the rename. |
| May 2022 | 2022.1.7, 2022.2.5, 2022.2.6, 2022.2.7 | Google Slides access fix. Quick Scripture slide creation added (2022.2.5, May 20). Linux AppImage and full-slide stage display fixes (2022.2.6). Quick Scripture backgrounds, output-screen fallback, accent-insensitive song filter, Quick Scripture on the stage display (2022.2.7). |
| Jun 2022 | 2022.2.8, 2022.2.10 | ChromeOS screen fix. Song tags added; Hungarian and Ukrainian UI languages. |
| Jul to Aug 2022 | 2022.2.11 to 2022.2.16 | Offline launch fix; realtime service resilience; lines-per-slide and HTTPS/SSL fixes; log-file location option; CCLI API routes changed; Bible accordion. |
| Sep to Oct 2022 | 2022.3.0, 2022.3.1 | A "Still" media store and MIDI change (Sep 16). Native Mac ARM (M1) build and token encryption (Oct 4). |
| Nov to Dec 2022 | 2022.3.2, 2023.1.1 | Template purchase and video duration fixes; Music Stand key handling; batch convert; Google Slides cache setting; macOS Ventura font fixes; cloud storage warnings; YouTube related-videos change; media filter by type. |
| Jan to Mar 2023 | 2023.1.2 to 2023.1.5 | Advance from the last Google Slides slide; ProPresenter 7 and XML Bible importer fixes; connection-status indicator, XML Bible import and a PowerPoint display-scale check (2023.1.5, Mar 21). |
| Apr to May 2023 | 2023.1.6 to 2023.1.9 | Default Bible template synced to cloud; Google Slides advancing fix; Windows font loading fix; regional datacenters for the companion apps (2023.1.9, May 22). |
| Jun to Aug 2023 | 2023.2.0, 2023.2.1, 2023.3.0 | "Cue Lists" renamed "Services" (Jun 20). New permission levels; deprecated Twitter feature removed (Jul 5). Alphabetical slide templates, cancellable failed uploads, ProPresenter 6 importer fix (Aug 23). |
| Oct to Nov 2023 | 2023.3.1, 2023.3.2 | Screen-template override fix; lyric reflow fix; offline mode when the connection fails (Nov 2). |
| Mar 2024 | 2024.1.0, 2024.2.0 to 2024.2.2 | Editors can install Bibles; ProPresenter 7 import improvements; default-background sync; font list cache; Google Slides in-app picker with cached auth (Mar 14). PowerPoint custom fonts; Google Slides thumbnail and shared-drive fixes; "Loading libraries" hang fix (Mar 22 to 28). |
| May to Aug 2024 | 2024.3.2, 2024.3.3 | ProPresenter 7 import order fix; skipped Google Slides labeled "skipped"; Google Slides picker limited to selected presentations. |
| Nov 2024 to Feb 2025 | 2024.3.4, 2024.3.6, 2025.1.0 | Long-session connection timeout fix; mobile stage display text-only slide fix; CCLI/SongSelect false error fix, media import error reporting, PowerPoint launch option change (Feb 13, 2025). |
| Jun 26, 2025 | 2025.1.1 | Remote app communication improvements. Last release of the "Presenter 2025" line, still offered as "Legacy Presenter" (Windows 32/64-bit, macOS Intel/Apple Silicon, Linux AppImage). |
| Apr 2, 2026 | 2026.1.0-beta.0 | First beta of the rebuilt 2026 Presenter: new Slide Editor, copyright/CCLI editing on slides, Google Slides import, template type changes, window persistence, drag-and-drop. |
| Apr 8 to Apr 29, 2026 | 2026.1.0-beta.1 to beta.7 | PowerPoint import under Slides; slide editor work; resizable notes; Scripture list view; unlink Loop Connect songs; song key editing; service type sync; PDF import (Mac); XML Bible abbreviations. |
| May 2026 | 2026.1.0-beta.8 to beta.11 | Slide notes for imported slides; auto text size; countdown display; Google Slides resync and PowerPoint launch; folder image import; stage display messages; song order sections; bulk slide delete; service printing; song search by license number; import from other software. |
| Jun 2026 | 2026.1.0-beta.12 to beta.19 | More resolutions; bulk edits; IT, KO and PT UI languages (beta.14, Jun 4); import progress footer; stage display chord and lyric colors; bulk transition times; Linux (x64) build (beta.16, Jun 15); bulk Auto-Advance; CCLI linking (beta.19, Jun 29); hotfix for Google authentication changes (beta.18). |
| Jul 2026 | 2026.1.0-beta.20 to beta.24 | EasyWorship import and French UI (beta.20, Jul 7); custom resolution picker; SongSelect Lyric Video support and automatic title slides (beta.23, Jul 20); custom resolutions, looping media in the slide editor, MP4 conversion on import (beta.24, Jul 27). |
| Aug 2026 | 2026.1.0-beta.25 to beta.32 | Countdown screen selection; skip unavailable items in auto-advance; Loop Connect timing by tempo; automatic external monitor setup; fullscreen Spaces on macOS; tagged media import; Russian translation (beta.32, Aug 25). |
| Aug 31, 2026 | 2026.1.0 | Stable release of the 2026 Presenter. The log describes a new UI, SongSelect Lyric Video support, Scripture Autoflow, Loop and Loop Connect imports, MIDI in/out, NDI output and stage display chords and notes. Adds a lyric paste tool, Loop Connect section matching, Scripture name search, copyright sizing, Keynote detection. |
| Sep 2, 2026 | 2026.1.1 | Arrow-key navigation in the slide thumbnail tray; Remote app performance fix. |
| Sep 14, 2026 | 2026.1.2 | Song tags from Live View; composed-character search; automatic video codec conversion; Stage Display app shows thumbnails, text and media; MIDI velocity messaging. |
| Sep 21, 2026 | 2026.1.3 | More reliable large uploads; stage display auto-reconnect; Google Slides hidden state; simple Loop Connect lyric editing and section trimming; NDI reliability; MIDI numeric values; one template for all Scripture items. |
| Sep 28 to 30, 2026 | 2026.1.4 to 2026.1.6 | Text outlines; stage display Next Slide label color; looping Quick Scripture videos; window management for disabled/NDI screens; slide label fixes on the stage display. |
| Oct 5, 2026 | 2026.1.7 | SongSelect lyric videos with tempo and key changes; slide editor border radius; Loop Connect next-track selection. |
| Oct 11, 2026 | 2026.1.8 | Fixes only: Loop Connect delayed lyrics, slide display and media scrubbing stability, media crossfades. |
| Oct 20, 2026 | 2026.1.9 | ChordPro as numbers (Nashville style) and standard # and b notation; Quick Scripture uses the stage display template; lyric videos in bulk auto-advance. |
| Oct 26, 2026 | 2026.1.10 | Loop Connect override and resume; empty lyrics support; countdown can continue past zero; separate foreground and background transition times; fix for a small main output window. |
| Nov 2, 2026 | 2026.1.11 | NDI transparent backgrounds; Auto-Advance cancel and resume; Loop Connect options to disable start/end slides; track types in Loop Community imports; consolidated lyric sections in print. |
| Nov 11, 2026 | 2026.1.12 | Print group header styling; "fill entire slide" layer button; faster video thumbnails; Presenter Remote reconnection; macOS camera and microphone permission fix for Live Video; countdown reset fix. |
| Nov 16, 2026 | 2026.1.13, 2026.1.13-beta.0, 2026.1.14-beta.2 | Imported songs use the default template; stage display option to use slide text when notes are empty; daylight-saving time zone update; the Remote Stage Display app receives a video stream of the existing display (beta builds). |
| Nov 30, 2026 | 2026.1.14 | Song key shown in the Notes/ChordPro panel; fewer brief black screens on fast transitions; video scrubbing and slide rendering performance; Media service items no longer loop by default; the Free plan's 15 service item limit (group headers excluded) is now enforced. |

### Patterns

- Cadence: the 2022 to 2025 line shipped roughly 3 to 6 releases a year, mostly small fixes (Google Slides, PowerPoint, ProPresenter and XML Bible importers). The 2026 line shipped 33 betas between April 2 and August 25, then 15 stable releases (2026.1.0 to 2026.1.14) in 13 weeks, a little more than one a week.
- Two product lines: "Presenter 2025" (2025.1.1, last release June 26, 2025) is kept as "Legacy Presenter" with its own docs tree, while the 2026 line has a new UI, new Slide Editor and a different set of docs.
- Beta channel: beta builds are announced in the same change log with `-beta.N` suffixes; the 2026 line had a public beta from April to August 2026. Third-party sources describe the beta as "promoted" before it left beta.
- Direction: moves from a cue-list/cloud-library tool toward live-production features (NDI, MIDI in/out, Scripture Autoflow, lyric videos, Loop Connect, stage display chords and notes, printing, bulk editing).
- Recurring fixes: Google Slides and PowerPoint/Keynote import, stage display rendering, media scrubbing and transitions, Remote app connection, NDI and display window handling, Windows fonts.
- Renames and ownership: "Cue Lists" became "Services" (2023); Worship Extreme became WorshipTools (announced in the Remote app notes in March and April 2022); the site footer says "A SESAC Music Group Company". SESAC owns CCLI (Wikipedia: "SESAC owns CCLI"). I found no source dating or describing when the company joined SESAC Music Group.
- Features removed: the Twitter integration (2023.2.1, 2023.3.0).
- Pricing: no dated pricing history is public. One third-party listing (Toolradar) gave Pro Plus as $39/month under the old name; the vendor pocket guide and Capterra list $19 and $29. In 2026.1.14 the Free plan's 15-item limit began to be enforced in the app.
- Platforms: Linux was offered in the 2022 to 2025 line (AppImage), is listed as "Linux (x64) build" in 2026.1.0-beta.16, and the current download page offers macOS (Apple chip), macOS (Intel chip) and Windows. A Linux entry exists under Legacy Presenter. Forum posters in January and February 2025 said the Linux link was hard to find and worried support would be dropped.
- Controversies: none found in readable sources. A Presenter Remote iOS rating of 2.4/5 from 9 ratings includes recent reviews saying a Presenter update broke the app (no year shown on the page).

## Features (current version)

Version 2026.1.14. Plan notes: Free, Pro ($19/month) and Pro Plus ($29/month). Items marked Pro or Pro Plus need a paid plan. Where the vendor pages do not state a tier, that is said.

### Service planning / playlist
- A service is called a "Service" (named "Cue List" before June 2023). Each has a date, optional title, tags and a Service Type. Extra times on the same day can be added with "+Add Time" and inherit all items.
- Service item types: Blank, Song, Scripture, Slides, Media, Web Page.
- Media source choices: Media from your library, Web video (YouTube or Vimeo URLs only), Video feed (a live connection to another video source), Color or gradient, Inherit from previous service item, plus SongSelect Lyric Video.
- Every item has Settings for Transition time, Audio and a Stage Display template override.
- Group headers: created with F3 or from the service pane; they do not stay nested after dragging, can only be renamed, and are removed by right-click. Headers do not count toward the Free 15-item cap.
- Service Types: default is "Sunday Morning". Free allows only one; Pro allows 5; Pro Plus unlimited (Planning data, per the pricing page). Free: unlimited services, 15 items per service; Pro and Pro Plus: unlimited items per service.
- Auto Advance: Slides and Media items only. Media with source "Media from your library" or "Color or gradient"; Slides with any background. "Go to" dropdown plus a delay in seconds or minutes; loop back to the first auto-advance item; clock icon on the thumbnail. Bulk auto-advance, cancel and resume, and skipping unavailable items were added in 2026 betas.
- Full Service Scroll and a Text Slide View are listed on the What's New page.
- Print services (added in 2026.1.0-beta.11): lyric sections can be consolidated and group header styling is configurable.
- Services can be duplicated; undo works in the editor.
- Planning (separate app, same account): drag-and-drop service order with timings, volunteer scheduling, automatic reminders, tracking of acceptances, and real-time sync of changes into Presenter and Charts.
- Service history: Free 6 months, Pro 2 years, Pro Plus 10 years. Message history: Free 3 months, Pro 1 year, Pro Plus 10 years.

### Songs and lyrics
- Add a song by "+ Add Song": from the library, from CCLI SongSelect, from Loop Community, or "+ Create a new song" (title required; artist, key, template optional).
- Song Editor: slides in a left panel; break with the "+" button or Alt+Enter at the cursor; apply a Song Template to all slides (removes per-slide customization) or remove it to edit slides individually; a lyric paste tool was added in 2026.1.0.
- Lines per slide: set per import or as a default maximum in Settings. Line breaks can be readjusted.
- Song Slide Labels: defaults Chorus, Bridge and Verses 1 to 4, each with a color and a keyboard shortcut; editable under Settings, Song, Song Slide Labels. Labels are foreground elements shown on song slides, with more label options added in 2026 betas.
- Song order: default import order; a custom default order at song level; or a named order per service item ("New Order" in the ORDER toolbar, "Add all slides", "Save Orders").
- Song tags (2022.2.10) and tag search; search ignores accents and handles composed characters; search by license number (2026.1.0-beta.11); sort by key.
- Bulk delete of songs; empty lyrics supported.
- Song keys: editable per item; song key shown in the Notes/ChordPro panel (2026.1.14).
- Copyright: copyright text with a Church Copyright License number can be placed on song slides with a configurable font, size and position.
- Copying songs from other programs: see Import/export.
- Song usage: automatic CCLI reporting (see Integrations).

### Chords and music
- Songs imported from SongSelect or Loop Community with ChordPro data put chords in Slide Notes. Chords show on the stage display only if the template has the layers "Current Slide: Notes" and "Next Slide: Notes".
- SongSelect Premium is required for chord data, and the docs say not all chord sheets are available.
- Changing a song's key transposes the chords in Slide Notes and on the stage display. ChordPro can be displayed as numbers (Nashville style, 2026.1.9) and with standard # and b notation.
- Charts (separate app): chord charts and sheet music on iOS, Android and the web; transposition and capo; Nashville numbers; ChordPro editor; import from SongSelect, Loop Community and custom PDF; annotations; Bluetooth page turning; metronome; print. Per the pocket guide, Charts also takes PraiseCharts and custom ChordPro.
- Rehearse (separate app): built-in song library with multitracks, up/down mixes, loops, tempo control, click and cue tracks.
- Loop Connect: connect Loop Community's "Prime" app and Presenter. Presenter lists Prime devices; an import brings a Prime setlist in as songs with timing; the featured pitch is "Import a setlist. Get finished slides." A choice of lines per slide is offered. Options include override and resume, section trimming, disabling start/end slides, lyric timing by tempo, and a high-latency warning.

### Bible / Scripture
- 45+ Bibles are built in on all tiers (pricing page). The docs list 32 free Bibles in 17 languages, including English ASV, KJV and WEB, and 24 paid Bibles in 8 languages (e.g. ESV, NIV, NKJV, NLT, NASB 1995 and 2020, NRSV, CSB, AMP, TPT, CEB, plus Dutch, German, Korean, Portuguese and Spanish editions). Paid Bibles are bought on the account page and installed per computer.
- Scripture items: passage lookup, translation, slide break setting, verse numbers on or off, "Select Verses" and a template override. "Apply to all Scripture items in this service" is offered.
- Quick Scripture: type a reference in the Scripture menu, pick a template and background, click a slide to project; stage display can show it.
- "Create Slides" turns a passage into a Slides item. Scripture Autoflow is listed as a 2026 feature. Search works by book name, Roman numerals and chapter:verse ranges.
- Custom Bibles: only XML Bibles (.xml) can be imported (Settings, Bibles, "+ Import XML Bible"); the docs point to the public Zefania-style collection on SourceForge and say the file format has no standard. After import, a download button uploads it to the cloud for other computers.
- Scripture copyright text appears on slides; text color is configurable.

### Slides and presentations (PowerPoint/PDF/Keynote)
- Slide Editor (rebuilt in 2026): layers of Text, Rectangle and Media (motion background or image); drag to move and resize; duplicate; slide notes; slide labels; auto text size; text outlines; color picker; border radius; "fill entire slide" layer button; custom resolutions and a default resolution setting.
- Slide templates: custom slide templates (Type "Slide"); one free slide template per month on Free and Pro; unlimited on Pro Plus.
- PowerPoint and Keynote import: requires PowerPoint (or Keynote on macOS) installed. Imported presentations become static images, and animations, transitions and embedded media are lost. "Launch with PowerPoint" (documented as Windows only) launches PowerPoint when the item fires. On macOS, Settings, Defaults, PowerPoint Import can select Keynote to make thumbnails. Notes are imported for imported slides.
- PDF import is on Mac (2026.1.0-beta.7); the pocket guide lists PowerPoint, Keynote and Google Slides integration.
- Google Slides: import through a Google Drive picker; changes sync back with a resync; auto advance per slide with "Do nothing" or "Go back to first slide" at the end; hidden slides respected.
- Folder image import, drag-and-drop import and a "contain" default scaling were added in 2026 betas.

### Media (images, video, audio, backgrounds)
- Media Library: thumbnail and list views, tags, rename, file details, bulk download, upload and delete in list view.
- Supported types: images JPEG, PNG, GIF; video MP4 (H.264), other formats converted on import (automatic video codec conversion added 2026.1.2; MP4 conversion on import in 2026.1.0-beta.24); audio MP3, M4A, WAV; presentations (PowerPoint, Keynote).
- Backgrounds and foregrounds: motion loops and images behind lyrics; the home page shows "500+ motion loops". Free and Pro get one free motion graphic and one slide template per month; Pro Plus has unlimited motion graphics and templates (docs say "hundreds"), added through "+ Browse Pro Plus Media".
- Audio on service items: Media Library or import; multiple tracks loop by default (the "Loop audio playlist" box can be cleared).
- Web video (YouTube and Vimeo) and Web Page items; a Web Page item takes any URL, and the docs warn of video limitations.
- Loop in/out points, crossfades, separate foreground and background transition times, in/out playhead and media scrubbing exist per the change log.
- SongSelect Lyric Videos: "more than 1,500 lyric videos" per the Presenter page, searchable and tagged; adjust font, layout, background and audio (vocal) mix; tempo and key changes supported; online mode only.
- Video import at higher resolution (2026.1.0-beta.15), web video thumbnails and Media filters.

### Live input (cameras, NDI, capture)
- "Video feed" media source: a live connection to another video source; a live video feed can be a background (macOS needs camera and microphone permission, per 2026.1.12). No list of supported capture devices is documented.
- NDI is an output type (see Broadcast); I found no NDI input in the docs.

### Text styling and themes/templates
- Templates for Song, Scripture, Slides, Stage Display, Alerts and Countdowns. Three presets: Default Template, Lower Third Template, Trendy Line Template.
- Manage Templates from the gear menu; create by Name and Type; edit font size, alignment and spacing ("Advanced" letter and line spacing); text color, outline, shadow, shape background color, "Background on text lines only" (line backgrounds); presentation size set in the Template Preview.
- Template override per item and per additional screen (Song and Scripture content only); "Apply Template to all Songs".
- Fonts: system fonts, with a font list cache; Windows font fixes; custom installed fonts were reported unseen on Linux Mint 22 (forum, February 2025).
- Style guidance in docs: sans serif fonts, about two lines per slide, black default background.
- Free slide templates and motion graphics are limited to one a month on Free and Pro.

### Transitions and animations
- Transition time per service item, a default transition time in Service settings, bulk transition editing, separate foreground/background transition times (2026.1.10) and text-line background transitions.
- Auto Advance with loop (see Service planning).
- Crossfades are mentioned in the change log; no transition catalog (wipes, slides) is documented.

### Audience output and multiple screens
- Output screens: "Main Audience Output" and "Stage Display" are built in; output type is Display, Window or NDI.
- Additional screens (Pro or Pro Plus): "+ Add Screen" with a label and a type of Audience Output or Stage Display; no fixed limit, limited by connected displays; the computer's own display is excluded.
- Window output opens a window that acts like a display (the docs suggest pointing OBS at it); Main Audience Output and Stage Display cannot be Window outputs.
- Per-screen template override (Song and Scripture), e.g. "Lower Thirds: Lyrics".
- Custom resolutions, a default resolution, Display Preview, automatic external monitor setup and fullscreen Spaces on macOS (2026 betas).
- Minimum two independent video outputs for an extended desktop (three with a stage display).
- Blank slide at start and end of a service can be enabled.
- Clearing: F10 clears slide content, F11 clears background media, F12 clears all.

### Stage/confidence display
- A stage display (Pro or Pro Plus per the pricing page) shows current line, next line, chords and notes. It can be a monitor, the Stage Display mobile app, or a browser at stage.worshiptools.com (login required). Per-service-element stage display templates in Settings, Stage Display.
- Slide Notes, chords and slide labels can be shown; slide text can be a fallback when notes are empty (2026.1.13).
- Alerts show on the stage display; F9 sets or clears the stage display alert.
- Stage display auto-reconnect (2026.1.3); the Remote Stage Display app receives a video stream of the existing display (beta builds on Nov 16, 2026).

### Remote control and mobile apps
- Presenter Remote (iPhone, iPad, Android; free download; Pro or Pro Plus required to use) and Presenter Stage Display (iPhone, iPad, Android).
- Connection is through the cloud account, not the LAN: devices need internet, the same login (or a login connected to the account), and "do not need to be on the same network". No ports, pairing codes or QR codes are documented.
- iOS Presenter Remote: version 1.12, 36.6 MB, requires iOS or iPadOS 16.4+, rated 2.4/5 from 9 ratings; supports Bluetooth pedal since 1.3.
- Remote shows lyric video thumbnails, plain-text Scripture and Song content, service names, and headers.
- MIDI input also controls services (see Integrations).
- Hotkeys (13): Right arrow, Space or Page down: next slide; Left arrow or Page up: previous slide; numpad + or Down: next item; numpad - or Up: previous item; F2: new service item; F3: new group header; F6: Countdown window; F7: Alert window; F8: Media Library; F9: stage display alert; F10: clear slide content; F11: clear background media; F12: clear all. Song editor: Alt+Enter breaks a slide. Section hotkeys exist for song labels.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)
- NDI output (2026.1.0): selectable as an output type; relaunch after settings change; transparent backgrounds (2026.1.11); resolution fixes. The Presenter page calls the third output a "live-stream lyrics output (NDI)".
- Window output for capture by OBS or similar.
- Lower-third presets and per-screen template overrides support stream-over-video layouts.
- Alpha keying: NDI transparent backgrounds are in 2026.1.11; no separate SDI/key-and-fill output is documented.
- Licensing: the licensing page references CCLI Streaming and Streaming Plus licenses, which cover streaming Loop Community multitracks.

### Timers and messages
- Countdown timers: Count down (00:00:00), Count up, Countdown to Time; open with F6 or the clock icon; sent to the Main Audience Output with the screen and play icons; overlays on screen with position and size set in a Countdown template; per-countdown template (2026.1.0-beta.13); can continue past zero (2026.1.10); screen selection (beta.25).
- Alerts: Audience alert and Stage Display alert, which can be shown at once, as an overlay on screen; F7 opens the Alert window; F12 clears both. No character limit or styling controls are documented beyond the template.

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)
- CCLI SongSelect: import lyrics, chords and lyric videos; connect under Settings, Connections with a CCLI email and password (Admin users only).
- CCLI auto-reporting: reports songs used in services; covers the Copyright and Streaming licenses; data submitted "a day or two after your scheduled service"; Org Admin enables it, once for Presenter, Charts and Planning; Planning's Activity Log shows counts.
- Loop Community: import lyrics, Loop Connect with Prime (see above).
- MIDI in and out: direct USB or 5-pin MIDI, or network MIDI (Apple Audio MIDI Setup on macOS; rtpMIDI on Windows 10 and 11); MIDI learn mode, numeric values and velocity messaging; a green indicator shows a connection. The same-computer setup uses host `localhost`. The change log lists "MIDI Out" and "MIDI in/out settings".
- Planning Center: the older (legacy) docs have "Importing from Planning Center"; the current docs index does not.
- Charts, Planning, Community and Rehearse apps share the account.
- Partners listed on the site: Loop Community, SundaySounds, CCLI, WorshipFuel.
- No DMX, Stream Deck or other hardware integrations are documented.

### Cloud, sync and collaboration
- Services, songs, people, slides and media sync to the cloud account. External media files uploaded (images, PowerPoints) count against storage; services, songs, people and Presenter Slides do not.
- Storage: Free 500 MB, Pro 5 GB, Pro Plus 50 GB. Auto Sync is on by default; "Upload Media" can be turned off in Settings, Media. Over-quota accounts keep access but cannot upload.
- Users: Free 10, Pro 30, Pro Plus unlimited (users and volunteers). Pro Plus adds advanced user permissions and simultaneous Presenter sessions. Permission levels were added in 2023.2.1, with viewer-scoped users and bulk download.
- The Presenter page says multiple users can work on the same presentations at once, with real-time sync from Planning.
- Offline mode: Presenter "runs locally" once synced; you must be logged in before going offline; YouTube playback and SongSelect import are unavailable offline; sync needs a few minutes of connection.
- Unlimited installs on every tier.
- Regional datacenters for companion apps since 2023.1.9.
- Community (separate app): people database (unlimited), email (1,000 / 10,000 / 30,000 a month on Free / Pro / Pro Plus), text messaging (extra cost, US only).

### Import/export and backup
- Songs from EasyWorship (6.1 and 7; 2009 databases must be upgraded first), OpenLP (XML export), ProPresenter 6 and 7, SongBeamer (`.sng`), SongShow Plus (`.sbsong`); path is gear icon, About Presenter, "Import Song Lyrics from other software".
- Presentations from PowerPoint, Keynote, Google Slides and PDF (Mac).
- Bibles from XML.
- Media import by file, folder, drag and drop and "tagged media import".
- Printing of services and lyrics.
- Cloud sync is the only documented backup; deleting media in Presenter deletes the cloud copy. No local export format for services is documented.

### App, settings and languages
- UI languages (8 per the docs): English, German, Spanish, Ukrainian, Italian, Korean, Portuguese, French; Russian was added in 2026.1.0-beta.32. Change under Settings, General, then restart.
- Settings areas: General (language, blank slides), Screens, Service (transition, background, alert/countdown template, service types), Song, Scripture, Media, Stage Display, Connections, MIDI, Copyright Display.
- Updates: Presenter checks for updates at start; version shown under gear icon, About Presenter.
- System requirements: macOS 13+ or Windows 10+; two or more independent video outputs (three with a stage display); a reliable internet connection; recommended at least an i5, 6 GB RAM and a dedicated video card.
- Legacy docs add Chromebook installation (a Linux AppImage with a curl install command).

### Licensing and pricing
- Free forever on macOS and Windows: unlimited installs, no expiring trial, no credit card; 500 MB storage; 10 users; 15 items per service; unlimited services and songs; CCLI import and auto-reporting.
- Pro: $19/month or $195/year ("save 15%"): 5 GB, 30 users, unlimited items per service, stage display, mobile remote, multiple output screens, team messages.
- Pro Plus: $29/month or $295/year: 50 GB, unlimited users, advanced permissions, simultaneous sessions, unlimited motion graphics and slide templates.
- Prices are from the vendor's pocket guide PDF (USD); the live pricing page I could fetch shows "/mo" and "Save 15%" without amounts. Accepted cards: Visa, MasterCard, American Express, JCB, Discover, Diners Club. Plans are changed by Org Admins; downgrades take effect next cycle.
- The Presenter page says the stage display, mobile remote and multiple screens need a paid plan; the docs page for the stage display itself does not state a tier, and a third-party listing lists it as paid.
- Song licensing: the licensing page points to the CCLI Church Copyright License, Streaming and Streaming Plus licenses, and the Church Video License.
- Account is required (login) to use Presenter; the vendor says the free tier has no watermark.

## Tech stack

### Confirmed
- Desktop platforms and installers (legacy downloads page): Windows 32-bit and 64-bit `Presenter Setup 2025.1.1.exe`; macOS `.dmg` for Intel and Apple Silicon; Linux `Presenter-2025.1.0.AppImage` / `Presenter-2025.1.1.AppImage` (a forum user reported 142 MB). Native Apple ARM (M1) build since 2022.3.1. Source: legacy download page, change log, forum thread.
- OS requirements: macOS 13+ or Windows 10+ (system requirements doc). Legacy requirement via El Roi Digital: Windows 10+ and macOS 12+.
- Developer on app stores: Blue Circle Lab LLC (Presenter Remote on the App Store; faith.tools). Android package ids use the old name (`com.worshipextreme.presenterremote`, `com.worshipextreme.planning`, `com.worshipextreme.musicstand`).
- Remote and stage display connect through the cloud account, not a LAN pairing (remote docs). A browser stage display is hosted at stage.worshiptools.com. Change log items mention "socket connection", "transports", "realtime service resilience", "HTTPS/SSL" and "regional datacenters" (2022.2.13, 2023.1.2, 2023.1.5, 2023.1.9).
- Output types are Display, Window and NDI (screens doc). NDI output exists since 2026.1.0.
- MIDI in and out via USB, 5-pin or network MIDI (Apple network sessions, rtpMIDI on Windows).
- PowerPoint and Keynote are driven through automation on the host: macOS needs Automation permission under Privacy for WorshipTools; "Launch with PowerPoint" is Windows only; imported slides become static images.
- Video: MP4 (H.264) plus automatic conversion of other formats on import; macOS needs camera and microphone permission for Live Video.
- Google Slides and Drive access uses Google OAuth with a picker (change log); CCLI SongSelect uses CCLI credentials and API routes.
- Cloud: files and data stored in the WorshipTools account, with regional datacenters; Services, songs, people and slides do not count against storage.
- iOS companion app: Presenter Remote 1.12, requires iOS and iPadOS 16.4+, 36.6 MB (App Store).
- Slide model: layers with z-index and "span tags on Display" are mentioned in change log entries (2022.2.15, 2026.1.0-beta.22).
- Careers page: "No openings at this time", no stack mentioned. No installer contents or source repository are public.

### Inferred
- The desktop app is probably a Chromium-based shell (for example Electron). Reasoning: a single codebase ships for Windows, macOS and Linux AppImage, the Chromebook install path is a Linux AppImage, the Windows installer is named "Presenter Setup <version>.exe" (a naming style common to electron-builder), the slide model uses layers with z-index and span tags, YouTube and Vimeo are played as web embeds, "Web Page" items load arbitrary URLs, and the stage display also runs in a browser at stage.worshiptools.com. No page names Electron, so this stays unconfirmed.
- Output rendering is probably HTML/CSS in a window per screen, with NDI frames captured from that rendering. Reasoning: the Window output type, NDI "transparent backgrounds", per-screen templates, text-line backgrounds and "fill entire slide" layers match web rendering.
- Local storage is probably a cached copy of the cloud library, with offline use. Reasoning: the offline doc says services open the version "most recently accessed while connected", and sync needs a few minutes online.
- The realtime backend probably uses WebSocket-style transport (the log mentions sockets and transports), with the mobile apps connecting through cloud servers rather than local network discovery.
- Video playback probably uses the shell's HTML video element, which fits the H.264 MP4 requirement and the automatic conversion on import.
- Updater: the app checks for updates at start, which is probably an in-app auto-update. The mechanism is not documented.

## Sources

- https://www.worshiptools.com/en-us
- https://www.worshiptools.com/en-us/presenter
- https://www.worshiptools.com/en-us/presenter/download
- https://www.worshiptools.com/en-us/presenter/download/change-log (pages 1 to 18, via `?page=N`)
- https://www.worshiptools.com/en-us/presenter/whats-new
- https://www.worshiptools.com/en-us/presenter/legacy
- https://www.worshiptools.com/en-us/pricing
- https://www.worshiptools.com/pdf/pocketGuide.pdf
- https://www.worshiptools.com/compare/propresenter
- https://www.worshiptools.com/licensing
- https://www.worshiptools.com/careers
- https://www.worshiptools.com/en-us/docs
- https://www.worshiptools.com/en-us/docs/58-upgrade-account
- https://www.worshiptools.com/en-us/docs/173-bibles
- https://www.worshiptools.com/en-us/docs/174-extended-displays
- https://www.worshiptools.com/en-us/docs/175-overview-video
- https://www.worshiptools.com/en-us/docs/176-presenter-system-requirements
- https://www.worshiptools.com/en-us/docs/177-pr-language
- https://www.worshiptools.com/en-us/docs/178-pr-services-intro
- https://www.worshiptools.com/en-us/docs/179-slide-editor
- https://www.worshiptools.com/en-us/docs/180-quick-scripture
- https://www.worshiptools.com/en-us/docs/182-keyboard-shortcuts
- https://www.worshiptools.com/en-us/docs/183-presenter-offline
- https://www.worshiptools.com/en-us/docs/184-edit-service-items
- https://www.worshiptools.com/en-us/docs/185-service-features
- https://www.worshiptools.com/en-us/docs/186-pr-screens
- https://www.worshiptools.com/en-us/docs/187-stage-display
- https://www.worshiptools.com/en-us/docs/188-additional-screens
- https://www.worshiptools.com/en-us/docs/189-midi-mapping
- https://www.worshiptools.com/en-us/docs/190-midi-same-computer
- https://www.worshiptools.com/en-us/docs/191-pr-general-settings
- https://www.worshiptools.com/en-us/docs/192-media-library
- https://www.worshiptools.com/en-us/docs/195-manage-pr-templates
- https://www.worshiptools.com/en-us/docs/196-web-videos
- https://www.worshiptools.com/en-us/docs/197-motion-graphics
- https://www.worshiptools.com/en-us/docs/199-about-service-items
- https://www.worshiptools.com/en-us/docs/200-window-display
- https://www.worshiptools.com/en-us/docs/201-stage-display-app
- https://www.worshiptools.com/en-us/docs/202-remote-app
- https://www.worshiptools.com/en-us/docs/204-import-lyrics
- https://www.worshiptools.com/en-us/docs/206-cloud-storage-sync
- https://www.worshiptools.com/en-us/docs/207-import-ppt-keynote
- https://www.worshiptools.com/en-us/docs/209-styling-slides
- https://www.worshiptools.com/en-us/docs/210-advanced-scripture
- https://www.worshiptools.com/en-us/docs/211-song-order
- https://www.worshiptools.com/en-us/docs/213-auto-reporting
- https://www.worshiptools.com/en-us/docs/215-alerts
- https://www.worshiptools.com/en-us/docs/216-song-slide-labels
- https://www.worshiptools.com/en-us/docs/217-countdown
- https://www.worshiptools.com/en-us/docs/218-editing-song-slides
- https://www.worshiptools.com/en-us/docs/220-loop-connect-pr
- https://www.worshiptools.com/en-us/docs/221-google-slides
- https://www.worshiptools.com/en-us/docs/222-import-from-other-programs
- https://www.worshiptools.com/en-us/docs/223-ss-lyric-videos
- https://www.worshiptools.com/en-us/docs/224-chords-stage-display
- https://www.worshiptools.com/en-ph/docs/50-stage-display
- https://www.worshiptools.com/en-uk/docs/11-multiple-screens
- https://www.worshiptools.com/help/thread/6302485899640832
- https://www.worshiptools.com/help/thread/6211849171238912
- https://www.worshiptools.com/help/thread/6263096284807168
- https://apps.apple.com/us/app/presenter-remote/id1547641184
- https://play.google.com/store/apps/details?id=com.worshipextreme.presenterremote (content not readable)
- https://faith.tools/app/worshiptools
- https://faith.tools/app/318-worshiptools
- https://nerdisa.com/worshipextreme/
- https://elroidigital.org/worshiptools-presenter-legacy-review.html
- https://alternativeto.net/software/worship-extreme/about
- https://en.wikipedia.org/wiki/SESAC
- https://www.capterra.com/p/170168/Worship-Extreme/ (search snippets only)
- https://www.capterra.com/p/170168/Worship-Extreme/pricing/ (search snippets only)
- https://maqtoob.com/tool/worshiptools-presenter/ (search snippets only)
- https://toolradar.com/tools/worshipextreme/pricing (search snippets only)
- https://ccli.com/kr/en/worshiptools (search snippets only)
- https://www.softpedia.com/get/Others/Home-Education/Worship-Extreme.shtml (search snippets only; page returned 403)
