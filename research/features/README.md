# Features across worship presenters

One file per feature (257 features, 115 products, 4967 entries). Each file lists the products that have the feature and how they build it, one line per product, with a link to the product's research file.

## How this was built

- The feature list started from the topics in `../decisions/`, and features were added when a product file showed one that was missing. The list is in `_taxonomy.txt`.
- First pass: every major product file and every `indie/` file was read for its features, innovative ideas and tech stack, skipping development history and sources.
- Gap pass: the first pass cut long lines, long files and tech stacks short. A second pass printed only the text the first pass had not shown (line tails, lines past the limit, intros and tech stacks of the major files) and added what it found. Both passes are checked off in `_tracker.md`.
- Entries include features that marketing only implies, for example a "scan to connect" screenshot counts as QR pairing, and a shipped Electron build counts as a Windows, macOS and Linux app when the file confirms the builds.
- Features a product explicitly lacks are usually left out. A few entries record a partial or stub version and say so.
- `indie-presenters.md` surveys 31 apps that all have their own `indie/` file, so it is covered through those files.

Counts are products listed, so they show how common a feature is, not how good each version is.

## Platform and app

| Feature | Products | What it covers |
|---|---:|---|
| [Windows app](windows.md) | 97 | Runs as a Windows desktop app |
| [macOS app](macos.md) | 63 | Runs as a macOS desktop app |
| [Linux app](linux.md) | 52 | Runs as a Linux desktop app |
| [Browser-based app](web-app.md) | 38 | Operator or output runs in a web browser |
| [Phone/tablet as the presenter](mobile-presenter.md) | 18 | A phone or tablet runs the presentation itself |
| [TV and kiosk apps](tv-apps.md) | 16 | Apps for Fire TV, Android TV, Apple TV or kiosk boxes |
| [ARM / Raspberry Pi builds](raspberry-pi-arm.md) | 9 | Runs on ARM Linux or Raspberry Pi |
| [Portable install](portable-install.md) | 13 | Runs from a folder or USB stick without installing |
| [Works offline](offline-first.md) | 32 | Core features work without internet |
| [Auto-update](auto-update.md) | 53 | Checks for and installs updates from inside the app |
| [Beta / release channels](beta-channel.md) | 19 | Separate beta or pre-release update channel |
| [Signed installers](code-signing.md) | 20 | Signed or notarised installers (or notably unsigned) |
| [Telemetry and crash reports](telemetry-crash.md) | 26 | Usage analytics, crash reporting and how consent works |
| [Interface languages](interface-languages.md) | 71 | Translated operator interface |
| [Right-to-left text](rtl-text.md) | 11 | Arabic, Hebrew, Persian content |
| [Dark theme / UI themes](dark-theme.md) | 42 | Dark mode or selectable operator themes |
| [UI zoom and touch mode](ui-zoom-touch.md) | 11 | Interface scaling, touch-optimised controls |
| [First-run setup and onboarding](first-run-setup.md) | 12 | Wizards, tours, checklists, sample content |
| [Help, manuals and tutorials](help-tutorials.md) | 16 | Built-in help, contextual tips, videos, practice modes |
| [Profiles and workspaces](profiles-workspaces.md) | 12 | Separate settings/libraries per operator, church or event |
| [Accounts and sign-in](accounts-login.md) | 21 | App requires or offers a user account |
| [GPU and graphics settings](graphics-fallback.md) | 12 | Hardware acceleration toggles, renderer fallbacks, GPU choice |
| [Low-end hardware support](performance-budget.md) | 16 | Stated budgets or modes for weak computers |

## Output

