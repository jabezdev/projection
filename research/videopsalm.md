# VideoPsalm

VideoPsalm is free worship presentation software for Windows that projects song lyrics (with optional chords), Bible verses, images, videos, PowerPoint files and a few other document types for church services. The sources name no company. The only public author is an individual or very small team, with the vendor listed in third-party directories as "founded 2011, France/Switzerland". On the official site the owner replies to comments as "VideoPsalm" and as "Marc"; the contributor page lists a "Marc" for the French translation (France). The first public release, version 1.1, is dated 24 October 2011, and the site footer reads "© 2011-2026". It is freeware under a self-written "mission-ware" licence: free for any number of PCs, not to be sold, and users are morally asked to pray for or support missionaries. It is closed source (no public repository was found) and runs natively on Windows only (Windows XP through 11 per the download page). The current recommended version is **1.29, released 19 February 2025**; no later release was found as of the research date. This file was researched on 2 December 2026 from the official site videopsalm.org (home, features, how-to, download, list of changes, contributors), the older official Weebly help sites (myvideopsalm.weebly.com), the licence file, HTTP headers of the installer downloads, and third-party listings (Capterra, SourceForge, G2, Softpedia, OBS forum) as surfaced by search snippets only, because several of those sites block automated fetches.

## Development history

Source for every row below is the official "List of Changes" page (https://videopsalm.org/list-of-changes/) unless stated. Dates are as printed there. The changelog lists entries newest first; the 1.27 beta series is a long run of dated beta builds.

| When | Version | What landed |
|---|---|---|
| 24 Oct 2011 | 1.1 | First version. |
| 12 Nov 2011 | 1.2 | 10 song search methods across song fields; single-click display (double-click still works); "snowflake" button to freeze the presentation screen; red pushpin to pin the style level; transition duration stored in ms; Bible book abbreviations; displayed slide highlighted in blue; new icon (screen instead of torch). |
| 13 Nov / 16 Nov 2011 | 1.3, 1.4 | Fixes: undefined Bible book abbreviation, chord gap with dashed lyrics; opening a slideshow created on another PC; font size stored proportionally to screen size. |
| 26 Nov 2011 | 1.5 | Chord input mode (typing "D" inserts [D]); chord display in ABC or Do-Re-Mi with automatic transposition via a song "Capo" property; ribbon shortcuts (press Alt); search only in title / search songs with chords. Chord format changed from `<>` to ChordPro `[]`. |
| 3 Jan 2012 | 1.6 | Background video loops; videos, PowerPoints and slideshow pictures in the agenda; bilingual display of song verses and Bible verses; black-screen-between-songs option; about 40 skins; Style explorer; splash screen; screen-ratio previews; live handling of resolution, ratio, screen count and screen swap changes; F1 contextual help; hide unused songbooks. |
| 6 Jan 2012 | 1.7 | Keyboard shortcut for wireless presentation devices (clickers); mouse cursor hidden over the presentation screen. |
| 26 Mar 2012 | 1.8 | Better OpenSong import (verse order, chords); header/footer fields (title, author, composer, songbook, copyright, church licence/CCLI, free text, Bible book, chapter, verse, position such as "verse 3/5"); screensaver and power saving disabled while projecting; Style explorer navigation bar; video sound no longer broadcast twice. |
| 26 Sep 2012 | 1.9 ("Australia/Sydney/Hillsong version") | Portable VideoPsalm; backup and restore of songbooks, Bibles, images, videos; VideoPsalm Online Library; song and Bible import from several well-known programs; update notification; copy/move song between songbooks; multilingual interface. |
| 4 Nov 2012 | 1.10 | Convert a Bible verse into a songbook song; Ctrl+number to add the nth search result; EasyWorship song import; import fixes for OpenSong, MediaShout, OpenLP, EasySlides Bibles. |
| 13 Apr 2013 | 1.11 | Video playback controls; two chord editing modes (chords over lyrics, ChordPro text); auto-advance at an interval; agenda summary copy as text; song search by number plus songbook abbreviation (e.g. "soc204"); better PowerPoint control; 99 Bibles in about 50 languages in the Online Library; new import filters (WebAsaph, EasySlides Bibles, ChordPro); slide shortcuts 1-9/0, C, Ctrl+1-9, E, X. Known bug listed: duplicating slideshow/video/PowerPoint agenda items raised an exception (fixed in 1.12). PowerPoint control needed PowerPoint 2010/2013. |
| 7 Jul 2013 | 1.12 | PowerPoint 2003/2007/2010/2013 compatibility; toolbar button disappearance fix; agenda stability; fixes for OpenSong song import, EasySlides and OpenLP Bible import, MediaShout songs, capo chord display. |
| 24 Aug 2013 | 1.13 | Bible verse search by words (search starts after more than three characters, ignores punctuation, case and diacritics); VerseView import; click-to-advance in single-screen mode; cloned songbooks picked up at start; smooth scrolling; settings stored in per-library files. |
| 19 Apr 2014 | 1.14 | Per-word formatting in slides (italic, bold, underline, strikethrough, font, size, colour, stroke); simplified RTL-capable lyrics editor (Arabic, Hebrew); background brightness adjustment; multi-select agenda moves; automatic bilingual Bible display; "Copy agenda" includes lyrics and verses; PowerPoint looping and "Next" button inside animated slides; online-library keyword search; notification options; preferences stored only in Settings.json and CommonSettings.json (previously partly in the registry, which caused crashes); more shortcuts. |
| 16 May 2015 (beta) | 1.15 Beta | MP3 assigned to a song and played automatically; live camera video as background; image/video thumbnails and keyword search; touch-optimised layout (Surface-type tablets); animated alert message, clock, stopwatch and countdown; new importers (CCLI .usr, OSI, Wycliffe) and fixes (EasyWorship, OpenSong, text, PowerPoint, Psalmo, OpenLyrics); CCLI .usr dropped into the agenda also creates a CCLI songbook; hide bass chords; sleep prevention while presenting; default skin Office 2010 Blue; Ctrl+R shortcut for the snowflake. |
| 25 May 2015 | 1.16 | Fixes the 1.15 "background image bug"; pushpin button visible again by default. |
| 1 Aug / 7 Aug / 24 Aug 2017 | 1.17, 1.18, 1.19 | New labels/translations; song editor layout on high-density screens; audio/agenda compatibility between 1.16 and 1.18; Bible wrap setting update; video last image hidden on new video; startup "SQLite Interop" error removed; translations to English, Spanish, Portuguese, French, German, Czech, Dutch, Afrikaans, Lithuanian. |
| 2 Dec 2017 | 1.20 | Mostly old-bug fixes; high-DPI (192 dpi) support; reduces text resolution on very-high-resolution screens; memory-leak and "out of memory" fixes; temp files given an extension (BitDefender); EasyWorship 2006 import; OpenLP 2.1 import (SQLite DB must be converted first); 4 new skins (50 total). |
| 24 Feb 2018 | 1.21 | MSI installer replaces the .exe setup; up to 30% faster start; high-DPI support; new sunflower icon; better Lyrix import; native SongPro import; many regressions fixed. |
| 25 Aug 2018 | 1.22 | 8 more text animations/transitions; better right-to-left support and automatic RTL window layout; culture-specific search; ZionWorx 2.6 import; setup with folder selection; double-click an agenda file to open VideoPsalm; font styles restored (missing since 1.20). |
| 9 Nov 2018 | 1.23 | Stage view improvements; improved Wycliffe Bible import; startup in 7 seconds instead of 20; both Bible names shown in bilingual display; configurable screen-ratio band colour and PowerPoint thumbnail width. |
| 2019-2020 | 1.24 / 1.25 | Test versions with several bugs, removed from the site. |
| 1 Jun 2020 | 1.26 | Faster PowerPoint loading (documents with thousands of slides), PowerPoint integrated into the presentation screen; integrated video codecs and "all video formats", fluid rendering, gallery thumbnails; image rotation; faster startup; WorshipCenter Pro and Worship Him import; stage view with current + next verse or current only; mouse cursor option; Chinese word search; default "Base" text size 70; 64-bit fixes for MediaShout, EasySlide, Lyrix, SongPro, WorshipCenter Pro, Worship Him imports. |
| 30 Jan 2022 (1.27 Beta) | 1.27 Beta | Large rewrite batch: floating window for body/header/footer size and location; limit lines or characters per song verse; translation dialog with Google Translate for contributors; single-click monitor switcher; RTL for Arabic/Hebrew; song verse order; 120 song icons; Bible selection search; several Bible verses per slide; faster startup, agenda open and save; style-level badges (replace Style Explorer); names and replaceable files for image/video/audio/PowerPoint/Excel/Word/PDF agenda items; disable video hardware acceleration; new languages (Tamil, Kurdish, Spanish Colombia); PDF fit to width; Ministry Manager stage view (contributed by Brad Wickett); improved webcam support; F5 play/pause for video/audio; I/O keys set video range; X toggles PowerPoint slide visibility; temp folder configurable; video loops without black flash; "very fast" PowerPoint load. |
| 20 Mar 2022 | 1.27 Beta | New YouTube agenda item type; header/footer templates at any style level; pushpin button returns; setting to hide the style-level flyout. |
| 24 Apr / 1 Jun / 9 Jul 2022 | 1.27 Beta | Bug-fix builds; 9 Jul adds "Reopen recent agenda", settings to hide the wait form and show/hide songbook abbreviation, song number and Bible abbreviation in the agenda, a songbook template field in header/footer, verse sequence with highlighted current verse, read-only songbooks and Bibles. |
| 13 Oct 2022 | 1.27 Beta | Preferred style level for songs and Bibles; 20 predefined clocks, resizable and movable, analogue and digital, AM/PM and military time, custom clock designs; song search finds digits in lyrics; no empty line between two bilingual Bible verses; favourite Bibles; single-click Bible selection returns. |
| 1 Jan / 28 Jan 2023 | 1.27 Beta | About 30 and then about 10 bug fixes, many regressions from before 1.26. |
| 6 Aug 2023 | 1.27 Beta | Bible versification switch between English, Russian and French (natural bilingual display across versifications); max characters/words per slide spread over the last two slides to avoid orphan words; whole Bible reference in header/footer; PowerPoint, CCLI and text import corrections; about 20 bug fixes. |
| 17 Nov / 24 Nov / 21 Dec 2023 | 1.27 Beta | Slide-panel shortcuts restored; chord display fixes; verse order additions; high-DPI colour dropdowns; Bible verse splitting fix; clickable splitters and full panel collapse; Ctrl+S save and F6 focus slide panel; "McSkin" skin removed as buggy; about 20 bug fixes (17 Nov); PowerPoint preview panel restored after a PowerPoint (24 Nov); default layout for first run, larger default Bible header and songbook/Bible footer fonts, 5% margins, crash fixes, Alt+S restored (21 Dec). |
| 18 Feb 2024 | 1.27 Beta | Stage view can show the whole song; Bible verse selection shortcuts Ctrl+* Ctrl+/ (increase) and Shift+* Shift+/ (decrease); selectable video audio channel (marked "not quite finished"); French typography for "fr"; songbook verse deselection fix. |
| 11 Feb 2025 | 1.27 (final) | New website videopsalm.org; PowerPoint display fixed in all conditions; new font colour gallery with better contrast; Bible favourites context menu; song IDs up to 8 digits; Windows Aero Peek automatically disabled on the presentation screen. |
| 12 Feb 2025 | 1.28 | No crash on PCs without the "Century Gothic" font; more early labels so error messages are translated. |
| 19 Feb 2025 | 1.29 | Copy/paste between the lyrics editor and Microsoft Office works again; message when the Windows user cannot write to the VideoPsalm document folder; PowerPoint can be controlled while the PowerPoint application is not active. Marked "Recommended version" on the download page. |

Other dated facts from the official site:

- Download page lists these installers: 1.29 (19 Feb 2025), 1.26 (1 Jun 2020), 1.23 (9 Nov 2018, "84 Mb"), a link labelled "VERSION 1.26, Mai 25, 2015, 30 Mb" that points to `VideoPsalmInstall_1_16.exe` (the label has a typo; it is the 1.16 build), and 1.10 (4 Nov 2012, "22 Mb").
- HTTP headers (checked 2 Dec 2026): `VideoPsalmInstall_1_29.msi` is 253,067,808 bytes (Last-Modified 20 Feb 2025); `VideoPsalmInstall_1_26.msi` is 219,984,104 bytes (Last-Modified 14 Jan 2025, apparently a re-upload); `VideoPsalmInstall_1_23.msi` is 84,696,446 bytes (14 Jan 2025). The jump from 85 MB to 220 MB matches the 1.26 note about integrated video codecs.
- In a 2020 comment the author said 1.27 was "due around January 2021"; the first 1.27 beta in the changelog is dated 30 Jan 2022 and the final 1.27 is 11 Feb 2025.
- The contact form's version dropdown offers N/A, 1.29, 1.26, 1.23, 1.16.

### Patterns

- **Cadence.** Dense releases in 2011-2014 (about 14 versions in under 3 years), then a 2015 beta/final pair, a gap until August 2017, a 2017-2018 burst (1.17-1.23), a 19-month gap to 1.26 (June 2020), and a very long 1.27 beta period (Jan 2022 to Feb 2025, 13 dated beta builds) before a rapid final, 1.28 and 1.29 in the same week of February 2025. After 19 Feb 2025 no further release is listed; the site's blog comments continue through at least May 2026.
- **Beta channel.** Betas are published openly as numbered builds on the same changelog (1.15 Beta, 1.27 Beta). Unstable builds were pulled (1.24/1.25 "removed from the site"). The text says each version is "100% compatible with earlier versions" and rollback is uninstall then install an older version.
- **Direction.** Moved from basic lyrics/Bible projection (2011) to chords, bilingual display, PowerPoint control, video backgrounds, a stage view, clocks and alerts, CCLI import, right-to-left languages, high-DPI support and per-level style control. The 2022-2024 work focuses on style-level controls, Bible versification, stage view and stability.
- **Recurring themes in fixes.** Many import fixes (OpenSong, EasyWorship, MediaShout, OpenLP, EasySlides, CCLI), PowerPoint control/display fixes in nearly every era, high-DPI/layout fixes, shortcut regressions, crash fixes tied to missing fonts or file permissions, and video playback fixes (black flash at loop end, hardware acceleration).
- **Ownership.** No company, acquisition or ownership change is mentioned anywhere. The site moved from Weebly (and a Wix forum) to a WordPress site at videopsalm.org with the 1.27 release in February 2025; older Weebly pages remain online and are still linked from the new site.
- **Pricing.** Never charged. The licence forbids selling it or bundling it with a paid support service. No subscription or paid tier exists.
- **Controversies.** None found in the sources. User comments repeatedly request a Mac version, a mobile/phone remote, NDI/OBS integration, global hotkeys (for Stream Deck) and chords in stage view; the site's own features page still lists a mobile app and WiFi remote under "Coming soon".

## Features (current version)

Feature statements come from the official features page (https://videopsalm.org/features/), the home page, the list of changes and the help articles. Everything is free; there is no Pro tier.

### Service planning / playlist (the "agenda")

- The service plan is called an **agenda**. It holds songs, Bible verses, announcements, images/slideshows, standalone videos, audio files, PowerPoint, Word, Excel and PDF documents, web pages, YouTube links and LibreOffice documents (features page lists Web pages, PDF, Microsoft Word, YouTube; LibreOffice documents under "Even more features").
- Drag and drop from the desktop into the agenda for CCLI .usr songs, slideshow images, videos and PowerPoints. A web address can also be dropped in.
- Agenda files are portable between home and church PCs and can live in pCloud, Dropbox or OneDrive folders. Agenda items can be given meaningful names and their file can be replaced if moved.
- Multi-select and reorder agenda items; Ctrl+drag clones an item; "Copy agenda" puts the song/verse list (including CCLI numbers) on the Windows clipboard; the agenda summary can be pasted as text (for example to email the song list).
- Items can chain with transitions ("agenda item transition", used for bilingual display); "preselection of item transition"; looping of songs, slideshows and other items; auto-advance at a time interval (since 1.11); "Reopen recent agenda" menu (1.27).
- A saved agenda can omit background images, slideshow images, video backgrounds, standalone videos and PowerPoints (1.14). "Decide when you save your changes" (explicit save). Ctrl+S saves, Ctrl+O opens.
- Opening an agenda may propagate song edits back into library songs; a documented option protects songs against changes propagated from agendas.

### Songs and lyrics

- Songs are organised in **songbooks**. Personal songbooks can sit beside standard ones; songbooks can be excluded from search, hidden, backed up, or marked read-only; songs can be copied or moved between songbooks; songbooks can be sorted by title or number; a songbook has a colour and a song an icon chosen from 120 icons.
- Search (instant, as you type) over title, lyrics, authors, composer, CCLI number, song id, theme, reference, chords and other song data, with 10 search methods (1.2). Punctuation, hyphens, case and diacritics are ignored; digits in lyrics can be searched (1.27). Typing songbook abbreviation plus number (e.g. "soc204") finds a numbered song. Full-text search is claimed to work with thousands of songs. Song IDs can have up to 8 digits.
- Lyrics editor: a word-processor style editor with unlimited undo/redo, text attributes (bold, italic, underline) and per-word highlighting/formatting; can be edited live during projection to correct a typo; the editor and displayed verse synchronise (1.27); copy/paste with Microsoft Office. A simplified editor accepts right-to-left input.
- Verse structure: verse tags (verse, chorus, etc.), a song verse order/sequence with the current verse highlighted, max lines or characters per verse, max words or characters per slide with even distribution on the last two slides, optional word wrap per songbook or globally, automatic splitting of long verses.
- Announcements and information are handled as a special "announcement/information songbook".
- An **MP3 can be associated with a song** and plays automatically while the lyrics are shown ("for churches that have no musicians").
- A "Create a CCLI songbook" function and a "Bible verse songbook" exist (Bible verses can be converted into editable songbook songs).
- Slide-position or rank number can be shown in the footer.
- Song protection: "Protect church songs (home and church PC)" feature.

### Chords and music

- Chords above lyrics in ABC (A-B-C) or Do-Re-Mi notation, with chord font, colour and size settings.
- Two chord input modes: chords over lyrics, or ChordPro text; compatible with the ChordPro notation (square brackets). Chord input mode inserts brackets automatically.
- Transposition and Capo property (with a visible control since 1.15); option to hide bass chords (for example C/A# shows as C).
- Chords can be searched. Chords are shown on the main presentation screen; as of comments dated 2015 and 2021 the stage view could not show chords (the later changelog does not announce a change).
- Planned but not delivered: printing a song booklet with or without chords is listed under "Coming soon".

### Bible / Scripture

- Bibles are downloaded from the **VideoPsalm Online Library** from inside the app or imported from other formats. Counts on the official pages differ by page and date: the home page claims 3000+ Bible translations in 2000+ languages (also "1900+ world languages") with 70+ English translations; the download page says 2000+ Bibles in 1300+ languages and 10,000+ songs; older Weebly pages say 300+ in 80+ languages and 400+ in 140+ languages. The how-to advises not to install too many Bibles because that slows start-up.
- Select a verse range by book/chapter/verse or by typing a reference (book abbreviations are supported); instant Bible verse search by words (since 1.13); keyboard shortcuts to widen or narrow the selection (Ctrl+* Ctrl+/ and Shift+* Shift+/).
- Switch translation with one click; the displayed verses are replaced by the new translation. Favourite Bibles with a context menu (1.27); Bible selection search; Old and New Testament in one list; book name colours; separate book names for selection and display; editable book names; book name language setting.
- Bilingual or multi-translation display: two or more Bible translations on the same slide, with both Bible names shown; verse versification switching between English, Russian and French (1.27 beta, Aug 2023).
- Several verses on one slide, verses split after a given number of characters, Bible default font size, verse number colour/size/font, header/footer with whole Bible reference; edit Bible verses and format individual words.
- Only Bibles containing the historically canonical books can be imported, and Bible texts are stored in an encrypted format that cannot be used outside VideoPsalm (licence file).
- Chinese word search works (1.26).

### Slides and presentations (PowerPoint / PDF / Word / Excel)

- **PowerPoint** files are added to the agenda and controlled through the installed Microsoft PowerPoint application (PowerPoint 2010 or 2013 originally; the 1.29 fix says it can control PowerPoint while that application is not activated). The in-app "Next" button advances animations inside a slide; clicking a thumbnail shows a slide at its first animation state; keyboard Up/Down skips in-slide animations; there was no "Previous" button in the 2014 article. PowerPoint looping, thumbnails in the preview panel (width configurable), "fast load" of documents with hundreds or thousands of slides, X key to toggle slide visibility. Wireless presenter clickers work.
- PDF, Word, Excel, LibreOffice and web pages are agenda items; PDF is displayed fit-to-width (1.27).
- Image slideshows with image folders, thumbnails gallery, rotation (right/left/mirror), and automatic looping of slides.

### Media (images, video, audio, backgrounds)

- Image gallery and video gallery with thumbnails; search/filter by keywords in file name and metadata (1.15); import images and videos into the galleries through the import assistant or by dragging.
- Backgrounds can be a colour or gradient, a still image, or a video loop, assigned at any style level (verse, song, songbook, Base). Background brightness can be adjusted; the background can be swapped in one click; a black thumbnail removes it.
- Standalone videos and video loops under lyrics; video player controls; video range start/end keys I and O; start-at time (e.g. 4:30); F5 plays/pauses video or audio; video audio channel selection (beta); disable hardware acceleration option; black flash at loop end removed (1.27); "integrated video codecs" and "support of all video formats" since 1.26.
- Audio files as agenda items with their own start and stop points.
- Automatic church logo display and three documented methods to show a background/logo between two songs; a black screen option between songs.
- Backgrounds can be imported free from the internet through documented sources (how-to article, content not read).

### Live input (cameras, NDI, capture)

- **Live camera/webcam**: a "Camera" button (shown only if a camera is detected) replaces the background with the live feed under the lyrics; shown on the live or preview screen; multiple cameras selectable from a drop-down; the button can be hidden in the Customization options so the operator does not show their face by mistake.
- No NDI input or output, SDI, or capture-card feature was found in any official page.

### Text styling and themes/templates

- **Hierarchical (cascading) styles**: each slide has three frames (body, header, footer) that can be moved and resized in the preview; style attributes (font, size, colour, background) are inherited from verse, song, songbook, down to a "Base" level; "preferred style level" for songs and Bibles; style-level badges explain where an attribute comes from.
- Text: bold, italic, underline, strikethrough, text alignment (left, right, top, middle, bottom), vertical centring, font fill colour, outline and shadow colours, drop shadow, outline, predefined text colours plus a font colour gallery, per-word colour, stroke colour, lower-third layout through margins, adjustable margins (default 5%).
- Header and footer templates with many fields (song title, author, composer, songbook name or abbreviation, copyright, church licence or CCLI, free text, Bible, book, chapter, verse, position).
- About 40 "skins" (50 after 1.20; the home page still says "around 40") change the application's own look; the default is Office 2010 Blue.
- Slides are resolution independent: "prepare an agenda on a 4/3 PC for a 16/9 projector" and view any screen aspect ratio in the preview.

### Transitions and animations

- Lyrics transitions (text animations; 8 more added in 1.22) and background transitions, selectable with one click; transition duration in milliseconds; the animation can be changed separately for songs and Bible verses.
- Alert messages slide in from the right.

### Audience output and multiple screens

- Output goes to a second monitor or projector; recommended Windows mode is "Extend". Since 1.27 the presentation screen can be selected in Options -> Presentation screen (check box or drop-down, instant switch, single-click monitor switcher); older behaviour moves the presentation to the other screen when the control window is dragged across.
- The single-screen mode lets the operator click on the presentation screen to advance, right-click to go back, double-click or Escape/End to exit.
- Screen saver and sleep are disabled while presenting; Windows Aero Peek is disabled on the presentation screen automatically (1.27); a "snowflake" button freezes the display; Ctrl+R toggles preview-while-live.
- Mouse cursor can be hidden on the presentation screen.
- Right-to-left layout for Arabic and Hebrew.

### Stage / confidence display

- A separate "stage view"/confidence window ("Message" tab -> Stage view -> Display) meant for a third monitor. It shows the current slide title, current slide text, slide type (verse/chorus), song progress, next song title, next slide text and type, and the current time.
- Settings (1.27): font size, colour, bold/italic/underline, font background, centred or left alignment, hide borders, next slide, footer, progress and time; current slide only or current plus next; can show the whole song (Feb 2024 beta). A "Ministry Manager Stage View" contributed by Brad Wickett exists (1.27).

### Remote control and mobile apps

- No network remote or mobile app exists. The features page lists "Universal WiFi remote control (Android, iPad, iPhone, tablets)" and "Mobile application" under "Coming Soon: Often Requested Features"; a comment from February 2026 asks again for a remote like EasyWorship's.
- Control options that do exist: keyboard (full keyboard operation, F5 start, Down/Page-Down/Right next, Up/Page-Up previous, Plus/Minus for next/previous agenda item, E breaks a loop, Home restarts a song, Ctrl+F search, Alt+S songbooks, Alt+B Bibles, Insert/Pause/Alt+A add to agenda, Del delete, Ctrl+PageUp/Down reorder, number keys 1-9/0 jump to verses, C next chord, Ctrl+1-9 chord, F6 focus slide panel), wireless presentation clickers (Kensington and Logitech remotes mentioned), and a touch-optimised mode for Windows tablets and touch laptops (bigger buttons).
- A commenter notes shortcuts only work when the VideoPsalm window has focus (relevant to Stream Deck or AutoHotkey use); the author did not announce global hotkeys in the replies shown.
- A "Viewer" mode (jump-start mode) hides the toolbar and ribbon; the pencil button switches to "Edit" mode. A "customize which commands are available" article exists.

### Broadcast and streaming

- Official statement: "Easily integrated with broadcasting apps like OBS, Streamlabs, X-Split" (Weebly home page, linking to a Facebook post "OBS Studio - VideoPsalm integration", which could not be read). The OBS forum mentions capturing the VideoPsalm output as a window source; there is no plugin.
- Lower-third display is possible by adjusting slide text margins; the stage view can be captured in OBS as a text-only feed (user comment).
- No NDI, alpha/key output or SDI is documented.

### Timers and messages

- Message tab: type an alert message, recall earlier messages from a drop-down, and display it with an animation; options for font, size, bold/italic/underline, font colour, background colour, transparency (2015 article).
- Clock, countdown and stopwatch behind the lyrics. Since 1.27 beta there are 20 predefined clocks (analogue and digital, AM/PM and military), resizable and positionable anywhere on screen, with the ability to add your own clock designs.

### Integrations

- **CCLI**: import of SongSelect .usr files, CCLI number stored per song and searchable, CCLI songbook, copy of agenda with CCLI numbers to the clipboard for song usage reporting ("CCLI reporting" on the features page). There is no live link to SongSelect.
- Import filters for CCLI .usr, ChordPro, EasySlides, EasyWorship (2006, 6 and 2009+), MediaShout, OpenLP (SQLite database, 2.1), OpenLyrics, OpenSong (with chords and verse order), Psalmo, plain text, VerseView, WebAsaph, ZionWorx 2.6, Lyrix, SongPro, WorshipCenter Pro, Worship Him, OSI, Wycliffe Bibles, and VideoPsalm Online Library. The features page also states "Compatible with OpenSong, ProPresenter, etc.".
- Third-party directories list OBS Studio, Streamlabs, XSplit Broadcaster and Microsoft Teams as integrations (Capterra, via search snippet; not stated on the vendor site).
- No Planning Center, MIDI, DMX or Stream Deck integration is documented by the vendor (users drive it with keyboard shortcuts from a Stream Deck or AutoHotkey, per comments).

### Cloud, sync and collaboration

- No VideoPsalm-hosted cloud, account or multi-user sync. The only online service is the VideoPsalm Online Library (songbooks, Bibles, languages, images/videos listed as available through the import assistant). Update, new songbook, new Bible and new language notifications can be turned on in options (1.14).
- Agenda files and libraries can be kept in synchronised folders (pCloud, Dropbox, OneDrive).
- "Can operate without any Internet connection"; there is an article for installing songbooks and Bibles on a PC without internet.

### Import / export and backup

- Backup and restore of songbooks, Bibles, images, videos and settings (Edit tab -> Backup). Backup to a USB stick can include the program itself, creating a **portable VideoPsalm**; the 2013 article says it may download the Microsoft .NET Framework or provide `dotNetFx40_Full_x86_x64.exe` for PCs without .NET 4.0. Restoring renames existing files to .ignore rather than overwriting.
- Uninstalling VideoPsalm does not remove songbooks, Bibles and settings.
- Songbook/agenda export is to the clipboard as text; there is no PDF/print export (print song booklet is "coming soon").

### App, settings and languages

- Ribbon user interface modelled on Microsoft Office, with Alt key shortcuts. Option to hide less used buttons, tooltips and the pushpin; customisable available commands; increase dialog font size; touch-optimised mode.
- Translatable interface: the home page says "Available in 28+ languages". The Weebly translations page lists, among others: Afrikaans, Arabic, Bulgarian, Catalan, Chinese (Simplified and Traditional), Czech, Danish, Dutch, English, Estonian, Persian, Finnish, French, German, Greek, Haitian Creole, Hebrew, Hindi, Hungarian, Indonesian, Italian, Japanese, Korean, Latvian, Lithuanian, Malay, Hmong Daw, Norwegian (Bokmål and Nynorsk), Polish, Portuguese (Brazil and Portugal), Romanian and more; the import assistant page says many were machine-translated and only English, German and French were fully done by hand at the time. The contributors page credits individual translators and songbook contributors from about 30 countries.
- Support: contact form, an email address, forum (Wix site), a Facebook group (Spanish/Latin American), and a YouTube tutorial channel; the site claims "24/7/365 email support" and "used in 170+ world countries".
- Settings are stored in `Settings.json` and `CommonSettings.json` and per-library files (1.13-1.14). Command-line option `/f=` selects a folder (1.27 fix).

### Licensing and pricing

- Free of charge, no tiers and no subscriptions mentioned anywhere. Terms of use (licence file "license-en.rtf"): "VideoPsalm is mission-ware", a free application for evangelical churches; usage carries a moral commitment to pray for or support missionaries; may be installed on as many PCs as wanted; must not be sold, provided via paid support or bundled with commercial software; provided "as is" with no warranty. Users are told copyright licences for songs (for example CCLI for English and German songs) and Bible excerpts remain their responsibility. The About page asks people who want to give money to support a missionary instead.

## Tech stack

### Confirmed

- **Platform and OS:** Windows only. Download page: "VideoPsalm for Windows 11, 10, 8, Seven, Vista and XP". The Weebly/quick-start comment (July 2025) says it is "only available natively on Windows"; Mac users run it in Boot Camp, VMware Fusion, Parallels or VirtualBox, and Wine "didn't work the last time I tried".
- **Packaging:** Windows Installer `.msi` since 1.21 ("Microsoft Windows MSI setup (no exe anymore)"); file names `VideoPsalmInstall_1_29.msi`, `_1_26.msi`, `_1_23.msi`, `VideoPsalmInstall_1_27_beta.msi` (Softpedia). 1.29 MSI is 253 MB, 1.23 is 85 MB. Older builds shipped as `.exe`. A portable mode copies the program and settings to a folder or USB stick. The download page also says "3 clicks is all you need to install".
- **Runtime:** Microsoft .NET Framework. The 2013 portable-install article says the PC may need .NET Framework 4.0 and ships `dotNetFx40_Full_x86_x64.exe`. The 1.19 note mentions an "SQLite Interop" startup error, which is the interop DLL of the .NET SQLite provider. Release notes also talk about "exceptions" raised in the app, which is consistent with a managed runtime but is not proof.
- **UI:** Desktop UI with a Microsoft Office-style ribbon, Office-like skins ("Office 2010 Blue" default, up to 50 skins, "McSkin" removed in 1.27), tab order on a "FormMain" form, and dropdown/colour pickers. 1.27 added high-DPI colour dropdown fixes.
- **Data storage:** Settings in JSON files (`Settings.json`, `CommonSettings.json`) and per-library files; songbooks, Bibles and agendas are separate files that can be copied via Windows Explorer ("If you copy (clone) a songbook via the Windows file explorer, it will be loaded when VideoPsalm starts"). OpenLP SQLite databases are read by the importer. Bible texts are stored in an encrypted format (licence).
- **Rendering of slides:** Resolution-independent slides (font sizes stored proportionally) rendered per screen; the app reduces text resolution on very-high-resolution screens to avoid filling video memory (1.20); Windows Aero Peek is disabled on the presentation screen.
- **Video/audio:** Since 1.26 "integrated video codecs (no need to install specific codecs anymore)" with "support of all video format" and a "disable hardware acceleration" option for new laptops with outdated drivers.
- **Office integration:** PowerPoint is displayed by the installed Microsoft PowerPoint application and driven from VideoPsalm (requires PowerPoint 2010/2013 or later; a 1.29 fix covers PowerPoint not being the active application). The 2014 article says a PowerPoint 2013 trial worked as a viewer-only installation.
- **Networking/cloud:** Only outbound HTTPS to the VideoPsalm Online Library and update checks. There is no server, web remote or mobile client.
- **Web presence:** The current site is WordPress with Elementor (from `wp-json` and Elementor assets on videopsalm.org); older help is on Weebly (`myvideopsalm.weebly.com`, `videopsalm.weebly.com`) and a Wix forum (`videopsalm.wixsite.com`).
- **Source availability:** No source repository or open-source licence found; licence file is proprietary freeware.

### Inferred

- The vendor never states the programming language. The combination of .NET Framework 4.0, "SQLite Interop", ".NET exceptions", a ribbon-style skinnable UI, and a "FormMain" form name (from the 1.27 note about tab order) points to a .NET WinForms-style desktop application, probably C#. (A testimonial on the home page from a C# developer praises the app but does not say what it is written in.) The skin/ribbon features suggest a third-party ribbon and skinning component suite, but no vendor is named.
- The video engine is not named. The 1.26 note ("integrated video codecs", the installer growing from 85 MB to 220 MB) suggests a bundled media library such as FFmpeg or LibVLC rather than reliance on Windows codecs, but this is a guess.
- The slide renderer is likely software or GDI+/WPF-based drawing in a full-screen window per monitor; no document names it.
- The encrypted Bible and songbook formats and the `.usr`/OpenSong importers are custom parsers; the on-disk song format is not documented.
- The app being 32-bit vs 64-bit is not stated; the 1.26 note says certain imports "also work on 64 bit systems", implying a 64-bit option or 64-bit host machines.

## Sources

- https://videopsalm.org/ (home page)
- https://videopsalm.org/features/
- https://videopsalm.org/download/
- https://videopsalm.org/list-of-changes/
- https://videopsalm.org/contributors/
- https://videopsalm.org/contact/
- https://videopsalm.org/how-to/ (index page listing all help articles)
- https://videopsalm.org/how-to/quick-start/ (includes the July 2025 Mac/Windows-only comment)
- https://videopsalm.org/how-to/the-videopsalm-panels/
- https://videopsalm.org/how-to/control-videopsalm-with-keyboard-shortcuts-without-a-mouse/
- https://videopsalm.org/how-to/display-and-setup-the-stage-view/
- https://videopsalm.org/how-to/video-camera-webcam-live-feed/
- https://videopsalm.org/download/VideoPsalmInstall_1_29.msi (HTTP headers only; reached via https://bit.ly/VideoPsalm_1_29_Setup)
- https://videopsalm.com/download/VideoPsalmInstall_1_26.msi (HTTP headers only; via https://bit.ly/VideoPsalm_1_26_Setup_com)
- https://www.videopsalm.com/download/VideoPsalmInstall_1_23.msi (HTTP headers only; via https://bit.ly/VideoPsalm_1_23_Setup_com_https)
- https://myvideopsalm.weebly.com/ (older English home page)
- https://myvideopsalm.weebly.com/about.html
- https://myvideopsalm.weebly.com/contact.html
- https://myvideopsalm.weebly.com/available-translations.html
- https://myvideopsalm.weebly.com/how-to-get-songbooks.html
- https://myvideopsalm.weebly.com/how-to-get-bibles.html
- https://myvideopsalm.weebly.com/how-to-import-songs-and-bibles-from-other-sources.html
- https://myvideopsalm.weebly.com/hierarchical-styles.html
- https://myvideopsalm.weebly.com/screen-resolution-and-ratio.html
- https://myvideopsalm.weebly.com/1/post/2014/03/how-to-control-videopsalm-with-a-keyboard-without-a-mouse.html
- https://myvideopsalm.weebly.com/blog/connect-videopsalm-to-a-video-projector-and-setup-your-monitors
- https://myvideopsalm.weebly.com/blog/how-to-display-and-setup-the-stage-view
- https://myvideopsalm.weebly.com/blog/display-live-video-stream-as-lyrics-background
- https://myvideopsalm.weebly.com/blog/display-an-animated-alert-message-at-the-bottom-of-the-screen
- https://myvideopsalm.weebly.com/blog/control-a-powerpoint-presentation-with-animations-inside-slides
- https://myvideopsalm.weebly.com/blog/how-to-backup-videopsalms-data-or-start-it-from-a-usb-stick-portable-videopsalm
- https://myvideopsalm.weebly.com/blog/add-a-songselect-ccli-usr-song-directly-into-the-agenda
- http://videopsalm.weebly.com/uploads/7/5/8/9/7589672/license-en.rtf (terms of use, reached via https://goo.gl/vvEvg)
- Search-result snippets only (pages blocked automated fetching): https://www.capterra.com/p/170174/VideoPsalm/ ; https://www.capterra.com/p/170174/VideoPsalm/reviews/ ; https://sourceforge.net/software/product/VideoPsalm ; https://www.g2.com/products/videopsalm/reviews ; https://www.softpedia.com/get/Others/Home-Education/VideoPsalm.shtml ; https://alternativeto.net/software/videopsalm/about ; https://www.krowdbase.com/software/videopsalm ; https://obsproject.com/forum/threads/church-video-software-videopsalm.172120/
- https://en.freedownloadmanager.org/Windows-PC/VideoPsalm-FREE.html (fetched, no useful facts extracted)
