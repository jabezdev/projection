# SoftPresenter

SoftPresenter is a free, open-source presentation program for church services, for macOS (11 or later, Apple silicon and Intel), Windows 10 and 11 (64-bit) and Linux (a `.deb` for Ubuntu 22.04+, Linux Mint 21+, Debian 12+). It is written in Rust by one developer, Esrael Nate (GitHub `esraell`; the GitHub profile lists New Braunfels, Texas, USA; the copyright line reads "Esrael Nate and the SoftPresenter contributors"). The website describes the author as "the maker of VoxLive", a live translation-captions service for churches (voxlive.app), and the app has a built-in integration with it. Licence: GPL-3.0-or-later with an additional permission for the separately installed NDI and DeckLink libraries; free, with no account and no subscription; optional GitHub Sponsors. The first commit is dated 2026-11-18, the GitHub repository was created 2026-11-19 (under the earlier working name "PresenterCraft", renamed the same day), and the first numbered build is 0.9.0-dev.13 (2026-11-24). The current version is **0.9.0-dev.32**, built 2026-11-30 and published as a GitHub pre-release on 2026-12-01 (00:45 UTC). The project calls itself a pre-release "not for Sunday use yet", although the README also says churches already run Sunday services with the Mac and Windows versions. Researched on 2026-12-03 from a full clone of the GitHub repository (source tree, manifests, `CHANGELOG.md`, `docs/`, workflows, 1,253 commits), the GitHub releases and issues API, and the pages of softpresenter.com.

## Development history

The whole history so far is about two weeks. All 1,253 commits are by one author. Commits per day (from the git log): 11-18: 8; 11-19: 209; 11-20: 94; 11-21: 108; 11-22: 129; 11-23: 61; 11-24: 121; 11-25: 123; 11-26: 75; 11-27: 205; 11-28: 77; 11-29: 1; 11-30: 42. Roughly 291,000 lines of Rust sit in the workspace (about 227,000 in the app crate), plus about 10,000 lines of JavaScript for the phone page. Version numbers in `CHANGELOG.md` run `0.9.0-dev.13` to `0.9.0-dev.32`; the workspace `Cargo.toml` says `0.9.0` for every build. Only some dev numbers were published as GitHub releases (dev.16, 18, 21, 25, 26, 27, 29, 30, 32); the others exist only as changelog sections. The Bible-pack and FFmpeg releases are tagged separately (`bibles-N`, `ffmpeg-windows-9.0.2`).