| Feature | Products | What it covers |
|---|---:|---|
| [Multiple outputs](multiple-outputs.md) | 74 | More than one audience/stage output and how many |
| [Per-output looks and content](output-looks.md) | 28 | Different layers, styles or content per output |
| [Output layers](output-layers.md) | 11 | Separate background/slide/overlay/media layers |
| [Clear and blank keys](clear-keys.md) | 65 | Black, clear text, clear background, clear all, logo |
| [Restore after clear](restore-after-clear.md) | 6 | Undo a clear or return to last shown |
| [Logo screen](logo-screen.md) | 26 | Show a church logo between items |
| [Freeze output](freeze-output.md) | 8 | Hold the audience picture while working |
| [Single-monitor mode](single-monitor-mode.md) | 20 | Working with only one screen |
| [Display unplug/replug handling](display-hotplug.md) | 24 | Remembering and recovering projectors |
| [Identify screens and test patterns](identify-test-patterns.md) | 14 | Show screen numbers, calibration patterns |
| [Custom output geometry](output-geometry.md) | 12 | Pixel position/size, overscan, margins |
| [Aspect ratios and resolutions](aspect-resolution.md) | 13 | Per-output aspect ratio, canvas size, 4K |
| [Video walls and edge blending](video-wall-blending.md) | 6 | Grouped screens, edge blend, cropping |
| [Output masks](output-masks.md) | 4 | Masking shapes on outputs |
| [HDR and bit depth](hdr-bit-depth.md) | 1 | 10-bit or HDR output |
| [Windowed output](windowed-output.md) | 13 | Output in a normal window (for capture or demo) |
| [Keep display awake](keep-awake.md) | 10 | Block screensaver/sleep while presenting |
| [Hide mouse cursor](hide-cursor.md) | 5 | Cursor hidden on outputs |
| [Transparent output window](transparent-output.md) | 15 | Output that shows desktop or blends |
| [Output previews / multiview](output-preview-multiview.md) | 18 | Operator sees thumbnails of every output |

## Broadcast

| Feature | Products | What it covers |
|---|---:|---|
| [NDI output](ndi-output.md) | 35 | Send outputs as NDI sources (e.g. to OBS, vMix) |
| [NDI input](ndi-input.md) | 9 | Receive NDI sources into slides |
| [Open Media Transport (OMT)](omt.md) | 3 | OMT input or output |
| [SDI / DeckLink output](sdi-output.md) | 6 | Blackmagic or other SDI output |
| [Capture card / SDI input](capture-input.md) | 8 | Live video from capture hardware |
| [Alpha / key and fill output](alpha-key-fill.md) | 17 | True transparency, key and fill, premultiplied vs straight |
| [Chroma key colour mode](chroma-key-mode.md) | 15 | Solid key colour backgrounds for keyers |
| [Browser source output](browser-source.md) | 29 | Output served as a web page for OBS/vMix |
| [OBS control](obs-control.md) | 13 | Drive OBS scenes, streams or sources |
| [OBS dock mode](obs-dock.md) | 2 | App runs inside OBS as a dock |
| [Text / subtitle file output](text-file-output.md) | 3 | Current slide written to TXT, XML or SRT |
| [Direct streaming](rtmp-streaming.md) | 6 | RTMP, WebRTC or Icecast streaming from the app |
| [Output recording](output-recording.md) | 6 | Record outputs to video files |
| [Syphon / Spout](syphon-spout.md) | 2 | Mac/Windows GPU texture sharing |
| [ATEM switcher integration](atem-integration.md) | 3 | Blackmagic ATEM control |
| [Lower-third output](lower-third-output.md) | 18 | Dedicated lower-third output, strip or mode |

## Songs

