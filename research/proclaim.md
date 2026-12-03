# Proclaim

Proclaim (marketed as "Proclaim by Logos"; called "Faithlife Proclaim" from February 2018 until the company moved its public branding to Logos in 2024–2025) is a cloud-synced church presentation program for Windows and macOS. It is made by Faithlife Corporation, the Bellingham, Washington (USA) company behind Logos Bible Software. It is sold only as a subscription: there is no one-time purchase and no permanent free tier, only a 14-day trial. Faithlife describes it as "the first cloud-based church presentation software." One subscription covers unlimited users and installs. A free "Proclaim Remote" app exists for iOS and Android, and there is a browser version at app.proclaimonline.com. The earliest published release notes are for version 1.21 (24 February 2014), and the installer script treats builds up to 1.21.0366 as betas, so the first public release was in 2014. The current version is 4.22.0.0097, published 26 October 2026 (the 4.22 line started 19 October 2026). Faithlife was a majority-owned portfolio company of Cove Hill Partners from 2020, and Chris Migura became CEO on 24 September 2025 (per Wikipedia's Logos article). This dossier was researched on 2 December 2026 from the official release-notes site and GitHub repo, the Proclaim website and support center (including its Zendesk article API), the Windows installer and its install script, the App Store listing, archived pricing pages, review-site summaries, and web searches.

## Development history

Release dates below are the first release of each version line, from the official Proclaim release-notes site (faithlife.github.io/ProclaimReleaseNotes). Build numbers are `MAJOR.MINOR.0.BUILD`. Older lines are grouped; the last four years are detailed.

| When | Version | What landed |
|---|---|---|
| 24 Feb – Jun 2014 | 1.21–1.22 | First published notes. Slide-rendering fixes, memory-leak fix on Mac, PowerPoint import improvements on Mac. New groups get a 30-day Pro Media trial (Apr). Audio fade-out; Pro Media subscription bundled with the On Air license by default (May). Presentation backup restore (Jun). |
| Jul – Oct 2014 | 1.23–1.24 | New Media Browser with media and service-item-type filters (Jul); audio fading; simple background picker. Bible Screen and Logos Mobile Ed media collections (Sep). Mac OS X 10.10 (Yosemite) memory fixes. |
| Oct 2014 – Jan 2015 | 1.25–1.26 | "Send to Proclaim" from Logos 6; edit Group Upload media title/description/loop/tags; Highway Media facet; synced user preferences for Bible and Song items. Later in 1.26: improved "Transfer control to PowerPoint" (Windows), breadcrumb bar in Media Browser, web-browser items and On-Screen Bible improvements. |
| May – Oct 2015 | 1.28–1.30 | Grid Preview mode, crawl and pager text with configurable position and size (Jun). Elvanto integration, OpenLP and OpenSong import, custom song order sequence, PowerPoint import keeps speaker notes, background suggestions (Jul). Mac OS X 10.8 dropped; Windows installer updates in the background; experimental Windows video player; Layered Service Providers blocked (Sep). |
| Oct 2015 – Aug 2016 | 1.31–1.35 | ProPresenter plain-text song import, opt-in beta of local-network presentation sharing (Mar 2016). Inline reveal, Local Remote beta update, church-calendar events in announcements, 48 preset custom styles (May). Amen quick screen, enhanced confidence output, line height as a percentage (May). Spanish interface, spell check, multiple service start times, sermon audio tagging (Jul). PowerPoint control improvements (Oct). |
| 28 Nov 2016 | 2.0 | CCLI reporting; Faithlife Music integration; copy/paste and drag/drop images; confidence-timer count up/down cues; transition time 0.5–1.5 s; custom quick screens and hide/show quick screens; export slides as images; share slides to social media; collapsible sections and groupings; multi-select editing of same-kind items; PowerPoint import creates content items. |
| Jan – Aug 2017 | 2.1–2.3 | WorshipPlanning.com integration; Open/Duplicate/Reuse moved to searchable popups (Jan). User-uploaded fonts (Mar); Bible Trivia for everyone (Apr); video start/stop controls; floating hearts, Amen!, Hallelujah!, Praise the Lord! quick screens (May). Boards in the Media Browser, Stage Direction cues, "Use PowerPoint to import" option, blank lines in songs (Jun–Jul). |
| Aug – Dec 2017 | 2.4–2.6 | Smart Media Creator and per-item-type Smart Media defaults; Fade In and Fill-in-the-blank buttons; default aspect ratio 16:9 (Aug). Lighting scenes (MIDI and Philips Hue) and inbound MIDI control (Sep). Song-slide MIDI commands (Sep). Community media sharing, Smart Media chooser (Oct). Digital Signage launched 11 Dec 2017; multi-select edit and Arrange menu. |
| Feb – Mar 2018 | 2.7–2.8 | Product renamed "Faithlife Proclaim" (5 Feb); Windows 8, pre-Anniversary Windows 10 and macOS 10.10 dropped. OSB and web pages enabled for digital signage. Video layout options, Box Fill justification, Background Shape text effect, undo for background changes, drop markers with "M" during recording. |
| Apr – Nov 2018 | 2.9–2.10 | Media star ratings and usage stats, suggested tags, Preaching Theme topic tagging, confidence-monitor flash, shuffle for background audio, setlist sharing to Faithlife/Facebook (May), Giving media (Aug), information frame and affirmations for digital signage, PowerPoint sheet-music and lyrics import, 25-item limit removed from Planning Center import. 2.10 (26 Nov): automatic sermon transcription; song audio preview removed. |
| Jan 2019 – Jan 2020 | 2.11 | Suggested Items (announcements, calendar events, birthdays), Windows sleep disabled while On Air, margin and rule-of-thirds guides, Faithlife Stock facet, "He Is Risen" quick screens, pre-chorus support, MIDI jump-to-slide, Hillsong collections in Media Browser, in-app log submission. |
| 27 Jan 2020 | 2.12 | Confidence tab, confidence templates and template editor (Mar), Presenter View, Portuguese UI, stop auto-advance. Live video layer behind the background; beta live-stream cues to Faithlife Live Stream/RTMP (Windows x64, Apr); drawing on screen from the Remote (Jul). |
| 5 Aug 2020 | 3.0 | Virtual Screens (slides, confidence, notes, alternate content); NDI output; different aspect ratio per output; video on confidence monitor; Faithlife Music on the web with multiple arrangements per song; ChordPro chords on the confidence monitor; display title separate from song title; new Smart Media editor. Oct: multiple NDI outputs, Confidence/Notes over NDI, Roman-numeral chords. |
| 18 Jan 2021 | 3.1 | Alternate-content screens for lower thirds with own canvas size; 16:10 ratio; stage-message styling; per-virtual-screen defaults; NDI on M1 Macs (Feb); ultrawide, double/triple-wide and vertical canvases (May); Media Shout 7 song import; Blackmagic SDI initial support (Jun); low-bandwidth NDI (Jul). |
| 27 Sep 2021 | 3.2 | Clone items; Key/Fill on Blackmagic devices; official Stream Deck plugin; apply a background to many items at once; main slide text can differ per alternate screen. Jan 2022: undo/redo buttons, in-app update from Help menu. 23 Mar 2022: Target Times, HTTP `appCommand` API exposed for Stream Deck. |
| Apr – Jun 2022 | 3.3–3.4 | Grid Preview colour labels, Planning Center import brings durations and headings (Apr). 3.4 (7 Jun): multi-video playback on alternate screens, media export, 60 Hz SDI/NDI and NDI frame-rate choice, 23 new fonts. Sep–Nov 2022: default template from Order of Service, offline cache of church group and worship teams, "No arrangement" option, CCLI auto-reporting, local-only MIDI inputs. |
| Jan – Mar 2023 | 3.5–3.6 | Native Apple Silicon support (23 Jan); default media for Video items. 3.6 (7 Mar): rotate backgrounds, show service-item and slide index. Connections to Faithlife Calendar removed (Jun). |
| 31 Jul 2023 | 4.0 | New brand identity; fully customisable countdown clock; team management moved into the app; subscription moved to the church group (multiple presentation teams per location); Lyric Scrolling transition; change Bible reference from Preview; Recent Media facet; rich-text editing in song lyrics and one combined toolbar. macOS 10.14–12 dropped (Jul 2023, per support article). PayPal checkout (Dec). |
| 17 Jan 2024 (4.1) | 4.1 | Transition style and time per virtual screen; lyric-scrolling time; Next Verse button for On-Screen Bible; plus/minus keys change slides; stops sending hidden items to local Wi-Fi Remote. |
| 6 Mar 2024 (4.2) | 4.2 | Create sign feeds without leaving Proclaim; sign-feed preview in built-in browser; group uploads shared across a church's presentation teams; confidence timer shown in Order of Service; default timer cue 5 min. |
| 29 Apr 2024 (4.3) | 4.3 | Send foreground images and text boxes forward/backward; "cloned items" renamed "linked items"; Lyric Scrolling can be the default song transition; sign-feed deletion in app. |
| 25 Jun 2024 (4.4) | 4.4 | Watermark on confidence monitor when On Air without a licence; countdown settings preserved; Mac updates install on shutdown; Hebrew word-order and Spanish string fixes. |
| 12 Aug 2024 (4.5) | 4.5 | Chords on the confidence monitor: ChordPro import from SongSelect (Premium), in-app transposition, major/minor key distinction; watermark restyle. |
| 30 Sep 2024 (4.6) | 4.6 | Multi-screen Preview (up to five screens); chord import from Planning Center; undo/redo for arrangement chord and key changes. |
| 11 Nov 2024 (4.7) | 4.7 | Output display masks; "Announcement V2" improved and renamed Slide Canvas. |
| 21 Jan 2025 (4.8) | 4.8 | New Song item edit view; chord import from Planning Center; audio player scrubber; fix for garbled Blackmagic SDI output. |
| 25 Feb 2025 (4.9) | 4.9 | Groupings can loop inside the Service section; Bible item version menu shows all translations (was capped at 25). |
| 7 Apr 2025 (4.10) | 4.10 | Song Library (songs, arrangements, usage per worship team). |
| 20 May 2025 (4.11) | 4.11 | 4K canvas and 4K media uploads; optional new Windows video player that does not need Windows Media Player; HEIC/HEIF on Mac; new web-based authorisation portal. |
| 1 Jul 2025 (4.12) | 4.12 | Current On Air slide stays up while being edited ("Show updated slide"); Song Library sorting on all columns; Windows Media Engine player layout fixes. |
| 25 Aug 2025 (4.13) | 4.13 | Service Builder (quick Bible and song items with media choices); Default Media and Confidence templates from Settings; background-audio auto-play options; recording cues can be hidden. |
| 23 Sep 2025 (4.14) | 4.14 | Picture-in-Picture alternate-content screen; multiple confidence virtual screens; full-slide/high-contrast confidence content; lyrics wrap with hanging indent. |
| 10 Nov 2025 (4.15) | 4.15 | 4K media uploads, QR codes in slide editor, virtual-screen limit raised from 4 to 8, performance fixes for slide transitions. |
| 11 Feb 2026 (4.16) | 4.16 | Media Browser list view; sign feeds can be duplicated; 17 Feb: support extended to macOS 12 Monterey; Keynote 15.1.1 import support. |
| 10 Mar 2026 (4.17) | 4.17 | Media Browser Home view and refined facets; Hebrew/Chinese fallback-font fixes. |
| 28 Apr 2026 (4.18) | 4.18 | "Fixed font size": scaling or wrapping choice for Song, Content and Bible items; clearer subscription-change screen. |
| 2 Jun 2026 (4.19) | 4.19 | Web sign-in from Edit view for SongSelect video setlists; Bible text layout options (single paragraph, block paragraph); many fixes. |
| 22 Jul 2026 (4.20) | 4.20 | In-app update button near the sync icon; countdown, Keynote import and sync fixes; new payment options at checkout (31 Aug). |
| 28 Sep 2026 (4.21) | 4.21 | Planning Center import fixes; "Licensed by CCLI" checkbox remembered per arrangement; confidence-monitor ordering and audio fixes. |
| 19–26 Oct 2026 (4.22) | 4.22 (build 4.22.0.0097) | MultiTracks.com import (lyrics, chords) for Chart Pro subscriptions; MIDI control by song index; documentation for the Local Wi-Fi Remote API; ChordPro spacing fix; default transition duration respected for new items. |
| Oct – Nov 2026 | Remote apps | iOS Proclaim Remote rebuilt on a new cross-platform engine, with a full editor (create presentations, edit songs/Bibles/announcements/content, search media, grid view, local rendering). iOS version labels 5.2.17 (2 Oct), 5.3.0 (27 Oct), 26.11.6 (19 Nov), 26.11.8 (25 Nov). The home page now advertises creating and editing from a browser, iOS or Android with Proclaim Pro. |

### Patterns

- **Cadence.** The list has 57 version lines. In 2014–2016 there were roughly 3–6 lines a year (1.21 to 1.35 in 30 months), 2017 had six lines (2.0–2.6), and 2018–2020 slowed to about 4, 1 and 2 lines. Since 4.0 (July 2023) it has been about one line every 6–10 weeks (4.1–4.22 in under 40 months). Within each line there are many hotfix builds, often several in the same week. Windows-only and Mac-only builds are common.
- **No public beta channel.** Release notes mention no named beta track after 2016 (old betas are the pre-1.21.0366 builds, and a "local network presentation sharing" beta in 2016). A few features were labelled "Beta Feature" in the notes (live-stream cues in 2.12), and some features ship behind a setting (new Windows video player in 4.11).
- **Direction.** Early years were about Order of Service, Media Browser and content. 2016–2018 added integrations (CCLI, Planning Center, Elvanto, WorshipPlanning.com, Logos), Smart Media and signage. 2020–2022 turned it into a multi-output tool (virtual screens, NDI, SDI, confidence/notes, MIDI, Stream Deck, API). 2023–2026 focused on lyric animation, chords for musicians, 4K, masks, Song Library, Service Builder, and finally web and mobile editing for the top two plans.
- **Recurring fix themes.** Crashes on Windows and Mac around media upload, video playback and slide generation; confidence-monitor layout and chord rendering; Planning Center and SongSelect import and sync; NDI/SDI output stability; font and non-Latin text rendering (Hebrew, Chinese, Greek); Keynote/PowerPoint import.
- **Platform support changes.** Windows Vista installer fixes (2016), macOS 10.8 dropped (2015), Windows 8 and macOS 10.10 dropped (2018), native Apple Silicon (2023), macOS 10.14–12 dropped (July 2023), then Monterey support restored in 4.16 (Feb 2026) while the support article still says macOS 13+.
- **Ownership and branding.** Logos Research Systems became Faithlife Corporation in October 2014. In October 2022 Faithlife announced it was exiting church management (Faithlife Equip) to focus on Bible study; Proclaim was kept (as stated by a Logos staff forum comment). Majority stake sold to Cove Hill Partners in 2020. The product was "Proclaim" (2014–2018), "Faithlife Proclaim" (Feb 2018–2023), and carries Logos branding between late 2023 and 2025 (4.0 "new brand identity" in July 2023; pricing page footer reads "Copyright 2023 Faithlife" in a September 2023 snapshot and "Copyright 2025 Logos" in a May 2025 snapshot; 2026 site: "Copyright 2026 Logos").
- **Pricing and subscription changes.** Pro Media was bundled with On Air in 2014; later split into three paid tiers named "On Air", "On Air + Pro Media" and "On Air + Pro Media + Partner Media" (2023–2024 pages). 2026 plans are renamed Proclaim, Proclaim Pro and Proclaim Pro + Partner Media, and the annual price of each rose (see Licensing). 4.0 moved the subscription from the user to the church group. Faithlife Calendar and Faithlife Equip connections were removed in 2023. Review sites mention cost as the main complaint from small churches.
- **Controversies.** No major public controversy was found in the sources read. The iOS Remote app has a low App Store score (2.9 from 75 ratings on the US page, 2 December 2026), and the October 2026 rewrite forced users to sign in again.

## Features (current version)

Features are from Proclaim 4.22 and the support center as of December 2026. "Pro" means it needs Proclaim Pro or higher; "Partner" means Proclaim Pro + Partner Media.

### Service planning / playlist

- **Order of Service** is split into four sections: Pre-service loop, Warm-Up, Service, Post-service loop. Pre-service, warm-up and post-service auto-advance by default, and the Service section advances manually unless you set auto-advance. Items can be grouped (collapsible), reordered by drag, renamed, hidden/shown, linked (changes sync across linked copies; called "clones" before 4.3) and reused from earlier presentations (Reuse Items, with favorites, multi-select, filter by kind, punctuation-insensitive search).
- **Service item types:** Song, Bible, On-Screen Bible, Content, Announcement, Slide Canvas, Video, Image Slideshow, Web Page, Bible Trivia, Survey and Survey Results, and Cues (recording start/stop, confidence timer, stage direction, lighting/MIDI signals, audio stop).
- **Service Builder** (since 4.13): a first-run grid to add Bible readings and songs with media choices; can import songs from a Planning Center, Elvanto or WorshipPlanning.com plan.
- **Target Start Times** (3.2): set when items should start and how long they last; red start times when conflicting, a green/red dot in Preview shows whether the live service is on track; durations estimated from text (marked `~`).
- **Multiple service times**, service date/time, suggested items (announcements, calendar events), "Open recent", duplicate presentation, backup presentations to `.prs` and restore.
- **Grid Preview and timeline** views, switchable while presenting; colour labels per song section; hotkeys and slide shortcut badges; item and slide index display option; multi-screen preview of up to five virtual screens.
- **Undo/redo** buttons and Ctrl/Cmd+Z/Y.
- **Looping** sections and items (groupings can loop, Image Slideshows can repeat or shuffle up to 500 images).
- **Concurrent presentations**: different services can run in different rooms on one subscription.

### Songs and lyrics

- **Song item** pulls lyrics from Proclaim Hymnbase (music.proclaim.logos.com), your linked SongSelect account, imported "My Songs", or typed lyrics. The per-team **Song Library** (4.10) stores songs, arrangements and usage.
- **Arrangements**: multiple arrangements per song (different verse order, lyrics, key); custom slide order via verse labels; "No arrangement" mode for one-off changes; display title separate from official title; hymn number; credits and copyright on slides; pre-chorus, bridge, tag, interlude, ending parts.
- **Lyric formatting**: Enter creates a new slide, Shift+Enter blank space without a break (Ctrl+Enter on Mac for blank lines in older notes), up to two or four lines per slide as you set; shrink-to-fit or fixed font size with wrapping (4.18).
- **Lyric Scrolling transition** (4.0): shows upcoming lines that animate into place; configurable time; can be the default song transition.
- **Import**: SongSelect, ChordPro, OpenSong (renamed `.txt`), OpenLP, ProPresenter, MediaShout, EasyWorship, SongShowPlus, Paperless Hymnal, PowerPoint/Keynote songs (as lyrics or images), lyrics as images (text extracted), MultiTracks.com. A text import format with `Title:`, `Author:`, `Copyright:`, `CCLI:`, `Song ID:`, `Hymnal:`, `Notes:`, `Groups:`, `PlayOrder:` headers is documented.
- **Language**: lyrics can be in any language; bilingual items are built manually with emphasis text or two text boxes.
- **Sharing a setlist** to Faithlife groups and social media.

### Chords and music

- Chords display on the confidence monitor only (main screen shows lyrics only). ChordPro import from SongSelect needs a SongSelect Premium subscription; chords can also come from Planning Center and MultiTracks.com.
- In-app transposition via the key selector, major/minor key distinction, Roman-numeral chords, chord colour yellow or green, undo/redo for chord and key edits.
- **Pads**: loop background audio behind a song or section (Continue/Repeat until end of item or section), with fade out.
- **Ableton Live automation** via MIDI: notes mapped to "Go to service item slide…" commands, using the IAC driver (Mac) or a third-party virtual MIDI port (Windows).
- **MultiTracks.com** (4.22): search your library, pick arrangement and key, import lyrics and chords; slide templates can follow Playback's MIDI cues with Playback Premium plus Cloud Pro or Live Bundle and Chart Pro with Stage Display.
- **CCLI**: song usage report with CCLI numbers; auto-reporting to CCLI after linking a paid SongSelect account (3.4); "Licensed by CCLI" per arrangement.

### Bible / Scripture

- **Bible item**: reference, translation, layout options (one verse per slide, block paragraph, single paragraph, section headers, verse numbers, words of Christ in red), automatic attribution; "Add verse" from Preview; reference can be changed while On Air.
- **On-Screen Bible (OSB)**: animated verse on the fly with Ctrl+Shift+O (Cmd+Shift+O); several references at once; styles and colours; Next Verse button (4.1); OSB requires an internet connection for new references (uses Biblia).
- **Embedded verses** in any Content item: `[[John 3:1–2]]`, with Bible short codes such as `[[John 3:16 ESV]]`.
- **Bible library**: "60+ Bible versions" on the pricing page; support article lists over 50 free (ESV, CSB, NIV 2011, NLT, NKJV, NASB95, KJV, Message, NRSVUE, LSB, Greek NT texts, Vulgate, Spanish, French, German, Russian, Chinese, Korean, Arabic and others); Bibles you own in Logos or Biblia are available automatically, and a passage added from a Bible you own is visible to the team.
- **Offline Bibles**: references already added play offline; adding new ones needs a connection (typing the text works).
- **Logos integration**: "Send to Proclaim" from Logos (passages, verse art, sermon outlines); Sermon Builder "Publish > Send to Proclaim"; Preaching Mode in Logos can advance Proclaim slides (one-way sync); sermons publish to Logos Sermons.
- **Bible Trivia** item (leaderboard, mobile play via the Logos/Faithlife app) and **Surveys** with live results.

### Slides and presentations (PowerPoint / PDF / Keynote)

- **PowerPoint import** (Windows with PowerPoint installed, or without it via a built-in route); **Keynote import** on Mac (needs Keynote; Keynote 15.1.1+ supported); imported decks become Image Slideshow/Content items, speaker notes imported, transitions and animations are not kept. On Windows with PowerPoint installed, "Transfer control to PowerPoint" keeps PowerPoint transitions during the service.
- **Slide Canvas** (4.7): blank-slate slides with templates, text blocks, shapes/elements, stock images, layers (hide/lock/reorder), QR codes, background fill, rotation, snapping guides.
- **Content item**: Smart Media text fields, slide breaks (`--` shortcut), "fade in" gradual reveal (`++` prefix), fill-in-the-blank (`_word_`), Power Reveals, inline reveal, Main Content and default text boxes.
- **Announcement item**: natural-language dates ("this Wednesday at 5:30"), calendar events, themes; sent as Signals to the Logos/Faithlife app.
- **Export**: slides as images, presentation print; no direct PDF slide import was found in the sources (PDF is not listed among import formats).
- **QR codes** (URL, Wi-Fi, phone, email) on Bible, Announcement, Song and Content slides; Bible QR codes link to ref.ly.
- **Web Page item**: embeds a site in the presentation (including Google Slides, YouTube, Vimeo); autoplay allowed; GIFs detected.

### Media (images, video, audio, backgrounds)

- **Media Browser** with facets, boards, tags, star ratings, usage counts, Recent Media, Home view (4.17), list view (4.16), colour search, breadcrumb bar, "Trending" sort, series.
- **Smart Media**: type text into fields and the template reformats everything; the church name, website and social handles are remembered; templates for 16:9, 4:3 and other ratios (e.g. 1920×1080 and 1024×768 images), Smart Media Creator, community-shared templates and an in-app media editor.
- **Included media**: 1,000+ free assets (all plans); Pro Media Library 18,000+ motions and stills (Pro) (install article says 15,000+); Partner Media 70,000+ assets (Hillsong, Church Motion Graphics, Church Visuals, Dan Stevers, Freebridge, Igniter, Playback) (Partner only). Media is bought from "locked" items in the browser; unlicensed media shows a watermark On Air.
- **Uploads**: images, video (`.asf`, `.mov`, `.mpg`, `.mp4`, `.m4v`, `.wmv`), audio (`.mp3`, `.m4a`); 600 MB cap for cloud video (larger files added locally on the presentation computer); 4K uploads (4.11, 4.15); HEIC/HEIF on Mac; motion backgrounds with loop control; GIFs.
- **Video**: start/stop time, per-item volume, loop, auto-play, mute; YouTube videos added through Web items; a new video player option on Windows (no Windows Media Player dependency) and `Use video player when available` default in 4.13.
- **Background audio**: playlists, shuffle, fade, auto-play options, per-section or per-item, audio stop cues; Audio tracks drag and drop; scrubber and title animation (4.8).
- **Foreground images** (move, arrange, mask, scale, shrink with Shift to break aspect) and "embed foreground images in media".

### Live input (cameras, NDI, capture)

- **Video input** (webcam or capture card) is inserted as a layer behind slide backgrounds; any item with a transparent (checkerboard) background shows live video. Input can be toggled while On Air (4.10).
- **Picture-in-Picture** alternate-content type (4.14) places the current slide over a transparent background.
- **NDI input** into Proclaim is not described in the sources; NDI is output-only in the documentation.

### Text styling and themes/templates

- Rich text: bold, italic, caps (TT), underline (Ctrl/Cmd+U), colour per selection, automatic emphasis colour (one per text field), line height as a percentage, letter spacing, alignment, hanging indent, scale to fit or fixed size with wrapping (4.18).
- **Effects menu**: outer glow, shadow, outline, gradient, pattern fills with blend mode, background shapes (box fill with justification, horizontal/vertical lines, polka dot), saved colour swatches and styles; apply one text style to all items.
- **Custom fonts** can be uploaded (synced to the team); Google-font style fonts are built in (e.g. Aguafina Script, Bangers, Great Vibes, Press Start 2P); monospaced timer fonts; non-Latin and Hebrew fallbacks.
- **Templates**: Smart Media templates, Default Media per item type, per-virtual-screen defaults, "Set as default" from Edit view, Default Confidence templates.
- Text box, picture and layer arrangement tools: align, distribute, size/position bar, rotation, smart guides, multi-select edit, margin and rule-of-thirds guides.

### Transitions and animations

- Transitions per presentation, per item or multi-selection; set per virtual screen (4.1); duration range from 0.5 s to 1.5 s in 2.0, with shorter durations since 2.11 and custom times; Lyric Scrolling; Fade is the default; Circle Reveal and Cloud Reveal fall back to Fade on Mac in some versions.
- Quick-screen animations: floating hearts, floating Amen!, Hallelujah!, Praise the Lord!, "He Is Risen" screens.
- Power reveal, inline reveal, fade-in text, fill-in-the-blank, countdown clocks, crawl text, pager.
- Auto-advance with per-item timing; repeat for multi-slide items; "Fire for each slide" signals.

### Audience output and multiple screens

- **Virtual Screens** (up to 8 since 4.15). Types: Slides (one), Confidence (more than one since 4.14), Notes (one), Alternate Content (many). Each can have its own aspect ratio and canvas: 16:10, 16:9, 4:3, 21:9 ultrawide, double/triple-wide and vertical variants, 4K. Output assignment, "Identify displays", per-output transparency colour, **one output mask per output** (image or shape, for objects in the room or shaped screens).
- **Alternate-content** screens can hold a Slide (with options to remove background or foreground), Blank, Mirror, Alternate (fully editable), or Picture-in-Picture, and can show different text/language or a different Bible translation.
- **Quick screens**: Blank (F10 / Cmd+B), Logo (F11 / Cmd+L), OSB (F9 / Cmd+O), No Text/Text (F8 / Cmd+T), Last Shown (F12 / Cmd+R), plus custom quick screens, lighting scenes as quick screens, and the animated ones above.
- **Congregation messages**: crawl text, pager, countdown clocks with configurable size and location.
- **Apple TV** via AirPlay (extended or mirrored); Zoom or any video-call app via screen share; Chromecast/AirPlay from the phone app for small groups.
- Running offline is supported once the presentation is fully synced or restored from a `.prs` backup.

### Stage/confidence display

- **Confidence monitor** templates: Default (slide content, title, timer, clock, next-slide preview), Presenter View (full next slide, notes, clock, timer), Timer, Clock, Large Lyric Preview, Slide Content Only. A **confidence template editor** adds items such as current slide, full slide, high-contrast slide, multi-line preview, clocks, timers, virtual-screen previews, and video. Per-item-type defaults with per-item override.
- **Notes output** (private notes for the pastor) and an on-device "high-contrast confidence view" in the Remote.
- **Stage directions and messages** with configurable colours, sent live to the confidence or notes monitor; confidence monitor can flash to attract attention.
- **Timers**: count-up and countdown confidence timers, timer cue relative to service start, confidence timer shown in Order of Service, "counter" to Confidence or Notes monitor.
- **Chords** and lyric scrolling on the confidence screen (see Chords and music).

### Remote control and mobile apps

- **Proclaim Remote** (iOS and Android) and a web app: control or follow On Air presentations, slide swiping, Order of Service jump, quick screens, notes, high-contrast confidence view, font size, video play/pause, real-time **annotations** drawn on the audience screen (several colours and markers), grid view. Only presentation team members can control.
- **Editing in the Remote** (Proclaim Pro, 2026): create presentations, add Songs/Bibles/Announcements/Content, edit service items, search and apply media, reorder items, add images and QR codes, notes, signals, share links ("anyone with a link" review), per-output editing tabs (live stream, confidence).
- **Local Wi-Fi Remote**: enable broadcasting in Settings > Remote; discovery over the network or manual IP entry; "Local" banner; internet fallback.
- **App Command API**: HTTP server on port 52195 (cannot be changed). Same-machine requests unauthenticated; other hosts `POST /appCommand/authenticate` with JSON `{"Password": "…"}` (default `proclaim`, change under Network Control Password) and then send header `ProclaimAuthToken`. `GET /appCommand/perform?appCommandName=…&index=…` with commands such as NextSlide, PreviousSlide, GoToServiceItem(1–254), GoToSlide, StartPreService/WarmUp/Service/PostService, video controls, quick screens, GoOnAir/GoOffAir, and ShowSongLyrics{Verse,Chorus,Bridge,PreChorus,Ending,Interlude,Tag}ByIndex. `GET /onair/session` returns the On Air session id.
- **Stream Deck** official plugin (Stream Deck Store, needs Proclaim 3.2+ and Local Remote on).
- **MIDI input**: Note on/off and Control Change, program change, repeating signals, "Go to Song index" (4.22), jump-to-slide, quick screens, On Air; works with keyboards, pedals and DAWs.
- **Wireless presenter** support: Up/Down keys; the Remote > Wireless Presenter setting.
- **Keyboard shortcuts** (Windows/Mac): F5 / Shift+F5 go On Air from start / current slide; letter and number hotkeys for song parts and slides; Alt+E Edit, Alt+P Preview; Ctrl/Cmd+Shift+S/B/O/V/I/C/N/W/Y/R add Song/Bible/OSB/Video/Image Slideshow/Content/Announcement/Website/Survey/Reuse; Ctrl/Cmd+Shift+[ and ] recording start/stop cues; Ctrl/Cmd+arrow next item; +/− change slide.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)

