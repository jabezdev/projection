# Roadmap

Grouped by goal, roughly in priority order. Not a schedule. **Open** marks something still to decide. The bar is the church PC: Ryzen 3 2200G, 8 GB, GTX 1050 Ti, Windows 10/11, a 1080p projector and a 720p confidence screen.

Released: `v0.2.0`.

## 1. Trust it on Sunday

Many features have so far only been compile-checked for Windows. Prove them on the real machine before adding more.

- [x] Audio underruns after seeks and "Audio flush not acknowledged": seeks no longer wait on the output.
- [x] Idle memory growth: paused videos without audio read up to 64 MB ahead; now 4 MB.
- [x] System check on the first start of each version (`logs/system-check.log`, or run `PALTO.exe --system-check`): computer, storage, displays, fonts, audio, controllers, capture, keep-awake, network, firewall, GPU effects speed, and the video decoder, chosen from the library's videos.
- [ ] Church-PC visit with one installer carrying every fix. Bring back `system-check.log`. Check by hand: display scaling at 125–150 %, projector hotplug, HDMI audio switching, crash recovery, live monitors (DX12 vs Vulkan), clicker, MIDI and Stream Deck presses, window capture and Desktop Duplication, the phone remote from a phone, Companion, an update and a rollback, the 30-minute soak, a full rehearsal, and that closing leaves no process.
- [ ] Add the updater signing key as the `TAURI_SIGNING_PRIVATE_KEY` CI secret, so tag builds can ship updates.

## 2. One data model for desktop and web

PALTO and the web app now share one model: `protocol::model` on the desktop, the same shape in Convex. The engine plays a resolved copy of the loaded service.

Decided: a library song is a reference that service edits never change; library fixes reach upcoming services but not past ones; string IDs shared with Convex; edits as small operations, the same shape on both sides.

- [x] Shared model: songs with sections, services with arrangements and service-only variations, upcoming and past.
  - A section is a type (Verse, Chorus, Bridge…) with an optional number, name and colour; a blank line splits slides.
  - Songs have versions. An edit changes the current version in place unless a past service points at it, then it starts a new one.
  - A service becomes past the day after its date, or when the operator ends it live; it then pins the song versions it used.
  - A service item may override, for that service only: the arrangement, a section's lyrics or slide breaks, the key, notes, background and shown title.
  - Every item kind syncs (songs, text, media, presentations, captures, headers). File paths and capture sources stay per device; media matches by content hash.
  - Desktop "projects" became services with a date and time, title, leader and notes. Times are stored as UTC and shown in local time.
  - Deleting a song archives it, so services still resolve it and it can be restored.
- [x] Move SQLite to it. Dev data was dropped instead of migrated.
- [x] Undo and redo from a stored edit history, per service and per song. Convex logs the same edit operations.
- [x] Song credits, all optional: authors with a role (words, music, translation), copyright, CCLI number, publisher, year. Filled by OpenLyrics import.
- [x] Service templates. A template is the usual order as parts (Sunday: Welcoming, Countdown, Praise & Worship, Tithes and Offering, Special Number, Message, Special Program, Closing; the two "Special" parts are optional). Planning a service picks this week's parts; each becomes a section. Sections collapse, can be removed with or without their items, empty ones go in one click, and a missing part can be added later in its usual place. "Save as template" turns a service into a template with its videos, slides and text, without songs.

## 3. Cloud sync, offline-first

Decided: PALTO keeps a full local copy and nothing live waits on the network; while a service is live, the operator owns it; conflicts go to a "needs attention" list and never block; there is a full-offline setting; media up to 100 MB syncs by content hash. Sign-in is Convex Auth with username and password (email sign-in needs an email service).

Built and tested against a local Convex backend; not yet run against production or on the church PC.

