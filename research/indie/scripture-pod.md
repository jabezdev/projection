# Scripture Pod

Scripture Pod is a free, MIT-licensed Bible and lyrics projection tool for churches by Joshua Pavan (GitHub `Joshuapavan`). A control panel sends Bible verses, song lyrics and lower thirds to a transparent output window, a browser display or OBS. It is a desktop app for macOS, Windows and Linux built with Tauri (Rust plus the system web view); there is no iOS or Android app, but a phone remote and browser displays work on the same network. The repository was created 2026-04-28 and all releases date from 2026-10-13 onward. The latest release is `v3.1.0-build.70` (2026-11-23), marked Latest on GitHub; `package.json` says 3.1.0 and `UNLICENSED`, while the `LICENSE` file is MIT (Copyright 2026 Joshua Pavan). Installers are unsigned. The author shipped in public at speed: 66 commits and over 60 GitHub releases in about six weeks, most of them automated per-push builds.

## Development history

Every push to `main` builds and publishes a release named `v<version>-build.<run number>`, so the release list is a build log; only key points are shown.

| When | Version | What landed |
|---|---|---|
| 2026-10-13 | SP_2.0.0 | First release in the list (pre-release). The app was still Electron. |
| 2026-10-17 | 2.0.4 / 2.0.5 builds | Release automation starts; builds 7 to 16 follow within days. |
| 2026-10-23 | 3.0.0 (build 26) | Control panel redesigned as a live console with an HDMI stream feed; code restructured; moved from Electron to Tauri. |
| 2026-10-26 | 3.0.2 | Enhancements to the lyrics section. |
| 2026-10-27 | 3.1.0 builds 43-46 | Bible effects, voice search, import from other apps, per-display status, wall backgrounds, more shortcuts and remote features. |
| 2026-10-29 | builds 47-54 | Auto-download of updates, shortcuts, quality-of-life fixes, intro/outro background rendering. |
| 2026-11-02 | builds 57-59 | Sections can be toggled and reordered; panel made responsive; code cleanups. |
| 2026-11-09 | builds 62-67 | Firebase song database sync, backgrounds for Bible, drag-to-rearrange lyrics sequence, songs filed under services. |
| 2026-11-20 | builds 68-69 | Lower thirds can be favourited; a "buy me a coffee" link. |
| 2026-11-23 | build 70 | Lyrics lower-third updates and Windows fixes. |

## Features (current version)

- **Bible:** bundled English NKJV, Kannada (BSI) and Tamil (BSI), imported once on first run into a local store; up to three versions side by side; full-text search backed by SQLite FTS5 (trigram) in Rust; pinned and recent references; Bible search index rebuilt after a restore.
- **Lyrics and setlist:** slides as cards, a grid or grouped; arrangement chips; drag to reorder; songs filed under services (for example "Sunday morning"); setlist with save-as-template and start-from-template; tag bar with Tidy lyrics and Clear all tags; song history (last ten versions) restored from the editor; import of OpenLyrics, OpenSong, ProPresenter 6 (.pro6), RTF and DOCX.
- **Overlays:** name and role lower thirds with 140+ designs, a designer, saved names, favourites, a sermon-points lower third, and a social-engagement lower third.
- **Look:** saved looks (named presets), animated gradient backgrounds (Drift and other transform/opacity-only styles), image and video backgrounds, intro and outro backgrounds, a wall background window for wall projection.
- **Output:** transparent frameless output window per monitor; an opaque Stream feed with a chroma or luma key colour for capture cards; OBS Browser Source URL served over the LAN; Program and Preview monitors in the panel; monitor clock (12 or 24 hour, any corner); stage display for the worship team (current words, next slide, time); identify-screens and test pattern (colour bars, grid, safe areas).
- **Remote and network:** phone remote (Next, Previous, Go live, Clear, Preview) by QR code; any laptop with a browser can be a display or monitor after the operator allows it; other Scripture Pod computers on the LAN can be paired and driven as displays; WebSocket relay with a per-launch access token.
- **Operator tools:** command palette with spoken-style references, custom shortcuts, presentation clicker keys (Page Up/Down, "." or B to clear), service lock, section reordering, light and dark themes, UI language.
- **Data safety:** one-file JSON Export/Import Backup, automatic scheduled backups to a chosen folder (Dropbox, Drive, OneDrive), a once-a-day update check that links to the download page.
- **Cloud:** optional shared song library on Firebase Firestore, configurable or switchable off.

## Innovative ideas