- **NDI output** from any virtual screen (custom outputs; true transparency by default; frame-rate choice and 60 Hz; low-bandwidth option; Windows firewall permissions added). Audio over NDI is not supported on Mac.
- **SDI output** for Blackmagic Design devices (Desktop Video software required; Thunderbolt or PCIe; internal/external keying, Key/Fill; mode and key mode settings).
- **OBS workflow** documented: NDI source plus camera and microphone, with settings 1920×1080 or 1280×720, 30 fps, 2 s keyframe, H.264, 4,400 or 2,640 kbps, AAC 128 kbps; recommended 5+ Mbps upload; guides for YouTube, Vimeo and Facebook stream keys; local OBS recording.
- **Overlays / lower thirds**: alternate-content screens with transparent backgrounds and Smart Media "lower third" templates.
- **Live stream cues** to Faithlife Live Stream or a custom RTMP target were a Windows x64 beta in 2.12 (April 2020); current docs only describe OBS.
- **Sermon recording**: records audio and slide timing between cues, markers with `M`, edit in-app, publish (see Cloud).

### Timers and messages

- Countdown clocks (default 5 min since 2.6) with a customisable look (size, colour, font, location) and monospaced fonts; countdown videos; preserved across sessions and across OSB slides; "warm up" countdown starts on time.
- Confidence timers, stage directions, messages, crawl text and pager for the congregation, Signals icon (size and position adjustable).
- **Signals**: service items broadcast links, Bible references, events, giving or lighting commands to people using the Logos/Faithlife Bible app (needs presentation location; without internet they are not sent).

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)