| Feature | Products | What it covers |
|---|---:|---|
| [Song library](song-library.md) | 71 | How songs are stored and organised |
| [Song section labels](song-sections.md) | 32 | Verse/chorus labels and the set offered |
| [Section jump keys](section-jump-keys.md) | 21 | Keys that jump to chorus, verse n, bridge |
| [Section colours](section-colors.md) | 17 | Colour coding by section |
| [Arrangements / play order](arrangements.md) | 37 | Section order per song or per service |
| [Automatic chorus repeat](auto-chorus.md) | 14 | Chorus repeated after verses without retyping |
| [Multilingual lyrics](multilingual-lyrics.md) | 31 | Two or more languages per song and how shown |
| [Machine translation of lyrics](machine-translation.md) | 12 | Automatic translation of songs |
| [Plain-text song editor](text-song-editor.md) | 34 | Edit a whole song as text with markers |
| [Structured song editor](structured-song-editor.md) | 9 | Section cards, tree editors, per-line roles |
| [Smart paste of lyrics](smart-paste.md) | 25 | Detecting sections, stripping chords/credits on paste |
| [Edit while live](live-edit.md) | 14 | Fix typos while presenting |
| [Lines per slide / reflow](lines-per-slide.md) | 25 | Re-splitting lyrics into slides by line count |
| [Auto-fit text](auto-fit-text.md) | 35 | Shrink or grow text to fit |
| [Song search](song-search.md) | 47 | Search engine, ranking, fuzzy matching |
| [Song numbers and hymnals](song-numbers.md) | 16 | Songbook numbers, number entry |
| [Song metadata fields](song-metadata.md) | 12 | Author, copyright, key, tempo, custom fields |
| [Song tags and categories](song-tags.md) | 15 | Tags, categories, folders, favourites |
| [Library maintenance](library-maintenance.md) | 15 | Duplicate finders, tidy tools, quality flags |
| [Spell check](spell-check.md) | 10 | Spell checking in editors |
| [Auto-capitalisation](auto-capitalize.md) | 7 | Capitalising sacred words or line starts |
| [Bundled songs](bundled-songs.md) | 34 | Songs shipped with the app |
| [Online lyrics search](online-lyrics-search.md) | 24 | Lyrics fetched from web sources |
| [Song usage statistics](song-usage.md) | 20 | Play counts and usage reports |
| [CCLI SongSelect import](ccli-songselect.md) | 23 | Import from SongSelect (in-app or files) |
| [CCLI reporting](ccli-reporting.md) | 23 | Auto or assisted CCLI usage reporting |
| [Copyright and credits on slides](copyright-display.md) | 28 | Showing copyright/CCLI lines |
| [Song and slide notes](song-notes.md) | 15 | Notes visible to operator or stage only |
| [Audio attached to songs](song-audio.md) | 14 | Backing tracks or MP3 per song |
| [Timed lyrics (LRC, audio sync)](timed-lyrics.md) | 12 | Slides timed to audio or timestamps |
| [Title and end slides](title-and-end-slides.md) | 13 | Automatic title slide or end-of-song marker |
| [Per-song backgrounds](song-backgrounds.md) | 13 | Backgrounds stored with a song or section |
| [Bulk metadata editor](bulk-metadata-editor.md) | 3 | Grid editing of song metadata across the library |
| [Voice-following lyrics](speech-lyric-following.md) | 5 | Listens to singing and advances song slides automatically |

## Chords and music

| Feature | Products | What it covers |
|---|---:|---|
| [Chords](chords.md) | 35 | Storing and displaying chords |
| [Chord transposition](chord-transpose.md) | 28 | Changing key |
| [Per-device transposition](per-device-transpose.md) | 6 | Each musician transposes on their own device |
| [Nashville / numeric chords](nashville-numbers.md) | 6 | Number or roman numeral chords |
| [Capo support](capo.md) | 7 | Capo-aware chords |
| [Lead sheets and chord printing](chord-printing.md) | 13 | Printing chord charts and songbooks |
| [Metronome and tempo](metronome.md) | 6 | Metronome, BPM features |
| [Multitracks and backing tracks](multitracks.md) | 10 | MultiTracks, Loop, Playback, stems, pads |
| [Sheet music and notation](sheet-music.md) | 5 | Musical notation display |
| [ChordPro and chord-sheet import](chordpro-import.md) | 15 | Importing chords from ChordPro, OnSong or chord-over-lyrics sheets |