- [ ] Host the web app (Cloudflare Pages) and deploy Convex production. Ready: the "Deploy web library" workflow needs `CONVEX_DEPLOY_KEY`, `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.
- [x] Pair PALTO with the team (Settings → Cloud sync, code from Team → Projection computers).
- [x] Pull songs, services, templates and media; push queued edits; resume after reconnect with backoff; show "last synced" and what is waiting.
- [x] Live ownership (the web can't edit a service PALTO runs live), the "needs attention" list and a side-by-side dialog.
- [x] Media sync: uploads are capped at 3 MB/s and pause while anything plays; downloads land in the media folder.
- [x] A "now showing" page for singers (web: Now).
- [ ] Try it for real: production deployment, two computers on different networks, a 100 MB video, a dropped connection mid-service.

## 4. The operator's experience

- [x] Phone remote for the operator: now and next with section colours, the whole service order with every slide (tap to show), video and audio controls, black, clear and logo. Checked in a browser with recorded engine events; not yet on a phone against PALTO.
- [x] Web library redesign in PALTO's look: a song editor with a draggable colour-coded order, part cards with slide previews and a whole-song text mode; the same order strip in service arrangements.
- [x] Public site and setup guide (`site/`). Not yet hosted.
- [x] Bible: KJV and Ang Dating Biblia (1905) built in, licensed Bibles imported from Zefania, OSIS or USFM (kept on that computer), one verse per slide with its reference, two translations side by side, a Bible lookup (Ctrl+B) to show a verse at once, and passages planned on the web by reference.
- [x] Stage tools: a countdown timer (amber in the last two minutes, red when over) and a message banner on the confidence screen, from the control panel and the phone remote.
- [x] Long text shrinks to fit, down to 70 %, then continues on another slide. Measured at 16:9 when the service loads.
- [x] The web library adds text slides, Bible passages and synced media to a service, not only songs.

- [x] Live control: clicking a slide puts it live. Background, text, graphics, audio and messages turn off separately (F2–F6). Black (B) and Clear (F1) are presets of the visual layers: Black hides all three and holds through navigation, Clear hides the text and graphics. Pressing either again undoes it, and they light up when the layers match by hand. Stopping or pausing audio fades it over 12 ms, so it doesn't click. Freeze (F8) holds the outputs while the next cue gets ready. The lyric column marks the slide that's live, the next one and, while frozen, the one that's ready, and has a grid view. The phone remote has the same buttons.
- [ ] Visual redesign of the control panel. **Open:** the design. Wireframes live in `mockup/` (`bun run mockup`).
- [x] Right column from the mockups: projection keys under the preview, confidence with timer and a multiline note, and an audio mixer (Video, Music, Master) with music as its own layer. Not yet heard on the church PC.
- [ ] A library view to browse, filter and edit songs and media in one place.
- [ ] Small UI and display fixes, collected as they are found.

## 5. More sources and outputs

- [ ] **OBS lyrics plugin.** A native Rust plugin in its own `obs/` project. It reads a read-only `/feed/v1` WebSocket with no pairing, finds PALTO through mDNS `_palto._tcp` or a subnet probe, and draws with OBS's own text sources. The feed has its own "Share lyrics with OBS" switch. Built and tested on Linux OBS 32; still to check on the church's stream PC: finding PALTO by mDNS and by the probe, the firewall, blanking, and a full service. The Section source shows the verse reference for Bible passages (unreleased; needs `obs-v0.2.0`).
- [ ] **Screen sharing from other devices.** PALTO hosts a share page on the LAN and receives WebRTC, with audio. **Open:** HTTPS, one sender or several, which browsers can share audio.
- [ ] **Presentations.** PowerPoint import. **Open:** convert through an installed office suite, or require a PDF export. Speaker notes and the next slide on the confidence screen.
- [ ] **Web pages** (Canva, Google Slides) drawn off-screen as a source. **Open:** CEF or a hidden webview, chosen by cost.

## 6. Platforms

- [ ] Native phone app. **Open:** the approach (probably Tauri mobile).
- [ ] macOS.
- [ ] Native Wayland outputs.
- [ ] Displays on two GPUs, only if a venue needs it.

## Later (V2, not designed)

Sync with our other software, motion text at After Effects level, 2D and 3D scenes, backgrounds driven live by song parts, MIDI, OSC or audio.

## Not planned

Color emoji, HDR, genlock, synced output across several machines, streaming the outputs, a timeline editor, code signing for now.