- **Spoken Bible references.** `src/shared/spoken-reference.js` turns phrases like "turn to john three sixteen", "first corinthians chapter thirteen verse four" or "psalm 23" into `Book 3:16`. It strips filler words, reads spelled-out numbers up to the hundreds, and handles ordinal book numbers. The command palette uses it, and the 3.1.0 notes mention voice search. A sermon reference can be spoken or typed loosely at the console instead of picking book, chapter and verse. Evidence: the file and its test `test/spoken-reference.test.js`.
- **Three-language Bible workflow.** The default install ships English, Kannada and Tamil Bibles, and the UI shows up to three versions side by side, with one verse live in all three on the output (the README demo shows exactly this). It serves multilingual South Indian congregations rather than treating translation as an afterthought. Evidence: README demo and bundled `assets/bibles/` XML.
- **Script-to-typed-English lyrics.** `transliterate.js` converts Kannada and Tamil script lyrics found on the web into lowercase Latin spelling "the way people type them on a phone", so an English reader can sing them aloud. The code says it is a reading aid rather than a strict scheme. This addresses a real gap for churches that sing in a language the operator cannot read.
- **Crowd-sourced song library on Firestore.** Every saved song is uploaded to a shared `songs` collection (one document per title, so duplicates collapse), and lyrics search queries it first. The shipped `firestore.rules` allow anonymous read, create and update with strict field and size validation, and deny delete. It is a lightweight shared-database approach using only the REST API, with no accounts. Evidence: `song-cloud.js`, `firestore.rules`.
- **Many ways to put the output on another machine, with approval.** A laptop that opens the display URL waits on a "Waiting to be allowed" page until the operator presses Allow; there is also a network scan that lets the operator pick a laptop; and other Scripture Pod installs find each other through a UDP beacon every two seconds on port 5530, then connect with a pairing code and open the controller's display full screen. Receive is off by default and the code changes each launch. Evidence: README and `core/src/discovery.rs`.
- **Chroma and luma stream feed.** Besides the transparent window for OBS, a second opaque output is filled with a key colour (black for luma key, green for chroma key) for hardware capture cards, so streaming without OBS window capture is a first-class output. The lyrics always render as a lower third on the live display and full screen with a clock on monitor feeds.
- **Service lock.** A top-bar toggle makes actions that would change the screens mid-service (going live, moving the live slide, clearing, blanking, media, closing a display) ask for one more click; phone-remote actions are held for the same confirmation. It guards against accidental taps in a live setting. Evidence: `integrations/service-lock.js`.
- **Sermon points as lower thirds.** The pastor says a point, the operator pastes lines, and each point appears as a name-and-role style lower third, with the point as the big line and "Point 2" as the small one. It reuses the existing lower-third design system for sermon note display. Evidence: `shared/points.js`.
- **Preview and Program share one rendering source.** The social lower third is written as one function whose source is inlined into the display page, Preview and Program pages, so the three always match. Animated backgrounds use only transform and opacity on two layers, explicitly to stay light while streaming.
- **Everything in one backup file.** Songs with translations, all Bibles, schedule, settings, uploaded backgrounds and layout export as one JSON file; the README claims it was verified end to end on a clean install, including rebuilding the search index.
- **Test and calibration tools in the app.** Identify screens (a big number on each for three seconds) and a test pattern with safe areas are small features that save time lining up a projector.

## Tech stack

Confirmed:
- Tauri 2 (Rust) with plugins for dialog, clipboard and opener; `if-addrs`, `ureq`, `dns-lookup`, and `objc2` on macOS.
- Rust workspace crate `sp-core`: `tiny_http` static and media server with Range support and port fallback from 5510; `tungstenite` WebSocket relay on 5511+ with a constant-time token check; `rusqlite` (bundled SQLite) with FTS5 for Bible search; UDP discovery.
- Front end: plain JavaScript classic scripts and HTML/CSS, no framework; Geist, Geist Mono and Source Serif 4 fonts; `qrcode-generator`.
- A `sp://` custom protocol serves the panel; a `shim.js` plus `api.rs` replaced the old Electron preload and IPC (`/__bsp/<name>` calls).
- Firebase Firestore through its REST API for the song library.
- Node built-in test runner plus `cargo test -p sp-core`; GitHub Actions builds `.dmg`, `.exe`/installer, `.deb` and `.AppImage` and publishes releases.

Inferred:
- Moved from Electron in October 2026 (the Tauri README has an Electron-to-Tauri mapping table and says Electron was removed).
- Output transparency relies on the OS web view (WebView2, WebKitGTK, WKWebView); the app is not NDI and says so.
- Voice search probably uses the browser speech API, but I did not find it in the source tree.

## Sources

- https://github.com/Joshuapavan/Scripture-Pod
- https://github.com/Joshuapavan/Scripture-Pod/releases
- https://github.com/Joshuapavan/Scripture-Pod/blob/main/README.md
- https://github.com/Joshuapavan/Scripture-Pod/blob/main/src-tauri/README.md
- https://github.com/Joshuapavan/Scripture-Pod/blob/main/src-tauri/core/Cargo.toml
- https://github.com/Joshuapavan/Scripture-Pod/blob/main/firestore.rules
- https://github.com/Joshuapavan/Scripture-Pod/tree/main/src/shared
- Local clone inspected at commit history of 66 commits through 2026-11-23.
