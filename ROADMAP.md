# Roadmap

In priority order: foundations first, because the features after them are built on top. Not a schedule. **Open** marks something still to decide. The bar is the church PC: Ryzen 3 2200G, 8 GB, GTX 1050 Ti, Windows 10/11, a 1080p projector and a 720p confidence screen. What other presenters do, one file per feature, is in `research/features/`.

Released: `v0.4.0`.

Built: one data model shared with Convex (song versions, service-only variations, credits, archive), undo, service templates, offline-first cloud sync with live ownership and a "needs attention" list, the phone remote, the web library, the public site, the Bible (KJV and Ang Dating Biblia built in, Zefania/OSIS/USFM import, two translations, Ctrl+B lookup), stage timer and message, shrink-then-split text, click-to-live with tally, layers with clear, restore and freeze, the music layer and mixer, themes, Looks and cue effects, the redesigned control window, Library and Song editor, PDF, screen capture, MIDI, Stream Deck, OSC, the OBS lyrics feed and plugin, the system check, auto-update.

## Now: trust it on Sunday

- [ ] Church-PC visit with one installer carrying every fix. Bring back `system-check.log`. Check by hand: display scaling at 125–150 %, projector hotplug, HDMI audio switching, crash recovery, live monitors (DX12 vs Vulkan), clicker, MIDI and Stream Deck presses, window capture and Desktop Duplication, the phone remote from a phone, Companion, the music layer with real audio, an update and a rollback, the 30-minute soak, a full rehearsal, and that closing leaves no process.
- [ ] Add the updater signing key as the `TAURI_SIGNING_PRIVATE_KEY` CI secret, so tag builds can ship updates.
- [ ] Cloud sync for real: host the web app (Cloudflare Pages) and deploy Convex production (the "Deploy web library" workflow needs `CONVEX_DEPLOY_KEY`, `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID`), then two computers on different networks, a 100 MB video and a dropped connection mid-service.
- [ ] OBS plugin on the church's stream PC: mDNS and probe discovery, firewall, blanking, a full service. Release `obs-v0.2.0` for the verse reference.

## Foundations

- [ ] **1. Output model.** Any number of outputs, each with a role, size, shape, look and content; lower-third and overlay layers next to background, words, audio and messages. Slides fit per output instead of once at 16:9. Covers per-output looks, lines per slide, custom geometry, windowed output, single-monitor mode, display hotplug, identify and test patterns, hide cursor, output previews, masks, video walls. **Open:** fixed roles or free outputs; how many.
- [ ] **2. Outputs without a window.** Draw an output off-screen and read it back: transparent and key/fill, chroma key, lower-third output, NDI, browser source, recording, output to phones, SDI, OMT, Spout, text-file output. **Open:** "streaming the outputs" is not planned; decide whether NDI and recording still count as that.
- [ ] **3. Live sources.** One source layer for anything that arrives as video: cameras, capture cards, phone cameras, NDI in, WebRTC screen sharing from other devices, web pages, YouTube, Canva and Google Slides. **Open:** CEF or a hidden webview; HTTPS, one sender or several, and audio for screen sharing.
- [ ] **4. Slide and element model.** One layout of placed text, image and field boxes, shared by the slide editor, slide templates, lower thirds and the stage layout editor. Covers dynamic text and variables, QR codes, element builds, per-slide style overrides.
- [ ] **5. Song model additions.** Optional fields only, in `protocol::model` and Convex: chords in the lyrics, a language per line, song and slide notes, timed lyrics, attached audio, song backgrounds, repeats stored as references, title and end slides.
- [ ] **6. One list of actions.** Every input maps to named actions, and the API sends state, not toggles. Shortcuts, clickers, HID pedals, MIDI, Stream Deck and OSC move onto it; then a REST API, CLI, macros and triggers, an action log, a command palette, MCP, and remote roles, security and cloud remote on top.

## Trust and plumbing

- [ ] **7. Sunday safety.** Live locks, a check before each service, autosave, GPU fallbacks, a performance budget, crash reports. **Open:** telemetry consent.
- [ ] **8. Interface languages** and right-to-left text. Move the interface text into strings before the UI grows further.
- [ ] **9. Moving data.** Importers (EasyWorship, ProPresenter, OpenLP and more), ChordPro, smart paste, SongSelect files, song export, service packages with media, restore from backup, data folder location, portable install, theme files.

## Features

- [ ] **10. Song library and editing.** Typo-tolerant search that lands on a line, tags, song numbers, metadata and bulk edit, duplicate finder, text and structured editors, edit while live, spell check, auto-capitalise, section jump keys, bundled songs, online lyrics search.
- [ ] **11. Copyright and reporting.** Copyright line on slides, song usage, CCLI reporting.
- [ ] **12. Chords and musicians** (after 5). Chords, transpose, per-device transpose, capo, Nashville numbers, chord sheets, metronome, multitracks, sheet music.
- [ ] **13. Stage screen** (after 4). Stage layout editor, count-up and count-to-time timers, clocks, stage on phones, speaker notes and next slide for presentations.
- [ ] **14. Audience messages and overlays** (after 1). Nursery calls, tickers, persistent overlays, announcement loops, signage.
- [ ] **15. Running the service.** Planned times and on-track, start at a time, auto-advance and loops, single-button mode, shown markers, insert while live, quick text, print the order.
- [ ] **16. Planning outside PALTO.** Planning Center and other planners, recurring services, calendar, team roles, sermon tools, liturgy.
- [ ] **17. Media.** Media library, watched folders, transcoding, video in/out and speed, background blur and dim, alpha video, image slideshows, generated backgrounds, stock media, trimming.
- [ ] **18. Audio.** Walk-in playlists with crossfade, separate devices and channels, recording.
- [ ] **19. Presentations** (Canva after 3). PowerPoint as images or native, driving PowerPoint, Word documents. **Open:** an installed office suite or a PDF export.
- [ ] **20. Styling and motion.** Text effects, text bands, font upload, more transitions, kinetic text, reduce motion.
- [x] **21. Bible extras.** Built on branch `group-21-bible`: full-text search with operators and scopes, recent and favourite passages plus pinned translations, live verse stepping and appending, red letter and verse-number styles, versification mapping, downloadable public-domain catalogue and extra XML importers, online Bible sources with 28-day offline cache, and local-only licensed Bible pack support.

## Polish, integrations, platforms

- [ ] **22. Operator polish.** Layouts and docking, slide views, dark theme, zoom and touch, profiles, first run, help, accessibility.
- [ ] **23. Production gear.** OBS control and dock, ATEM, PJLink projectors, DMX lighting, driving other presenters.
- [ ] **24. Phones in the room** (after 2 and 6). Congregation view, operator chat, uploads from phones and guests, polls and Q&A, several computers.
- [ ] **25. Speech and AI.** Live captions, translation, spoken verse detection, voice-following lyrics, an assistant, AI design, spoken announcements.
- [ ] **26. Platforms.** macOS, native Wayland outputs, native phone app (**Open:** probably Tauri mobile), phone as the presenter, TV apps, ARM, displays on two GPUs only if a venue needs it.
- [ ] **27. Business.** Licensing, trials, regional pricing, support, beta channel.
- [ ] **Last.** Games and quizzes, weather and RSS, drawing on output, lyric videos, discs, Bible study tools, giving links.

## Later (V2, not designed)

Sync with our other software, motion text at After Effects level, 2D and 3D scenes, backgrounds driven live by song parts, MIDI, OSC or audio.

## Not planned

Color emoji, HDR, genlock, synced output across several machines, streaming the outputs, a timeline editor, code signing for now.