- **Planning Center Online** services import (songs only or all items; lyrics from Proclaim or PCO; chords; durations and headings as cues; arrangement and "x2" order notation; worship team selection).
- **SongSelect by CCLI** (lyrics, ChordPro with Premium, video setlists, auto-reporting), **Elvanto** and **WorshipPlanning.com** plan import, **Hymnbase/Proclaim Music** (free site at music.proclaim.logos.com), **Logos Bible Software** (Send to Proclaim, Preaching Mode, Logos-exclusive media, sermon publishing), **MultiTracks.com** (Chart Pro), **Faithlife Giving**, **LiveSwap** media, **Philips Hue** lighting (brightness, colour temperature, colour from slide), outbound **MIDI** lighting scenes (note on/off), inbound MIDI, **Stream Deck**, **Ableton Live**, **Logos Sermons** and podcast/Faithlife TV sharing. No DMX protocol is documented; lighting is via MIDI or Hue.
- **Digital Signage**: free sign feeds for Fire TV Stick, Apple TV (app) or any web browser; feed items include Bible Art in 8 languages, Bible Trivia, text widgets, information frame (weather, clock, logo, QR code, colour), "Show On Air presentation", custom slides; the sign feed can show the live On Air presentation.
- **Digital Bulletin** with affirmations (Amen, floating hearts) and giving links.

