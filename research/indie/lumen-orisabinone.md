# Lumen Presenter (Orisabinone)

Lumen Presenter is free, offline worship presentation software for lyrics, scripture, media and slides, positioned against EasyWorship and ProPresenter. The repository is `OrisabinoneDanielO/Lumen` by Orisabinone Daniel Oluwaseyifunmi. It runs on Windows 10/11, macOS 12+ (Apple Silicon and Intel) and Linux (AppImage, Flatpak, `.deb`, `.rpm`). It is GPL-3.0, with no accounts, licence keys, tiers or telemetry. The current version is **0.2.5 (2026-12-02)**. It is very young: the public repo was created 2026-11-26, it had 0 stars and single-digit download counts per asset when checked (2026-12-03), and its own status page says the planned 10-church pilot has not started. It is written with Claude Code (a `CLAUDE.md` in the repo and `Co-Authored-By: Claude` commit trailers). It is not the same project as `blue-tj01/LumenPresenter`.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-11-23 | (pre-release) | Design doc, mockups and a 20-batch build plan; first batches (separate render process, SQLite, operator shell, scripture, themes, media) |
| 2026-11-23 to 11-26 | batches 9–20 | Plans and backups, stage and stream outputs, slide editor, competitor imports, LAN sharing, remote/OSC/MIDI/HTTP, timecode cues |
| 2026-11-27 | 0.1.0 | First release, six installer formats |
| 2026-11-27 | 0.2.0 | QA fixes, Preview-then-live, scripture window, side-by-side Bibles, video trim and transport, transitions, chords, CCLI usage report |
| 2026-11-27 | 0.2.1 / 0.2.2 | About 1,200 free songs, 44 Bibles, two operators on one screen, word search, audio, auto-advance, printing, FR/ES/PT interface (0.2.1 is described in the 0.2.2 notes) |
| 2026-11-29 | 0.2.3 | Word/ODT import, in-place slide fixes, plan undo, collections, live camera background, repaired free songs |
| 2026-11-30 | 0.2.4 | Two-language songs, Bible and Songs tabs on the phone remote, network cameras, pre-service setup, bookmarks, firewall rules |
| 2026-12-02 | 0.2.5 | Song words dialog with live preview, chorus after every verse, black default, non-16:9 reflow, Fit/Fill/Stretch (from a real Windows church PC test) |

## Features (current version)

**Songs**
- About 1,200 public-domain and Creative Commons songs with chords are built in.
- Imports text, DOCX, DOC (needs LibreOffice), ODT, RTF, OpenLyrics, OpenLP, EasyWorship 6/7 and ProPresenter 5/6 (not 7).
- Arrangements, 2/4/fit-to-screen slide size, chords with transposition, two languages per slide, collections, library-wide find and replace, accent-insensitive search.
- CCLI usage report as CSV. No SongSelect import yet.

**Scripture**
- 44 bundled Bibles; imports USFM, USFX, Zefania, OpenSong and OpenLP CSV.
- Reference autocomplete (`jn 3 16-18`), search by words, side-by-side translations, verse stepping, bookmarks, recents, lower-third layout.

**Media and slides**
- Video (trim, loop, scrub), pictures, audio beside slides, webcam/capture/network cameras as background.
- PowerPoint and PDF imported as picture slides; native slide editor with text, shapes, media, clocks and countdowns.

**Live control and outputs**
- Six layers with per-layer clear, Logo, Black, transitions, timers, message templates (banner or ticker), lower thirds, auto-advance.
- Audience output, stage display (four layouts including Chords), transparent stream output as key and fill; NDI experimental and never tested against a real runtime; no SDI.

**Plans, network, other**
- Plans with drag and drop, undo, PDF printing, `.lumen` export, daily backups, crash recovery.
- LAN sharing, two operators on one screen, phone remote, MIDI with learn, OSC, HTTP API (all off by default).
- Interface in English, French, Spanish and Portuguese. Optional update check that never installs.

## Innovative ideas

**Outputs as separate, detached processes.** `lumen-render` draws each output and is started detached, so killing the operator window leaves the picture up; on restart the UI asks the renderer what is on air and carries on. Audience, stage and stream each get their own process, so a stage-screen driver hang cannot touch the audience. They talk over a versioned JSON-lines local socket (v13), and tests kill the UI to prove it (`docs/architecture.md`, `tst_render_survives_ui_kill`).

**Time is described, not streamed.** A timer is sent as "ends at wall-clock 10:00" and cued slides as the track plus the cue times; the renderer counts on its own clock. Countdowns and timecode slides keep running if the operator process freezes (`docs/decisions.md`, batches 12 and 20).

**Stream output drawn in software, on purpose.** The stream renderer draws only Slide and Props, off screen, with Qt Quick's software rasteriser into an alpha image. It repaints only on change and already has each frame in CPU memory for key/fill or NDI, avoiding GPU read-back every frame.

**Re-layout for the output's aspect ratio.** On 5:4 or 4:3 screens, slides Lumen generated itself (side-by-side Bibles, two-language songs) carry their layout recipe and are laid out again for the real canvas. Hand-designed editor slides are only uniformly scaled and centred, so the designer's composition is not disturbed. This gave about 20–40% larger passages than letterboxing on 1280×1024.