## Bible

| Feature | Products | What it covers |
|---|---:|---|
| [Bible module](bible-module.md) | 21 | Built-in scripture presentation |
| [Bundled Bibles](bible-bundled.md) | 48 | Translations shipped free |
| [Paid Bible translations](bible-paid.md) | 13 | Licensed translations sold or included |
| [Bible import formats](bible-import.md) | 46 | Zefania, OSIS, USFM and others |
| [In-app Bible downloads](bible-download.md) | 19 | Catalogue to download translations |
| [Online Bible sources](bible-online.md) | 21 | Bible text fetched at run time from web services |
| [Reference entry](bible-reference-parser.md) | 28 | Typing references, abbreviations, languages |
| [Bible full-text search](bible-search.md) | 39 | Search verse text |
| [Multiple translations at once](bible-multi-translation.md) | 42 | Parallel versions on screen |
| [Versification mapping](versification.md) | 10 | Aligning different verse numbering systems |
| [Stepping verses live](bible-stepping.md) | 17 | Next/previous verse, append verse |
| [Quick scripture over anything](quick-scripture.md) | 12 | Show a verse without leaving the current item |
| [Scripture formatting](bible-formatting.md) | 30 | Verse numbers, red letter, layouts, splitting |
| [Study tools](bible-study.md) | 9 | Strong's, interlinear, cross references, notes |
| [Speech-to-scripture](speech-verse-detection.md) | 14 | Detect spoken references and show verses |
| [Scripture history and favourites](bible-history.md) | 14 | Recent passages, favourites |

## Service

| Feature | Products | What it covers |
|---|---:|---|
| [Service / playlist](service-list.md) | 89 | The running order and its item types |
| [Headers and groups in a service](service-groups.md) | 15 | Sections, collapsible groups |
| [Service templates](service-templates.md) | 21 | Reusable services, placeholders |
| [Recurring services](recurring-services.md) | 6 | Services generated on a schedule |
| [Copy vs linked items](item-copy-semantics.md) | 15 | Whether service items are copies or references |
| [Portable service packages](service-packages.md) | 22 | Self-contained export with media |
| [Autosave and crash recovery](autosave-recovery.md) | 18 | Saving automatically, recovering after crashes |
| [Undo / redo](undo-redo.md) | 17 | Undo in editors and service |
| [Print / export order of service](print-service.md) | 13 | Printing or PDF of the running order |
| [Service timing and target times](service-timing.md) | 9 | Durations, planned start times, on-track |
| [Start items at a time](auto-start.md) | 9 | Scheduled go-live at clock times |
| [Calendar](calendar.md) | 8 | Built-in calendar of events/services |
| [Auto-advance and loops](auto-advance.md) | 32 | Timed slide advance, looping announcements |
| [Timeline and timecode](timeline-timecode.md) | 6 | Timeline editors, SMTPE/LTC/MTC |
| [Single-button sequential mode](sequential-mode.md) | 11 | Run the whole service with next/previous |
| [Live progress markers](live-progress.md) | 7 | Marking what has been shown, where you left off |
| [Insert items while live](live-insertion.md) | 14 | Add songs/scripture on the fly |
| [Quick text to screen](quick-text.md) | 21 | Type text and show immediately |
| [Planning Center integration](planning-center.md) | 14 | PCO Services import/sync |
| [Other planning integrations](other-planning.md) | 18 | Elvanto, ChurchSuite, own planners, generic APIs |
| [Team scheduling and roles](team-scheduling.md) | 7 | Volunteer rosters, roles |

## Operator UI