### Cloud, sync and collaboration

- Presentations, songs (arrangements), media, fonts and settings sync to the team's cloud account; changes appear on other machines when synced ("sync" icon with a breakdown of problems; update button).
- Unlimited installs and seats per church group; presentation teams and worship teams; roles (group admin, member); invitations; group privacy level; assignment of group admins; multiple presentation teams per location (4.0); in-app team management.
- **Cloud collaboration**: several people can edit the same presentation at once; "Can I see who made edits" (created by/last edited by).
- **Shared Group Uploads** (media shared across teams you belong to).
- **Sermon recording and publishing**: record audio with slides, edit, publish to the church group, website and Logos Sermons; podcast feed; set speaker and series; **transcription** credits (about $1 per sermon) with searchable text, closed captions and tone analysis.
- **Web and mobile editing** (Pro): browser editing in Chrome, Edge, Safari or Firefox; edits sync to the presenting computer.
- Sign-in uses a Logos/Faithlife account; subscription belongs to the church group.

### Import/export and backup

- Imports: PowerPoint, Keynote (Mac), song formats above, Planning Center, Elvanto, WorshipPlanning.com, Logos (Send to Proclaim), `.prs` backups, images and video.
- Exports: slides as images, media export from the Media Browser (3.4), presentation backup `.prs`, print/share links, setlist share, published sermon audio.
- After cancelling, presentations remain visible but cannot be edited or presented until resubscribing; users are advised to export before cancelling.
- Log submission from Help > Submit logs.