| When | Version | What landed |
|---|---|---|
| 2026-11-18 | (first commits) | "Add the first build: home window, slide grid and audience output"; the home window laid out "the familiar way", icons drawn in code. |
| 2026-11-19 | (repo created, `bibles-1`, `bibles-2`) | Project renamed from PresenterCraft to SoftPresenter; licence set to GPL-3.0-or-later with a permission for NDI and DeckLink; AGENTS.md added; CI on a Mac with Rust pinned to 1.100.0; NDI output of an audience screen; first Bible files (`.pcbible`, the format name keeps the old name). |
| 2026-11-20 | `bibles-3` | VoxLive integration (API key, VoxLive screens as slides, a VoxLive tab, per-screen look); Open New Ukrainian Translation (NT and Psalms, CC BY-SA 4.0). |
| 2026-11-21 | (commits) | Blackmagic DeckLink devices, modes and keying. |
| 2026-11-22 | (commits) | Remote Control: run the show from another device on the church network. |
| 2026-11-24 | 0.9.0-dev.13 (first numbered build) | "Everything SoftPresenter could do on 24 November": songs in groups and arrangements, two languages per slide, Bible (up to four translations, 4 bundled + 16 installable), media bin, announcements layer, audio playlists, any number of audience screens (display, window, NDI, DeckLink), stage screens and layouts, slide editor, themes with templates, 19 transitions, props, macros, timers, messages, Remote Control, `sp` command line, Spanish UI. Windows 10/11 builds "in testing; nothing is released yet". Also this day: `sp mcp` (AI assistants), a separate AirPlay-receiving program (`sp-mirror`), a Windows build that opens no console. |
| 2026-11-24 | 0.9.0-dev.14 | Screens no longer wait for the log write; video behind words no longer freezes NDI/DeckLink at each change; per-NDI-screen frame rate (29.97 default; 30, 59.94, 60, 25, 50); DeckLink keying as one choice (Keyer Off, Fill and key, Over the card's input). |
| 2026-11-25 | 0.9.0-dev.15 | Background songbook/import saving; fade draws less; update check ("Check for updates"); Bibles window by language; Russian and Ukrainian UI; phone page in Russian/Ukrainian and with an audio player; Settings regrouped (The room, On screen, Connect, Advanced); free songbooks (15 shared by churches); 61 more Bibles (29 languages); one-click AI assistant connection; ALAC and other audio via FFmpeg; audio read-ahead and loop; SoftProjector `.sps`/`spData.sqlite` import on Windows and Linux; AirPlay screen box (unofficial). |
| 2026-11-25 | 0.9.0-dev.16 (first release tag, `bibles-4`) | Anonymous usage reports (on by default outside the EU/EEA/UK, off by default inside). `bibles-4`: 77 downloadable Bibles. |
| 2026-11-25 | 0.9.0-dev.17 | "This is a pre-release" notice in setup and About; Next after a cleared Bible verse starts the opened song. |
| 2026-11-25 | 0.9.0-dev.18 (Mac, Linux) | Runs on Intel Macs and on macOS 11+ (was macOS 13+); one universal Mac app; "Next:" line under the preview; a Windows PC with no graphics driver starts with software drawing; **first Linux `.deb`**. |
| 2026-11-25 | 0.9.0-dev.19, 20 (Mac only) | Intel Mac video at its own frame rate (2015 iMac: 30 fps whole, 60 fps at about 53); keys pressed quickly act in turn; interface scales on big displays; screen switched off keeps its destination; Settings › Screens and Phone remote redesigned. |
| 2026-11-25 | 0.9.0-dev.21 | Songbook songs stay in number order; long names end in "…". |
| 2026-11-25/26 | 0.9.0-dev.22 (Windows), 23, 24 | FFmpeg looked up in more places on Windows, then kept in the user folder; chorus after each verse (SoftProjector style); dropping a video no longer holds the window. |
| 2026-11-26 | 0.9.0-dev.25 | Find songs already on this computer; import SoftProjector Bibles (`.spb`); steady NDI frame rate; Mac quits cleanly from the Dock/logout; bounded import of oversized songbooks. `ffmpeg-windows-9.0.2` release published (the FFmpeg the app fetches). |
| 2026-11-26 | 0.9.0-dev.26 | A second copy no longer opens on the same library; it brings the open window to the front. |
| 2026-11-27 | 0.9.0-dev.27 | What's new window (offline); search stays after a drag; AirPlay renamed from Phone Screens; boxes that fill the slide; files dragged onto a Wayland window now come in. |
| 2026-11-27 | 0.9.0-dev.29 | Settings › Keys (Standard or "Like SoftProjector" layouts, per-key assignment, custom keys); song end mark; calmer Remote Control (about a fifth of the wake-ups); damaged settings kept aside; failed saves retried; saved at Windows shutdown; display kept awake while screens are on. |
| 2026-11-28 | 0.9.0-dev.30 | New first-start setup (languages, songs, Bibles, screens, Ready); German UI and German Bible references; Quick Help (`?`); show a slide with a click or a double-click; Install NDI from inside the app; redesigned Edit view (Add toolbar, tabs follow the picked object, backdrop key); VoxLive captions per screen; media reordering; interface sizes 80%/90%; fixes for older Intel Macs with Intel graphics (2014 Mac mini). |
| 2026-11-29 | 0.9.0-dev.31 (no GitHub release) | Media in rows; Report a Problem or Ask for Something; pairing a program with a six-figure code (`sp remote pair`); `sp remote listen this-computer`; Animation tab in two rows; media and songs whose files are missing stay listed; search/A–Z in the user's alphabet (ё/е, accents). |
| 2026-11-30 (published 12-01) | 0.9.0-dev.32 | Spanish Bible references; each screen shows only the boxes its theme has; NDI/DeckLink fix; Edit Words keeps typed text; messages and announcements follow the chosen transition; VoxLive captions fade in. |
| 2026-12-01/02 | (issues) | Issues #3 to #6 open: NDI with two text boxes, a disable option for announcement-loop slides, a timer on a prop that does not clear, and TimelyChurch's note that its Worship API v1 is built but switched off for churches and that they will test against dev.32 on Thursday 3 December. |

Patterns:

- **Cadence:** a changelog section roughly every few hours at peak (dev.13 to dev.32 in seven days). Each release is a draft built by GitHub Actions from a tag, read and published by hand. Only about half the dev numbers became GitHub releases.
- **Channels:** every release is marked "development build"; there is no stable channel yet. The update check in the app reads this repository's releases, pre-releases included, and compares versions; it downloads nothing on the public build ("This copy can't update itself yet"). A build with its own updater (a "development build" of the owner's) can download, with a progress bar.
- **Direction:** in order, first window and output; NDI/DeckLink; Remote Control and `sp` CLI; Bible and importers; MCP; localisation (Spanish, Russian, Ukrainian, German); Windows and Linux ports; integrations (VoxLive, Canva, TimelyChurch); then editor and settings redesigns. The roadmap's "coming first" list: playlists and media from existing church software, a quick fix for a slide's words from the Service view, corner pin, more slide/macro actions, saved screen setups per screen, fill-in fields in messages, more stage features. "Next in line": the whole app in a browser with a phone remote, spell check, CCLI usage reporting, adding time to a running timer, Russian and Ukrainian menus.
- **Recurring fix themes:** saving and data loss (retries, "Not saved" folder, damaged-settings handling, saves at shutdown); window freezes while videos open or files import (especially Windows virus scanners and Intel Macs); NDI/DeckLink continuity; per-language correctness (Cyrillic search, part names, Bible references); older hardware (2014 Mac mini, 2015 iMac, PCs with no graphics driver).
- **Ownership/controversy:** none seen; a solo developer, a code of conduct and security policy, and a privacy page. The README states that macOS and Windows builds are not code-signed ("Open Anyway" / "More info, Run anyway"); sponsorship money is earmarked for signing, update/report servers and test machines. The Mac build is signed ad hoc.
- **Naming:** the project's earlier name, PresenterCraft, survives in the Bible file extension (`.pcbible`) and in an older commit message. The site says SoftPresenter is "inspired by SoftProjector" (a separate GPL C++/Qt project whose last release, 2.2, was in 2017) and is not affiliated with it.

## Features (current version)

Source of this section: `docs/features.md` (3,410 lines, kept in step with the code), README, `CHANGELOG.md`, `docs/cli.md`, `docs/mcp.md`, `docs/remote-api.md`, `PRIVACY.md`. Nothing below was run; the build was not tried. Everything is free, so there are no paid tiers.

### Window, service planning and playlists

- Three-column window: playlists/libraries on the left, the slides in the middle, preview and layer keys on the right. Views: Service (Cmd/Ctrl-1), Bible (Cmd-2 or Cmd-B), Edit (Cmd-3). Menu-bar commands are mirrored in the window on every system. No scroll bars anywhere (scroll by wheel, trackpad, keys).
- A playlist is the running order: songs, Bible passages, pictures, videos, media playlists, headers and placeholders. It shows as one scroll of slides. Click an item to open it without changing the screens. Drag from the find box into a playlist; the find box keeps its search after a drag and the dropped row flashes orange without moving the slides.
- Song libraries (a library folder or imported songbook becomes a library; "As listed" follows the library's order). Songs shown as a slide grid, words-only view or a table (number, group, words, notes), with a size slider.
- Undo restores deleted items without a question; it asks only when Undo can't bring something back.
- Notices: one status button in the top bar (grey dot = information, amber = trouble with a count, "?" = a question); keeps the last 40; `sp notices`.
- A refusal ("That is the last slide of the playlist.") shows as a brief dark chip for about 2.4 seconds, not as a notice.
- "Next:" line under the preview ("Next: Verse 2", "Next: John 3:18", "Next: nothing — end of the playlist"), identical to what the Next key does and to `sp status`.
- Quick Help: the `?` at the top right switches on explanations when pointing at anything; off by default.
- Autosave: nothing to save; every change is written as made (each song, theme and settings file saved whole, off the window's thread). Failed saves retry after 1 s, doubling up to a minute, and are kept in a "Not saved" folder at quit. A damaged settings file is kept beside itself as `<name> (could not be read).json` and the app starts with defaults. The library "tidies itself" once a day.
- Only one SoftPresenter runs per library; a second start brings the open window to the front (separate libraries via `SOFTPRESENTER_DATA`).
- Settings window (Cmd-,), four groups: The room, On screen, Connect, Advanced; each row says how the page stands ("3 of 4 on", "1 connected").

### Songs and lyrics

- Groups (Verse, Chorus, Bridge, Pre-chorus, Tag, Intro, Ending, Outro, Interlude) each with a colour and a one-key jump: A, S, D, F = Verse 1–4; C, X, Z = Chorus 1–3; B, N, M = Bridge 1–3; P, T, I, E, O for Pre-chorus, Tag, Intro, Ending, Outro. Part names in Spanish, Russian, Ukrainian and German (Estrofa, Куплет, Припев/Приспів, Strophe, Refrain, Vers, Brücke…) get the same keys and colours.
- Two languages on every slide: main words plus a translation under them, each with its own size and colour; long lines shrink to fit. A song's last slide can end with a mark (`*  *  *` or a themed mark), under each language when a translation shows.
- Arrangements: the order groups are sung ("As written", saved arrangements, "Chorus After Each Verse"); a group sung twice running is one pill marked ×2; slides stand in the order sung, tagged AGAIN; Next/Previous follow it; up to 20 repeats.
- Slide labels (Blank Slide, Instrumental, Repeat, Spoken Word), notes, per-slide hot key, "Go to Next" timer (3–60 s fixed times) and Loop to First Slide, slide actions, slides switched off, a transition of their own.
- New Song (Cmd-N) from pasted text: `[Verse 1]` starts a group, a blank line a new slide, a line with only `--` separates main words from translation. Songs made in the app are saved as `.sppres` (JSON), which also holds where each box sits and how it looks.
- Edit Words (Control-R): the song as text, with Insert Group; keeps what was typed.
- Song info: Artist, Author, Publisher, Year and CCLI Song # per song; the church's CCLI licence number is set in Settings › Slides.
- Copyright line on the slides: placed on First slide, Last slide, Every slide or Nowhere (Settings › Slides).
- Song packs `.sppack` (zip, deflate): songs, themes they set for themselves, a whole playlist with pictures, videos and media playlists; version 2; asks Replace / Keep both / Skip; read as untrusted (size limits, free-disk check). Fonts don't travel.
- Songs changed outside the app (text editor, script, agent) are noticed on next open; the app never saves over a changed file without asking (Reload / Keep mine).
- Library tidy (`sp library tidy`): lists then applies fixes to titles, spacing, long slides (split at 8 lines), with a backup folder.
- Song catalog code exists in the engine and the find box in development builds only (`sp catalog`); not part of public builds as described.
- Free songbooks: 15 shared by churches, installed on demand over HTTPS from the site that shares them (Russian: Песнь Возрождения 3300/3055/2001, Песнь Возрождения Совета Церквей 2006, Звуки неба 2010; Ukrainian: Євангельські Пісні, Пісні Спасенних, Псалмоспіви; Czech: Kancionály CB, Laudate, Vánoce; Slovak: Slovenské chvály; German: Gemeinschafts Lieder Buch; English: Christian Hymns, Worship Songs).

### Chords and music

- ChordPro files are imported with the chords taken out. No chord charts, transposition or lead sheets are listed in the features. (No MIDI or Stream Deck support in the app; a Stream Deck plan file exists in `docs/superpowers/plans/`.)

### Bible

- Four Bibles bundled; 77 downloadable ones in 29 languages (public domain or open licence, each file's SHA-256 written into the app; full list in the `bibles-4` release, including KJV Pure Cambridge, WEB variants, Chinese Union Version, Korean, Statenvertaling, Károli, Biblia Gdańska, Kralická, Diodati, Riveduta, Vamvas, Tyndale NT, Klingon Language Version). Bibles of one's languages are listed first and recommended by the setup.
- Bible files from other programs install by dropping on the window: Zefania XML, OSIS XML, Beblia XML, `<b>/<c>/<v>` XML, USFM, USX, SoftProjector `.spb`, and the app's own `.spbible`; notes, headings and Strong's numbers are dropped; versification is judged from chapter lengths so a Synodal-numbered Bible lines up with English ones.
- Up to four translations on one slide, verse by verse, even where numbering differs (e.g. Psalm 23 in KJV beside Psalm 22 of the Russian Synodal).
- References are read as typed in English, Russian, Ukrainian, German (`Joh 3,16-18`, `1. Mose 1,1`, `Joh 3,16ff`) and Spanish (`Juan 3:16`, `1 Corintios 13`, `Hch 2:1`); diacritics optional; the page's reading language is set by the Аа menu (Auto, EN, RU, UK, DE).
- Page shows the whole chapter (verse per row, second Bible under each, verse on screen tinted orange); Slides view shows the Bible theme's slides; keypad of all 66 books; History of passages shown; verse search by words (typed words stand out); `/` or Cmd-F finds songs, passages and verses; nothing goes on screen until a verse is clicked or Enter pressed. A double-click on a verse puts it on screen.
- Each slide can show one verse or the whole passage; `+ Add` puts the passage in the playlist.

### Slides and presentations

- `.pptx`/`.ppsx` import as editable slides read straight from the file (fonts, pictures, backgrounds; a few milliseconds for a text deck) or as pictures. `.key`, `.odp`, `.ppt`, `.pps` import as pictures through an app on the computer able to open them (macOS). PDFs become a picture per page; folders of pictures become slides. Slides that may need a look (a chart that came in as a picture) wear a "Check" tag.
- Slide editor: text, shapes (ten fixed shapes), pictures, video, web pages (macOS only), NDI sources, AirPlay screens, Linked Text boxes; guides, rulers, snapping, undo, grid, a backdrop key (Checkered, As on Screen, Light, The Media on Screen), Copy Style/Paste Style, a floating Add toolbar, rename/duplicate/delete in the Box tab (Place, Align, Rotate and flips, Opacity, Effects, Order, Object).
- Words styled inside one box (bold, italic, a coloured word). Text bands, bullets and numbers, scrolling text (ticker in four directions).
- Linked Text shows the clock, date, a timer, song title, group, label, notes, next slide's words, stage message or the copyright line.
- Builds (Animation tab): Dissolve, Fly (from any side) or Zoom in and out, with the slide or on a click of Next, by paragraph.
- Slides picked for a theme template: two-language songs, one-language songs, Bible slides.

### Media: images, video, audio, backgrounds

- Media bin of pictures and videos (laid out in rows, up to 3.5 rows visible, remembers its height); a missing file stays listed as Missing with Locate…; reorder by dragging; media playlists (one can follow a folder so a fresh video put there takes over at the end of the loop). Seven sample backgrounds ("Add the Sample Backgrounds").
- Pictures and video go behind the words or on their own; each media item scales to Fill, Fit or Stretch.
- Video: system player on a Mac (AVFoundation; MP4, MOV), FFmpeg for everything else (MKV, WebM, AVI, other codecs) on Mac, Windows and Linux. Controls under the preview: Play/Pause, Start Over, Forward 10 s, a scrub bar, Loop, Sound.
- Announcements layer: anything that loops (a song's slides each for their "Go to Next" time or 8 s, a picture, a video, a media playlist with 8 s per picture) plays over slides and media and under props and messages until cleared; a slide going on screen takes it off. Media playlist can follow a folder.
- Audio tab: audio playlists (walk-in music) with play/pause, 15-second skips, scrub, Next/Previous, volume up to 150%, Mute, Play through, Shuffle (each track once before repeats), Loop, crossfade up to 10 s. Formats: MP3, AAC (`.m4a`, `.m4b`), FLAC, WAV, AIFF, Ogg Vorbis by the app itself (rodio/symphonia); ALAC and others through FFmpeg. Reads each track a few seconds ahead.
- Canva Sync keeps an announcements video fresh from the church's Canva presentation.
- Web pages on slides are macOS-only (WKWebView); on Windows/Linux the editor's Web Page box is not listed as available ("on a Mac only" in the dev.13 notes).

### Live input (cameras, NDI, capture)

- An NDI source (a camera or another computer on the network) can be placed in a slide box. No direct camera-capture or capture-card input is described.
- AirPlay screen (unofficial): an iPhone, iPad or Mac can show its screen in a slide box, through a separate program `softpresenter-mirror` that receives Screen Mirroring (AirPlay protocol; off until switched on in Settings; licence note in `docs/licences/screen-mirroring.md`).

### Text styling, themes and templates

- Themes have templates for two-language songs, one-language songs and Bible slides; one main theme plus a theme per audience screen (e.g. a lower-third theme for the stream), set in Settings › Screens › Theme or by right-clicking a theme › Use On. A screen shows only boxes its theme has (words with no box on that screen's template are left off).
- Theme versions: a named version of a theme's templates for a moment in the service ("Offering"); one switch applies each screen's own version of it.
- Built-in font SoftPresenter Sans (Regular, Bold, Italic, Bold Italic; Latin, Cyrillic, Greek; SIL OFL) so slides look the same everywhere; other fonts used from the system (they do not travel in song packs).
- Outline, shadow, gradients (linear and radial), opacity as a percentage, text bands.
- Theme editor ("Edit › Themes") with Objects list; Props and Stage layouts use the same editor.

### Transitions and animations

- Nineteen transitions: Cut, Dissolve, Fade, Fade Black, Fade White, Push, Move In, Reveal, Fly In, Zoom In, Door, Flip, Swap, Wipe, Split, Blinds, Iris, Clock, Checkerboard; direction and time 0–5 s; one for all slides, one per song, one per slide; the media bin has its own. Messages, props, the copyright line, Bible passages, clears and announcements go by the one chosen for all.
- True cross-fades on see-through screens.

### Audience output and multiple screens

- Any number of audience screens, each on a display, in a window, over NDI or out of a DeckLink card, each with its own Look: layers shown (media, slide, announcements, props, messages), theme, VoxLive captions on/off, solid or see-through background, edges; Details line per screen; On/Off key that remembers where the screen goes.
- The operator's display is never filled; with one display, the audience screen opens in a window. A screen takes over its display at once; hides when its projector goes off and returns when the display returns; an X on a screen that fills a display turns it off. Identify Screens, test patterns (colour bars, grid, white).
- Display kept awake (and on Windows the screen saver blocked) while a screen is on.
- On a PC with no graphics driver the slides are drawn on the processor (slower; a 4K slide of small text may be refused).
- Clear keys by layer, in stacking order from the back: Media, Slide, Announce, then Props, Messages, Audio; Clear All; Escape clears everything; F2–F6 on Windows/Linux. Settings › Keys can change each key or add keys (a clicker's buttons), with a "Like SoftProjector" layout.
- Not yet: edge blending, corner pin (keystone), slide sizes other than 1920 × 1080.

### Stage / confidence display

- Stage screens (any number, each with its own layout): Words and Next, Words Only, Words and Notes, Clock and Timer, or a layout designed in Edit › Stage (words, shapes, pictures, videos, web pages, the slide's notes, a live picture of an audience screen). Shows the clock, a running timer and a stage message. A stage screen can go out over NDI or DeckLink.

### Remote control and mobile apps

- Remote Control: switch on in Settings › Phone remote; the app serves one responsive page over HTTPS (port 4316 by default; 1024 and up) to a phone, tablet or computer on the local network, behind a password of 10+ characters. Shows a live preview, the playlist, slides and tabs (Service, Messages, props, timers, macros, audio). The phone's Bible, Edit and Settings pages are not there yet (dimmed). Page languages follow the app: English, Spanish, Russian, Ukrainian.
- Programs (such as a button panel's plugin) pair with a six-figure code valid two minutes (`sp remote pair`) and can only run the show unless `--editing` is given; devices are remembered and can be forgotten; `sp remote listen this-computer` for a remote running on the same computer.
- Command line `sp` (also `softpresenter`): status, next, clear, slides, media, messages, timers, macros, Bible, songs, playlists, themes, screens, settings, reports, update checks; replies can be JSON; it talks to the running app through a local control socket and installs itself on first start (macOS, Linux package) or via Settings › Command line.
- No native mobile apps; the remote is a web page.

### Broadcast and streaming (NDI, alpha key, DeckLink)

- NDI output of any screen with sound (what the app plays), sent only while someone watches, at a frame rate chosen per screen (29.97 default; 30, 59.94, 60, 25, 50), steady frames like a camera; a see-through screen goes out as RGBA; "key and fill" pairs another screen's key.
- Install NDI from inside the app (downloads from NDI's own server, shows NDI's licence for acceptance; on Windows it runs NDI's own installer, greyed while anything is on screen because NDI's installer resets the network settings); an already-installed NDI Tools is used as is.
- DeckLink cards (Desktop Video 16.0+; macOS and Linux; the Windows build has no DeckLink outputs yet): any output is a choice for any audience or stage screen, with 720p, 1080i, 1080p at every rate the device has (default per Desktop Video Setup, else 1080i59.94); keying as Keyer Off, Fill and key, or Over the card's input. A switched-off NDI or DeckLink screen goes on sending black.
- Lower-third layout for streams via a screen's own theme; VoxLive captions can be left off any screen.

### Timers and messages

- Timers: count down, count down to a time of day, or count up; a card each with Reset/Start/Stop and Edit; messages and linked text show them. Adding time to a running timer is on the roadmap.
- Messages shown over slides: a band, a box in the middle or a lower third, with the time or a timer inside, an optional auto-hide time, Quick message ("Words once…"). Fill-in fields (nursery paging) are planned.
- Props: a logo or banner that stays over slides until taken off, made in the editor, with an optional "clears itself" time (open issue #5: a timer on a prop did not clear on a Windows 11 PC).
- Macros: ordered steps (clear any layer, show/hide messages and props, start/stop/reset timers, switch audience screens, go to a song, show a picture or video, play announcements, sync from Canva); one can run when the app opens (e.g. play an announcements loop with audience screens off).

### Integrations

- NDI and Blackmagic DeckLink (above).
- VoxLive (live translation captions): connect with an API key; VoxLive screens become slides in a playlist, a VoxLive tab, per-screen look editing from Settings and `sp voxlive`; captions can be kept off chosen screens; captions fade in; the window that draws them is kept off every display.
- Canva Sync: OAuth (PKCE) with a Canva integration the church makes itself, tokens in the OS keychain/credential store; a macro step "Sync from Canva"; can adopt the sign-in of an old sync script on the owner's machine.
- TimelyChurch: setlists planned there arrive as playlists (headings, placeholders for readings, songs as library songs), checked every five minutes; **hidden until TimelyChurch's Worship API ships** (needs `SOFTPRESENTER_TIMELYCHURCH_URL`); issue #6 (2026-12-02) from the TimelyChurch team says the API is built and on their servers but switched off for churches.
- AI assistants through MCP: `sp mcp` is a stdio MCP server (protocol revisions 2024-11-05 to 2026-07-28); one-click "Add" for Claude Desktop/Code, ChatGPT/Codex, Gemini, Grok Build, Cursor, VS Code/Copilot and Antigravity; three levels (Off, Prepare, Prepare and run the screens). Tools: get_status, search_songs, read_song, look_up_bible, search_bible, list_bibles, list_playlists, read_playlist, list_media, list_messages, create_song, create_playlist, add_to_playlist, install_bible, remove_from_playlist (asks), show_song, show_playlist_item, show_bible_passage, next_slide, previous_slide, clear_screens, show_message (all asking the person each time); resources `softpresenter://status`, `/playlists`, `/slide/live`; at most 120 calls per minute.
- Not present: Planning Center, CCLI SongSelect link-up or usage reporting (planned), MIDI, DMX, Stream Deck (hardware control "through the command line for now"), timecode.

### Cloud, sync and collaboration

- No account and no cloud sync of the church's own data. Everything sits in a local folder the user can back up. Network use: Bible and songbook downloads, NDI download, Remote Control on the local network, VoxLive, Canva, TimelyChurch, the update check, FFmpeg download on Windows, and the anonymous reports. A "Report a Problem or Ask for Something" window sends text (and, if ticked, the computer details and a cleaned log of up to 200 lines) to `reports.softpresenter.com`.

### Import and export

- Songs: SoftPresenter's own text and `.sppres`, `.sppack`; plain text in any common encoding (UTF-8, UTF-16, older Windows code pages for Russian, Ukrainian and Western European); lyric-service files (title, sections, footer with number, writers, copyright); ChordPro; rich text; Word and OpenDocument (macOS); SoftProjector `spData.sqlite`, `.sps` songbooks, downloaded songbook zips (e.g. `pv3300.zip`), including its chorus-after-every-verse behaviour and Russian/Ukrainian part names; ProPresenter 7 `.pro` documents, library folders and `.proBundle` bundles (with pictures and videos; a library of 4,372 songs imports in about a third of a second).
- Imported titles and words are tidied (garbled UTF-8 titles repaired, NFC normalisation, spacing, "* * *" separators, slides over 8 lines split in two).
- Slides: `.pptx`, `.ppsx`, `.key`, `.odp`, `.ppt`, `.pps`, PDF, pictures.
- Export: song packs; Export Songs. Not yet: EasyWorship, OpenLP and FreeShow files (stated on the site).
- Settings › Song files › "Find songs on this computer" scans Documents, Downloads, Desktop and SoftProjector's folder (and any added folder), lists what it found, and imports only what is ticked.
- Playlists and media from other software are the first item on the roadmap.

### App, settings and languages

- UI languages: English, Spanish, Russian, Ukrainian, German (locale tables in `crates/sp-app/locales/{de,es,ru,uk}`); German and Spanish texts "haven't been read by a speaker yet". Search finds ё/е and accented letters either way and A–Z follows each alphabet.
- Interface size: Automatic (up to 125%), or 80%, 90%, 100%, 125%, 150%, 175%.
- First-start setup (welcome plus: languages, songs, Bibles, screens, Ready) says what the OS will ask permission for. Settings › About: version, Check for updates, What's new (offline), anonymous-reports switch, Report or Request.
- Anonymous usage reports (fixed field list in `docs/anonymous-reports.md`): app/system versions, CPU/memory/graphics/display facts, per-minute CPU and draw times, kinds of content on screen (never titles), crash locations and a random install id; one report every 15 minutes; 90-day retention on a Cloudflare-run server; on by default except in the EU, Iceland, Liechtenstein, Norway and the UK, where they are off until switched on; "See what's sent" shows the next report in full.
- Data location: `~/Documents/SoftPresenter/` on a Mac (Songs, Themes, Images, Bibles, playlists…), `~/.local/share/softpresenter/` on Linux, `%APPDATA%\SoftPresenter` on Windows. Secrets (Canva, VoxLive, TimelyChurch) are kept in the OS store (Keychain, Credential Manager, Secret Service).

### Licensing and pricing

- Free; GPL-3.0-or-later with an additional permission (GPL §7) for NDI and DeckLink libraries installed separately; the GPL gives no rights to the name "SoftPresenter" (altered versions must be renamed). FFmpeg is an LGPL build run as a separate program; NDI's runtime is opened at run time and never linked or shipped. Bibles keep their own terms (`docs/licences/bibles.md`).
- GitHub Sponsors (once or monthly) to pay for code signing for Mac and Windows, update/report servers and test machines.
- Not covered by the app: the church's CCLI licence (the app only prints its number and the copyright line).

## Innovative ideas

1. **A "Next:" line that matches the Next key.** The preview always says what the next press will show ("Next: Verse 2", "Next: nothing — end of the playlist").
2. **Refusals as chips, not dialogs.** A blocked action shows a brief dark chip for about 2.4 seconds, and real problems collect in one status button with the last 40 notices.
3. **No save button.** Every change is written as it is made. Files changed outside the app (an editor, a script or an AI agent) are noticed, and never overwritten without asking.
4. **Four translations verse by verse, across numbering systems.** For example Psalm 23 in KJV beside Psalm 22 in the Russian Synodal. References are read as typed in English, Russian, Ukrainian, German and Spanish forms.
5. **Hash-pinned downloadable Bibles and songbooks.** 77 Bibles in 29 languages and 15 church songbooks are installed on demand, each file's SHA-256 checked against the app.
6. **Scriptable library.** An `sp` command line exposes notices and library tidying, with a backup before fixes.

## Tech stack

### Confirmed

- **Language and build:** Rust, edition 2024, toolchain pinned to 1.100.0 (`rust-toolchain.toml`); Cargo workspace (`resolver = "3"`) with crates `sp-app` (binary `softpresenter`, about 227,000 lines), `sp-model` (slides, groups, themes, song text parser), `sp-engine` (what is live and the commands that change it, no windows), `sp-render`, `sp-bible`, `sp-ndi`, `sp-decklink`, `sp-video`, `sp-wayland`, `sp-winapi`, `sp-mirror` (separate program `softpresenter-mirror`). `unsafe_code` is forbidden workspace-wide and denied (with documented unsafe blocks) in the FFI crates.
- **UI toolkit:** `egui` 0.37 with `egui-wgpu` and `egui-winit` 0.37, windowing by `winit` 0.30.13 (all pinned exactly; "graphics crates change their APIs between releases"). Native menu bar on macOS via `muda` 0.21.2. File dialogs: `rfd` 0.17 (task dialogs with common-controls v6 on Windows). Trash: `trash` 5.
- **Output rendering:** `vello` 0.12.0 (GPU compute vector renderer) via a patched copy in `third_party/vello` (GPU scratch buffers sized to what is drawn instead of a constant ~165 MB, bounds-checked shaders); text layout by `parley` 0.13.0 with a patched `fontique` (reads font files into memory instead of mapping them); patched `naga` and `wgpu-hal` 30.0.2 (so Intel Mac graphics accept the compute shaders); `wgpu` 30. Backends seen in source: Metal on macOS, DirectX 12 and Vulkan on Windows, Vulkan (and GL) on Linux; a CPU "no graphics driver" path on Windows. Slides are drawn by their own renderer apart from the operator's window.
- **Video and audio:** on macOS, AVFoundation (via `objc2-av-foundation`, Core Video, Metal textures) first, FFmpeg second; on Windows and Linux, an LGPL FFmpeg 9.0.2 build shipped beside the program (`ffmpeg`, `ffprobe`, run as separate processes: `--disable-encoders --enable-encoder=rawvideo,pcm_f32le`, `--disable-protocols --enable-protocol=file,pipe`; `scripts/build-ffmpeg.sh`; Windows copy fetched from the project's `ffmpeg-windows-9.0.2` release, with SHA-256 pinned, if missing). Audio via `rodio` 0.21 (mp3, wav, flac, mp4/aac, vorbis, aiff through symphonia) and FFmpeg.
- **Web pages on slides:** `objc2-web-kit` (WKWebView, drawn off-screen) on macOS only.
- **Documents and formats:** `quick-xml` 0.41 (Bible XML), `roxmltree` 0.21 (PPTX; refuses DTDs), `zip` 9.5 + `flate2` (song packs, bundles), `image` 0.25 (png, jpeg, webp, bmp, gif), `png`, `icu_normalizer` (NFC), `unicode-segmentation`, `serde`/`serde_json`, `uuid`, `chrono`. No SQL database in the dependency list: songs, themes, playlists, libraries, screens and settings are JSON files in a data folder. SoftProjector's SQLite (`spData.sqlite`) is read by the importer (the manifest lists no SQLite crate; the reader is part of the app's own code).
- **Networking for remote and control:** an embedded HTTPS server on `axum` 0.8 / `hyper` 1 / `tokio` 1.54 with `tokio-rustls` 0.26 (ring) and a self-signed certificate made by `rcgen` 0.14 on first start (valid 396 days, SAN: the computer's `.local` name and `localhost`); WebSocket for live state; passwords stored as argon2id hashes (`argon2`), tokens in `Secure; HttpOnly; SameSite=Strict` cookies, rate limiting on bad passwords; mDNS (`mdns-sd` 0.22) for finding the computer (announcements off by default). The page itself is plain JavaScript (`crates/sp-app/src/remote/page/app.js`, 8,150 lines; `login.js`, 1,886 lines) with its own `html` template helper that never reads values as markup. The `sp` CLI and MCP server talk to the app over a local control socket (a Unix socket; `uds_windows` on Windows).
- **Broadcast:** `sp-ndi` loads NDI's runtime at run time with `libloading` (declarations follow the NDI SDK headers; `grafton-ndi` only for optional examples); `sp-decklink` has a small C++ bridge built with `cc` against Blackmagic's DeckLink SDK 16.0 headers kept unchanged in `third_party/decklink-sdk`.
- **Screen mirroring:** `sp-mirror` (plist, mdns-sd, aes/ctr, ring, sha2, httparse, socket2) implements an AirPlay receiver as its own GPL program.
- **Platform glue:** `security-framework` and Core Graphics bindings on macOS; `windows-sys` 0.61 (display, power, shutdown, registry, shell, security) on Windows; a patched `smithay-clipboard` 0.7.3 plus `sp-wayland` so files can be dragged onto a Wayland window; `sp-wayland` is tested by a script that runs a private headless GNOME Shell.
- **Cloud backend:** reports go to `reports.softpresenter.com` on Cloudflare (PRIVACY.md). Bible and songbook downloads use `ureq` 3 and `sha2`. The Cloudflare worker's source is not in the checked-out tree.
- **Packaging and updater:** `scripts/macos-app.sh` (universal `.app`, ad hoc signed, built for `aarch64` and `x86_64`), `scripts/windows-package.sh` (a zip: `SoftPresenter.exe`, `ffmpeg.exe`, `ffprobe.exe`, sample backgrounds, licences and a READ ME; cross-built on a Mac with `mingw-w64` for `x86_64-pc-windows-gnu`; unsigned), `scripts/linux-deb.sh` (a `.deb` built on Ubuntu 22.04 with FFmpeg and menu entries). GitHub Actions: `ci.yml` (Mac build, lints, sp-render tests, tests, end-to-end tests in two parts), `linux.yml`, `linux-package.yml`, `windows.yml`, and `release.yml` (waits for green checks on all three systems, builds the three downloads from a tag, then creates a draft pre-release from `CHANGELOG.md`; never publishes by itself). The public build only checks for a newer version (GitHub releases, 10-second timeout) and sends `SoftPresenter/<version>` as its user agent; it does not install updates.
- **Fonts and assets:** SoftPresenter Sans (OFL) in `crates/sp-render/fonts`; Bible texts and backgrounds in `assets/`; a Python script (`assets/backgrounds/make_backgrounds.py`) generates the sample backgrounds.
- **OS requirements:** macOS 11 (Big Sur) or later (Apple silicon and Intel); Windows 10/11 64-bit; Linux 64-bit Intel/AMD on Ubuntu 22.04+, Linux Mint 21+, Debian 12+ (`apt` package). DeckLink needs Blackmagic Desktop Video 16.0+; NDI is optional.
- **Tests:** `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace` with `SOFTPRESENTER_QUIET=1`; picture tests in `sp-render` need a GPU and macOS system font; `AGENTS.md` (399 lines) gives rules for AI coding agents (the repo was largely developed with AI agent assistance, per `AGENTS.md`, `docs/superpowers/` plans and the commit style).

### Inferred

- The operator window and audience screens are separate wgpu surfaces and renderers (the notes mention two renderers and "the screens never wait for the operator's window"), so a busy operator UI cannot stall an output; the `sp-engine` crate being "no windows" suggests the model/command layer is shared by the UI, CLI, remote and MCP (the docs say all of them send the same commands).
- Windows video most likely arrives as raw frames piped from `ffmpeg` (the build enables only the `rawvideo` and `pcm_f32le` encoders and the `pipe` protocol), decoded on the graphics chip where possible (the dev.13 notes say so for Windows).
- The Windows package is built on a Mac with mingw-w64 (stated by the release workflow) rather than MSVC; the app embeds a manifest for common-controls v6.
- The Linux build presumably uses X11 or Wayland through winit (Wayland drag-and-drop fixes exist), with the DeckLink and NDI paths shared with macOS.
- The report server is a Cloudflare Worker with request logs disabled; its code isn't public.
- Because Bibles, songs and settings are plain JSON/zip files, "database" in the usual sense is absent; searching is done in memory (the site claims a chapter lookup in about 2 ms on an Apple M3 Max).

## Sources

- https://github.com/esraell/SoftPresenter (clone of master at 572bd947; README.md, CHANGELOG.md, Cargo.toml, rust-toolchain.toml, `crates/*/Cargo.toml`, NOTICE.md, ADDITIONAL-PERMISSION.md, PRIVACY.md, AGENTS.md)
- https://github.com/esraell/SoftPresenter/blob/master/docs/features.md
- https://github.com/esraell/SoftPresenter/blob/master/docs/roadmap.md
- https://github.com/esraell/SoftPresenter/blob/master/docs/cli.md
- https://github.com/esraell/SoftPresenter/blob/master/docs/mcp.md
- https://github.com/esraell/SoftPresenter/blob/master/docs/remote-api.md
- https://github.com/esraell/SoftPresenter/blob/master/docs/timelychurch.md
- https://github.com/esraell/SoftPresenter/blob/master/third_party/vello/PROVENANCE.md
- https://github.com/esraell/SoftPresenter/blob/master/.github/workflows/release.yml (and ci.yml, linux.yml, windows.yml, linux-package.yml)
- https://github.com/esraell/SoftPresenter/blob/master/scripts/build-ffmpeg.sh
- https://github.com/esraell/SoftPresenter/releases (API: releases, tags, assets, release bodies for bibles-1 to bibles-4, ffmpeg-windows-9.0.2, v0.9.0-dev.32)
- https://github.com/esraell/SoftPresenter/issues (issues 1 to 6)
- https://api.github.com/repos/esraell/SoftPresenter and https://api.github.com/users/esraell
- https://softpresenter.com/ and https://softpresenter.com/download/
- https://softpresenter.com/llms.txt and https://softpresenter.com/llms-full.txt
- https://softpresenter.com/press/
- https://softpresenter.com/softprojector/
- https://voxlive.app (maker's other product, checked only to confirm it exists)
- https://sourceforge.net/p/softprojector (background on the project that inspired it; a web search found no third-party reviews or news articles on SoftPresenter itself)