| Feature | Products | What it covers |
|---|---:|---|
| [Preview then live](preview-live.md) | 35 | Stage content in preview before it goes live |
| [Click a slide to go live](click-to-live.md) | 7 | Selecting a slide shows it immediately |
| [Tally and live state colours](tally-states.md) | 5 | Live/cued/selected colours, badges |
| [Operator window layout](operator-layout.md) | 20 | Panes and their arrangement |
| [Dockable / resizable panels](dockable-panels.md) | 8 | Docking, saved layouts |
| [Slide views](slide-views.md) | 13 | Grid, list, text views of slides |
| [Global search / command palette](command-palette.md) | 21 | One search for everything |
| [Custom keyboard shortcuts](custom-shortcuts.md) | 27 | Rebindable keys |
| [Presentation clicker support](clicker-support.md) | 25 | Clickers and pedals |
| [Pre-service checks](production-checks.md) | 16 | Readiness checklists, diagnostics |
| [Live safety locks](live-safety.md) | 29 | Blocking risky actions during service |
| [Operator action log](action-log.md) | 6 | Log of live actions |
| [Operator notices](notifications-ui.md) | 3 | How errors and refusals are shown |

## Media

| Feature | Products | What it covers |
|---|---:|---|
| [Media library](media-library.md) | 36 | How images and videos are organised |
| [Linked / watched folders](watch-folders.md) | 13 | Media used in place from folders |
| [Missing media relink](missing-media.md) | 8 | Finding moved files |
| [Transcoding on import](media-transcode.md) | 12 | Converting media to supported formats |
| [Video backgrounds](video-backgrounds.md) | 34 | Looping motion backgrounds |
| [Background adjustments](background-adjust.md) | 18 | Blur, dim, brightness, fit modes |
| [Video playback controls](video-controls.md) | 38 | In/out points, loop, speed, transport |
| [Transparent video](alpha-video.md) | 4 | Alpha-channel video playback |
| [Image slideshows](image-slideshows.md) | 17 | Folders of pictures as slides |
| [Audio playlists](audio-playlists.md) | 21 | Walk-in music, playlists, crossfade |
| [Audio devices and routing](audio-routing.md) | 14 | Choosing devices, channel routing, effects |
| [Audio / sermon recording](audio-recording.md) | 10 | Recording audio in the app |
| [YouTube / online video](online-video.md) | 32 | Playing web video |
| [Web pages as items](web-page-item.md) | 27 | Showing live web pages |
| [Stock media](stock-media.md) | 13 | Built-in stock libraries, stores, free APIs |
| [Built-in media editing](media-editor.md) | 6 | Trimming, cropping, converting |
| [DVD and CD playback](dvd-cd.md) | 8 | Disc playback |
| [Generated motion backgrounds](generated-backgrounds.md) | 17 | CSS/shader/visualiser backgrounds |
| [Live camera input](camera-input.md) | 30 | Webcams and cameras on slides or backgrounds |
| [Phone as a camera](phone-camera.md) | 5 | Phones sending video into the app |
| [Screen / window capture input](screen-capture-input.md) | 12 | Showing another app's window or screen |

## Presentations

| Feature | Products | What it covers |
|---|---:|---|
| [PowerPoint/Keynote control](powerpoint-control.md) | 20 | Driving the installed Office or Keynote |
| [Presentation import as images](powerpoint-images.md) | 24 | Slides converted to pictures |
| [Native presentation import](powerpoint-native.md) | 20 | Parsing PPTX/Keynote into editable or animated slides |
| [PDF display](pdf.md) | 34 | PDF pages as slides |
| [Google Slides and Canva](google-slides-canva.md) | 9 | Cloud deck integrations |
| [Word documents](word-documents.md) | 4 | DOCX as content |
| [Slide editor](slide-editor.md) | 33 | Designing custom slides |
| [Slide templates and placeholders](slide-templates.md) | 17 | Templates with fields |
| [Builds and element animations](builds-animations.md) | 8 | Animating elements on slides |
| [QR codes on slides](qr-codes.md) | 7 | Generating QR codes in content |
| [Drawing on output](drawing-annotation.md) | 13 | Annotate or spotlight on screen |