### App, settings and languages

- Interface languages: English, Spanish and Brazilian Portuguese (restart needed). Content can be any language and many Bibles are multi-language.
- Settings: General, Presentation, Display, Default Media, Default Confidence, Remote, MIDI Input, Lighting/MIDI, Video Input, audio input, timeline pinning, disable hardware acceleration, new video player, disable background updates (Windows).
- Updates: automatic in background; "Relaunch to Update" button near the sync icon (4.20); manual download from the website.
- Hotkeys and "Help > About" show version and update status; service-status indicator in the Help menu.
- Offline-capable once synced; low-disk-space warnings.

### Licensing and pricing

Prices are USD, from proclaim.logos.com/pricing (retrieved 2 December 2026). Annual billing is shown in static HTML; monthly values below are derived from the displayed "save" amounts (annual plus savings divided by 12) because the monthly toggle is JavaScript-rendered.

| Plan | Annual | Monthly (derived) | Adds |
|---|---|---|---|
| Proclaim | $269.99/yr (save $53.89/yr) | about $26.99 | On Air, full Mac/Windows app, 1,000+ free media, community media, 60+ Bibles, virtual screens for streaming, digital signage, remote apps, phone support |
| Proclaim Pro | $399.99/yr (save $79.89/yr) | about $39.99 | Create/edit on web, iOS and Android; Pro Media Library 18,000+ motions and stills; biblical themes; new media regularly |
| Proclaim Pro + Partner Media | $999.99/yr (save $199.89/yr) | about $99.99 | 70,000+ partner assets (Hillsong, Church Motion Graphics, Church Visuals, Dan Stevers, Freebridge, Igniter, Playback) |