**Two operators on one screen, with the projector PC as the authority.** A second laptop sends only changed layers to the projector computer, which applies them and returns its whole scene, so both Live columns agree and the local operator and phone remote keep working. Media is copied across on first use, sends never block, and failures show in red under Live. It has been tried on two laptops on home Wi-Fi, not a church network.

**Licence-aware scripture credits.** The copyright line can be hidden for public-domain Bibles, but CC BY-SA translations keep a short credit on the first slide of each passage. The software encodes each licence's obligation instead of offering one global toggle.

**A usable library on first start.** The installers carry 44 Bibles (many African languages: Yoruba, Hausa, Igbo, Twi, Ewe, Lingala, Luganda, Shona, Ndebele and more) and about 1,200 free songs. Repaired song lyrics replace a user's copy only if it still matches the original, so edits are never overwritten.

**Hymn-style chorus expansion.** A song written V1, C, V2, V3 plays the chorus after every verse by default, including pre-chorus handling. An order explicitly given by the imported file or set by hand is preserved.

**Song words window that previews exactly what is saved.** Typing or pasting lyrics uses the same parser and splitter as import, with a gutter showing part names, colours and slide numbers in play order, and a themed slide preview. "Apply changes to items in plan" can be unticked, which pins the plan to a hidden copy of the old words.

**A countdown-before-service shortcut.** One dialog takes the start time, a looping video and music, and creates the countdown slide at the top of the plan or shows it at once.

**Safety rules for volunteers.** F1–F7 (clear, Logo, Black) work even while typing in search boxes or dialogs; a click that closes a popover does nothing else; library items go to Preview on click and live on double-click. Outputs report their real screen and video errors back each second, so Live warns about a misplaced window or a failed video, with an XWayland fallback on Wayland.

**Screen setup by large on-screen numbers.** On a new set of monitors, each screen shows its number and name, the operator assigns Main or Stage, and the choice is remembered per monitor set.

**Frame-accurate backing-track cues (experimental, off by default).** Cues are recorded by sending slides live while the track plays, or against incoming MIDI timecode. The render process runs the timeline, eases its clock against the audio position and applies a sound-system delay offset.

**Process discipline worth noting.** Each build batch had a written "Done when" test that later batches may not weaken. An offline check runs the app under `strace` and fails on any internet socket. `lumen --check-install` verifies window, Bibles, renderer and first frame, and `docs/status.md` states plainly which things were only tested with stand-ins.

No AI features exist in the product.

## Tech stack

**Confirmed** (CMake files and docs)
- C++20, CMake 3.24+, Ninja; Qt 6.5+ (CI 6.8): Core, Gui, Qml, Quick, Sql, Network, Multimedia, Pdf, Xml, plus private GuiPrivate (zip reader).
- QML operator UI; rendering with Qt Quick on Qt RHI (software renderer for the stream).
- Video through Qt Multimedia's FFmpeg backend with VA-API, D3D11 or VideoToolbox decode, in the render process (the Live frame also decodes a silent copy since 0.2.5).
- SQLite through Qt SQL, numbered migrations, `synchronous = FULL`, `VACUUM INTO` backups; `.lumen` is a zip with JSON and media.
- IPC: JSON lines over `QLocalSocket`.
- Network: own small HTTP server and single-page phone remote, own OSC over UDP, TCP sharing with UDP multicast discovery and a six-digit code; RtMidi 6.0.0.
- NDI loaded at run time from the user's installed runtime.
- PPTX via PowerPoint automation or LibreOffice to PDF, else a built-in partial renderer; PDF via Qt PDF.
- Tests with Qt Test; GitHub Actions CI on three OSes; WiX `.msi`, `.dmg`, linuxdeploy AppImage, Flatpak, `.deb`, `.rpm`. Installers are unsigned.

**Inferred**
- Largely AI-written under one person's direction, given the commit trailers and about 250 commits in roughly ten days.
- Real-world maturity is low: Windows and macOS had little or no field use (the 0.2.5 notes mention one Windows church test, which `docs/status.md` does not yet reflect).

## Sources

- https://github.com/OrisabinoneDanielO/Lumen
- https://github.com/OrisabinoneDanielO/Lumen/releases
- https://github.com/OrisabinoneDanielO/Lumen/blob/main/README.md
- https://github.com/OrisabinoneDanielO/Lumen/blob/main/CLAUDE.md
- https://github.com/OrisabinoneDanielO/Lumen/blob/main/docs/architecture.md
- https://github.com/OrisabinoneDanielO/Lumen/blob/main/docs/decisions.md
- https://github.com/OrisabinoneDanielO/Lumen/blob/main/docs/status.md
- https://github.com/OrisabinoneDanielO/Lumen/blob/main/docs/user-guide.md
- https://github.com/OrisabinoneDanielO/Lumen/blob/main/docs/design-doc.md
- https://github.com/OrisabinoneDanielO/Lumen/blob/main/core/include/lumen/core/render/protocol.h