## Styling

| Feature | Products | What it covers |
|---|---:|---|
| [Themes and templates](themes.md) | 55 | Reusable styles for content types |
| [Style levels and overrides](style-cascade.md) | 13 | Global, per song, per item, per slide styling |
| [Text effects](text-effects.md) | 36 | Outline, shadow, glow, gradients |
| [Text background boxes](text-bands.md) | 10 | Shading or bands behind text |
| [Fonts](fonts.md) | 21 | Bundled, custom, uploadable fonts |
| [Dynamic text and variables](dynamic-text.md) | 13 | Placeholders, tokens, conditions |
| [Theme import/export](theme-sharing.md) | 5 | Sharing themes as files |
| [AI-assisted design](ai-design.md) | 3 | AI that designs or edits layouts |
| [Lower-third designs](lower-thirds.md) | 23 | Lower-third templates and graphics |
| [Kinetic typography and text animation](kinetic-typography.md) | 12 | Animated words and lines |
| [Transitions](transitions.md) | 53 | Slide transition types and settings |
| [Reduce motion](reduce-motion.md) | 2 | Turning animation off |

## Stage and messages

| Feature | Products | What it covers |
|---|---:|---|
| [Stage / confidence display](stage-display.md) | 60 | Screens for musicians and speakers |
| [Stage layout editor](stage-layout-editor.md) | 10 | Designing stage layouts |
| [Stage on phones and tablets](stage-remote-device.md) | 13 | Stage view on wireless devices |
| [Stage-only messages](stage-messages.md) | 20 | Messages to the platform only |
| [Countdown and timers](timers.md) | 53 | Countdown, count up, count to time |
| [Clocks](clocks.md) | 20 | Clocks on output or stage |
| [Over-time warnings](overtime-warning.md) | 10 | Colour/flash states near or past zero |
| [Audience messages and alerts](audience-messages.md) | 43 | Alerts, nursery calls, tickers |
| [Persistent overlays / props](props-overlays.md) | 11 | Logos or banners that survive clears |
| [Announcement loops](announcements.md) | 22 | Looping announcement content |
| [Polls, Q&A and quizzes](audience-interaction.md) | 6 | Audience participation |
| [Live captions and translation](live-captions.md) | 12 | Speech captions and live translation |
| [Congregation phone view](congregation-devices.md) | 15 | Lyrics/scripture on congregants' phones |
| [Digital signage](signage.md) | 9 | Lobby screens and sign feeds |
| [Text-to-speech announcements](spoken-announcements.md) | 3 | Spoken announcements or TTS reading of slides |

## Remote and control

| Feature | Products | What it covers |
|---|---:|---|
| [QR code pairing](qr-pairing.md) | 35 | Scan a QR code to connect a phone |
| [Native remote app](remote-native-app.md) | 25 | App store remote apps |
| [Web remote](web-remote.md) | 49 | Remote served as a web page |
| [Remote authentication](remote-security.md) | 31 | Passwords, PINs, tokens, lockouts |
| [Remote roles and permissions](remote-roles.md) | 19 | Per-device permissions and roles |
| [Remote through the cloud](cloud-remote.md) | 17 | Remote control across networks |
| [Operator chat](remote-messaging.md) | 12 | Messages between operator and phones |
| [Upload from phone](remote-upload.md) | 5 | Sending files from phones to the app |
| [Watch output on phone](output-to-phone.md) | 19 | Live output streamed to phones/TVs |
| [Multi-computer control and sync](multi-machine.md) | 25 | Following machines, network links |
| [HTTP / WebSocket API](rest-api.md) | 22 | Programmatic control API |
| [OSC control](osc.md) | 10 | Open Sound Control |
| [MIDI control](midi.md) | 12 | MIDI in/out |
| [Stream Deck and Companion](stream-deck.md) | 13 | Elgato and Bitfocus support |
| [HID devices](hid-devices.md) | 5 | Raw HID controllers, pedals |
| [Scripting, macros and triggers](scripting-macros.md) | 10 | Automation inside the app |
| [Command line control](cli.md) | 6 | CLI tools |
| [MCP and AI agents](mcp-ai-agents.md) | 10 | Control by AI assistants |
| [Lighting control](lighting-dmx.md) | 4 | DMX, Hue, lighting cues |
| [Projector control](projector-control.md) | 4 | PJLink, RS232 |
| [In-app AI assistant](ai-assistant.md) | 15 | Chat assistants and AI actions |
| [Voice commands](voice-commands.md) | 11 | Controlling by speech |
| [Plugins and extensions](plugins-extensions.md) | 7 | Plugin systems, add-on repositories, extension APIs |
| [Guest uploads](guest-upload.md) | 2 | Links that let guests submit slides or content without an account |
| [Driving other presenters](drive-other-presenters.md) | 3 | Sidecar apps that control or feed ProPresenter, EasyWorship and similar |