- Earlier public pricing (archived 22 September 2023 and 28 May 2024): On Air $249.99/yr or $24.99/mo; On Air + Pro Media $379.99/yr or $37.99/mo; On Air + Pro Media + Partner Media $929.99/yr or $92.99/mo (partner library then "10,000+").
- 14-day free trial, no credit card, no watermark, starts on the Pro plan. After the trial and without a licence, On Air output carries a watermark.
- Monthly and annual billing can be switched in account settings. Checkout via card and PayPal; new payment options added August 2026.
- One subscription covers unlimited users, installs and concurrent presentations. Phone support (888-634-2038), seven days a week including Sundays; email support@faithlife.com / proclaimsupport@logos.com.
- Free items: Proclaim Remote app, Digital Signage (free beyond the trial), Proclaim Music website, Bible Trivia.
- Add-ons: sermon transcription credits (about $1 each), third-party subscriptions (SongSelect, Planning Center, MultiTracks.com) are paid separately.

## Tech stack

### Confirmed

- **Windows installer is native C++.** `ProclaimSetup.exe` is a 678,056-byte PE32 (x86) GUI stub signed through Microsoft ID Verified Code Signing (subject "Logos Bible Software"). Its embedded paths show the source tree `C:\actions-runner\_work\Proclaim\Proclaim\src\ProclaimSetup\` with `BitsClient.cpp`, `WindowsUpdateClient.cpp`, `Logos4Setup.cpp`, `ProgressDlg.cpp`, `FolderPermissions.cpp`. That is a C++ project built on a GitHub Actions self-hosted Windows runner. It downloads files through the Windows BITS service and strings mention `LogosSetup.exe`, a ".NET Framework 4.7.1 installer" and a deprecated "Proclaim Prerequisites" MSI, and the `libronixdls` protocol (the older Logos "Libronix" digital library system).
- **Install and update script.** The stub fetches `https://downloads.logoscdn.com/Proclaim/Installer/4.22.0.0097/ProclaimWebScript.lbxdat`, a UTF-16 text script (comments: "downloads and installs Proclaim-x64.msi version 4.22.97", "requires a minimum OS version of 10.0.18362", i.e. Windows 10 1903) that downloads `Proclaim-x64.msi` in the background, uninstalls old builds by MSI upgrade code, installs with `INSTALLDESKTOPSHORTCUT=1`, reads `HKCU\Software\Proclaim\InstallDirectory`, and launches `Proclaim.exe`. Operating systems older than Windows 7 SP1 level fall back to a "LTS script" from build 2.4.0.0021. The x64 MSI is 386,613,248 bytes; there is no 32-bit branch for current versions (script only downloads the x64 package); Windows ARM is unsupported per support.
- **macOS packaging.** `Proclaim.dmg` (338,490,694 bytes, Intel) and `Proclaim-arm.dmg` (324,391,537 bytes, Apple Silicon), both dated 26 October 2026 on `downloads.logoscdn.com/Proclaim/Installer/`; install by dragging to Applications. Native Apple Silicon since 3.5 (23 Jan 2023). Mac background updates install on app shutdown (4.4).
- **Video playback.** Windows Media Player (Legacy) is a listed requirement; 4.11 added a Windows video player option not dependent on it ("Windows Media Engine player" in the 4.12 notes). Mac uses system media components (not named in the sources).
- **Output and broadcast.** NDI (NDI SDK behaviours: transparency, firewall rules, low-bandwidth, Mac audio limitation) and Blackmagic Design Desktop Video/DeckLink devices (release notes cite "DeckLink Duo 2" and "Keymode for supported Decklink card"). Philips Hue bridge and MIDI devices for lighting and input. These come from release notes and support articles.
- **Local network control.** A built-in HTTP server on TCP port 52195 serving the App Command API, with a plain-text network password; the same server is used by the Stream Deck plugin and by Remote local discovery.
- **Slides are rendered images.** Release notes repeatedly talk about "slide generation", per-slide thumbnails and "slide image" use in confidence; the 2026 iOS release adds "Local rendering: Proclaim will now download and cache your media and render the slides on-device," which implies previously slides were generated elsewhere and downloaded as images.
- **PowerPoint and Keynote import** by automating the installed applications (PowerPoint on Windows, Keynote on Mac); release notes mention .NET prompts on Windows when PowerPoint is absent and a "Require Keynote" rule on Mac.
- **Cloud services.** A sync service (sync-status icon, upload/transcode jobs, "completed transcode job"), Faithlife/Logos accounts with a web-based authorisation portal (4.11), Faithlife Music/Proclaim Music (music.faithlife.com, now music.proclaim.logos.com), Biblia (OSB queries), Faithlife Live Stream, Logos Sermons, Faithlife groups, PayPal checkout, a service-status indicator, and a web app at app.proclaimonline.com. Core cloud code is not public.
- **Remote apps.** iOS app `Proclaim Remote` by Faithlife Corporation (App Store id 470240923), 120.1 MB, requires iOS 16.4 or later, version history from 3.11.4 (Oct 2020) to 26.11.8 (Nov 2026), free, 2.9 stars from 75 ratings (US). Its notes say the October 2026 release "runs on a brand new cross-platform engine." It supports AirPlay/Google Cast to a TV and local Wi-Fi. Support article requirements (iOS 13+, Android 7.1+, Android 12 for new internet connection method) are older than the store listing. Android package name `com.logos.proclaim.remote` (from third-party listing, unverified).
- **Repositories.** `github.com/Faithlife/ProclaimReleaseNotes` is public (Jekyll site). No Proclaim application source is public. Faithlife's other public repos are .NET libraries and tools (e.g. `sign`, `Logos.Utility`, `PushSharp`, `xamarin-android`), which describe the company's wider engineering stack, not Proclaim itself.
- **Fonts and text.** Embedded Google-style display fonts; user-uploaded fonts are synced; font cache loading issues are documented; Hebrew/Chinese fallback handling in 4.17.

### Inferred

- **Shared desktop core.** The Windows and Mac apps share feature sets, release numbers and slide generation logic, and the installer stub is C++ with "Logos4Setup" lineage, so the core is probably C++ (possibly with .NET on Windows, given the .NET Framework prerequisite and PowerPoint-import notes). The exact UI toolkits are not documented; Mac release notes mention AppKit-style items (Apple ColorPicker panel, Apple scrolling API, Big Sur radio buttons), which suggests native Mac UI rather than a web view.
- **Web views.** Web Page and Survey items, the Media Browser ("Media Browser web view" drag crash in 4.19), and the Edit-view web sign-in point to an embedded browser component used for Faithlife-hosted pages (4.8 "Update embedded web browser").
- **Database.** A local database stores presentation data (the 3.4 note "Prevent crash when attempting to access a corrupt database"); the engine is not named.
- **Remote engine.** The new iOS "cross-platform engine" and browser editor are likely the same codebase (the web app and Android share features and "local rendering"), probably web technologies, but no framework is named.
- **Updater.** Windows uses its MSI plus BITS flow and the Mac one installs updates on shutdown. The Mac update library is not named in the sources.
- **Rendering for output.** Output screens, NDI and SDI take the same rendered slide frames, so alpha output is a property of the render path (transparent checkerboard in edit view, true transparency on NDI). The graphics API (Direct3D/Metal/OpenGL) is not documented; "Disable hardware acceleration" setting and Intel Iris Xe driver advice imply GPU-accelerated drawing.
- **Hiring.** A Faithlife job post found was for a C#/web developer in Bellingham WA or Chandler AZ; no Proclaim desktop job post was found, so the C++/.NET split is not confirmed by hiring evidence.