## Data and business

| Feature | Products | What it covers |
|---|---:|---|
| [Cloud sync](cloud-sync.md) | 24 | Syncing libraries/services across computers |
| [Real-time collaboration](realtime-collab.md) | 10 | Several people editing at once |
| [Shared network database or folder](shared-database.md) | 18 | LAN shared data |
| [Import from other software](import-formats.md) | 71 | Song/service importers |
| [Export formats](export-formats.md) | 38 | Song and content export |
| [Backup and restore](backup-restore.md) | 44 | Backups, auto-backup |
| [Data folder location](data-location.md) | 15 | Where data lives, relocation |
| [Free / open-source licence](free-open-source.md) | 90 | Licence and cost for free apps |
| [Paid licensing and pricing](paid-licensing.md) | 31 | Prices, tiers, licence units |
| [Trials and watermarks](trial-watermark.md) | 20 | Trial terms, watermark rules |
| [Regional pricing](regional-pricing.md) | 5 | Pricing by country |
| [Support and community](support-community.md) | 14 | Support channels, forums |
| [Hardware bundles](hardware-bundles.md) | 3 | Selling computers or hardware with the software |

## Other

| Feature | Products | What it covers |
|---|---:|---|
| [Lyric video export](lyric-video-export.md) | 3 | Rendering lyric videos |
| [Sermon tools](sermon-tools.md) | 14 | Sermon builders, notes, publishing |
| [Liturgy and calendars](liturgy-content.md) | 7 | Liturgical content, lectionaries |
| [Games and quizzes](games-quiz.md) | 7 | Classroom/church games |
| [Accessibility features](accessibility.md) | 5 | Sign language, hearing, low vision |
| [Weather, RSS and data items](weather-rss-items.md) | 4 | Live data on slides |
| [Giving and church-management links](giving-integration.md) | 1 | Giving, ChMS |

## Most and least common

Most common: [Windows app](windows.md) (97), [Free / open-source licence](free-open-source.md) (90), [Service / playlist](service-list.md) (89), [Multiple outputs](multiple-outputs.md) (74), [Song library](song-library.md) (71), [Interface languages](interface-languages.md) (71), [Import from other software](import-formats.md) (71), [Clear and blank keys](clear-keys.md) (65), [macOS app](macos.md) (63), [Stage / confidence display](stage-display.md) (60), [Themes and templates](themes.md) (55), [Transitions](transitions.md) (53), [Countdown and timers](timers.md) (53), [Auto-update](auto-update.md) (53), [Linux app](linux.md) (52).

Rarest (one or two products): [Syphon / Spout](syphon-spout.md), [Reduce motion](reduce-motion.md), [OBS dock mode](obs-dock.md), [Guest uploads](guest-upload.md), [HDR and bit depth](hdr-bit-depth.md), [Giving and church-management links](giving-integration.md).