### OS requirements

- Windows 10 (x64) or later (4.22 installer script minimum 10.0.18362); x86-64 CPU only (ARM not supported); Pentium 1.4 GHz (AMD 1.3 GHz) or better, 4 GB RAM; Windows Media Player Legacy or the new video player; recommended 2 GB RAM and a GPU with 2 GB dedicated memory (website) and a video card with 2 GB (support).
- macOS 13 or later (support article, 12 Feb 2026), although 4.16 release notes say macOS 12 Monterey support was extended. Intel and Apple Silicon builds.
- Remote: iOS 16.4+ per App Store (13+ per support article), Android 7.1+ (Android 12 for the new internet connection method), any modern browser for the web app.

## Sources

- https://proclaim.logos.com/
- https://proclaim.logos.com/pricing
- https://proclaim.logos.com/features
- https://proclaim.logos.com/worship
- https://proclaim.logos.com/download
- http://web.archive.org/web/20230922104047/https://proclaim.logos.com/pricing
- http://web.archive.org/web/20240528032509/https://proclaim.logos.com/pricing
- http://web.archive.org/web/20250521231618/https://proclaim.logos.com/pricing
- https://faithlife.github.io/ProclaimReleaseNotes/ (index) and `/{1.21 … 4.22}/ReleaseNotes.html` for every version line (e.g. https://faithlife.github.io/ProclaimReleaseNotes/4.22/ReleaseNotes.html)
- https://github.com/Faithlife/ProclaimReleaseNotes
- https://support.proclaim.logos.com/api/v2/help_center/en-us/articles.json (207 support articles), including:
  - https://support.proclaim.logos.com/hc/en-us/articles/19864579217933 (system requirements)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864553326733 (Windows 10 requirement)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864553329549 (install)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864523769997 (manual update)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864456647053 (App Command API)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864221470605 (local server)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864242407693 (Local Wi-Fi remote)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864227733773 (Remote app)
  - https://support.proclaim.logos.com/hc/en-us/articles/41427502962573 (Stream Deck)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864180144013 (display outputs)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864216059533 (NDI)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864188688141 (Blackmagic SDI)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864188689037 (confidence monitor)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864188687373 (alternate content)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864456649101 (live streaming with OBS)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864610226445 (offline use)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864274881549 (media file types)
  - https://support.proclaim.logos.com/hc/en-us/articles/36772275336205 (Windows video player)
  - https://support.proclaim.logos.com/hc/en-us/articles/20364902144909 (service items)
  - https://support.proclaim.logos.com/hc/en-us/articles/20376023973261 (transitions)
  - https://support.proclaim.logos.com/hc/en-us/articles/19863491758733 (keyboard shortcuts)
  - https://support.proclaim.logos.com/hc/en-us/articles/19863599768205 (inbound MIDI)
  - https://support.proclaim.logos.com/hc/en-us/articles/19863614049293 (lighting and outbound MIDI)
  - https://support.proclaim.logos.com/hc/en-us/articles/35244476394509 (Song Library)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864373315341 (Proclaim Music)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864416819085 (import songs)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864604205197 (free Bibles)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864610222733 (languages)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864456647309 (Planning Center import)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864352178317 (record and publish sermons)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864329634189 (transcription)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864390407437 (Ableton Live automation)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864416818061 (Pads)
  - https://support.proclaim.logos.com/hc/en-us/articles/31613393431565 (output masking)
  - https://support.proclaim.logos.com/hc/en-us/articles/30368912260621 (Slide Canvas)
  - https://support.proclaim.logos.com/hc/en-us/articles/39286058382733 (Service Builder)
  - https://support.proclaim.logos.com/hc/en-us/articles/41164168512397 (target start times)
  - https://support.proclaim.logos.com/hc/en-us/articles/40930333929613 (QR codes)
  - https://support.proclaim.logos.com/hc/en-us/articles/19863603126285 (digital signage)
  - https://support.proclaim.logos.com/hc/en-us/articles/19863591084685 (Signals)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864296573709 (text editing)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864271009805 (Smart Media)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864194706957 (Apple TV)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864449884173 (Logos Preaching Mode)
  - https://support.proclaim.logos.com/hc/en-us/articles/19864456646029 (Zoom)
- https://downloads.logoscdn.com/Proclaim/Installer/ProclaimSetup.exe (installer stub, inspected by static string extraction only)
- https://downloads.logoscdn.com/Proclaim/Installer/4.22.0.0097/ProclaimWebScript.lbxdat (install script)
- https://downloads.logoscdn.com/Proclaim/Installer/Proclaim.dmg and `Proclaim-arm.dmg` (size and date headers only)
- https://downloads.logoscdn.com/Proclaim/Installer/4.22.0.0097/Proclaim-x64.msi (size header only)
- https://apps.apple.com/us/app/proclaim-remote/id470240923 (iOS app listing and version history)
- https://en.wikipedia.org/wiki/Logos_Bible_Software (company history, ownership, CEO changes)
- https://faithlife.com/jobs/SeniorFaithlifeFullStackSoftwareDeveloper (job post)
- https://community.logos.com/discussion/212403/branding-pivot-from-faithlife-to-logos
- https://community.logos.com/discussion/comment/1370622 (Why do so many links go to "Proclaim"?)
- https://www.capterra.com/p/265496/Proclaim/reviews/ and https://www.capterra.com.au/reviews/140315/proclaim
- https://www.g2.com/products/Proclaim/reviews
- https://www.getapp.com/nonprofit-software/a/proclaim/
- https://www.softwareadvice.com/worship/faithlife-proclaim-profile
- https://slashdot.org/software/p/Faithlife-Proclaim/
- https://similarweb.com/app/google/com.logos.proclaim.remote/ (Android package name only; unverified)
