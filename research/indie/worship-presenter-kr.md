# WorshipPresenter (워십프리젠터, hahadark)

A Korean cue-sheet-driven worship presenter: Bible, hymn PPTs, lyrics, notices, images, video and cameras go to a sanctuary screen, OBS and a stage monitor. It is built by GitHub user `hahadark` (South Korea), whose repo notes describe a Salvation Army officer, working heavily with AI coding agents. It was called WorshipCue until v1.12.0 and grew out of the author's BibleCast. It runs on Windows 10/11 and Apple Silicon macOS 11+. It is free, GPL-3.0-or-later. The current release is v2.4.1 (2026-12-01). On 2026-12-03 it had 7 stars and 3 forks. The 2.x Rust source is on the default `rust` branch (about 550 commits); the 1.x Electron source stays on `main` (about 157).

The author's own README says real OBS, camera, Companion, lighting/audio and multi-monitor testing is still thin. Several 2.x docs also mark macOS and real-hardware paths as unverified.

## Development history

| When (2026) | Version | What landed |
|---|---|---|
| 10-17 | 1.1.0 | First public release found (as WorshipCue, Electron): portable Windows, AI bulletin → cue sheet |
| 10-18 | 1.3.0–1.4.1 | English edition, macOS, OBS dock, LAN output |
| 10-19 | 1.5.0–1.8.0 | Auto update, web lyrics search, per-item themes, multi-slide editing |
| 10-29 | 1.10.0 | Usage log for copyright reporting, folder-based multi-PC sync, daily backup, undo |
| 10-31 | 1.12.0 | Renamed; instant caption, congregation message, auto-hide text, stage pinning |
| 11-09 to 11-10 | 1.13–1.14 | AI splitting of one big PPT into cue items; PPTX element editing without PowerPoint |
| 11-15 | 2.0.0 | Rust/egui rewrite; installer 115 MB → 23 MB; 1.x data and OBS URLs carried over |
| 11-16 to 11-26 | 2.0.2–2.0.8 | macOS 2.x, settings centre, theme manager, redesigned operator UI |
| 11-27 | 2.1.0 | Sources and screen layouts per output; seven AI helpers; local speech recognition |
| 11-28 | 2.2.0 | Menus, operator screen and phone pages reworked |
| 11-30 | 2.3.0 | External cue-page follow |
| 12-01 | 2.4.0–2.4.1 | Basket drawer, AI chat slide editing, layout button bar, web account, panel docking |

## Features (current version)

**Cue sheet and operation**
- Items for Bible, lyrics, hymn/PPT, notices, titles, images, video, camera; preview → live (F9/F6/F5) or direct-send mode.
- Bible reference and word search, auto slide splitting, parallel translations. Ships with 개역한글; others import from a Bethlehem Bible install.
- Slide editor, undo/redo, printing, cue templates for five service types, PPTX export, send history and usage reports.
- Macros, scheduled actions and per-item "on send" actions (timer, stage message, background, music, OBS scene/record, devices).

**Content**
- Hymn PPT folders; PPTX text extraction or as-is rendering; PDF pages as slides.
- Song library with key/meter/BPM, Korean initial-consonant (초성) search, web lyrics search (Bugs, Genie, Melon).
- Import of `.worship` set lists (Conti Studio), ChordPro, OpenLyrics; YouTube URLs as video items.
- Templates and themes, animated canvas backgrounds, live drawing and highlighting.

**Outputs and control**
- Sanctuary window, OBS browser sources (`/outputs/main`, `/overlay`, `/stage`), keyed LAN output, extra named outputs.
- Stage display, sermon timer, congregation message, overlays, name captions.
- Phone remote (PIN), phone-as-camera, PIN-protected browser editor, Stream Deck HTTP triggers, Companion, X32/PTZ, OBS remote control, optional global hotkeys.

**Data**
- Local SQLite, shared-folder sync, daily backups, one-file move to a new PC (`.wpmove`), 1.x import, Korean/English UI.

## Innovative ideas

**1. Sources → screen layout → output.** Every visible thing (live item, camera, web page, template background, background media, overlay, message, logo, captions) is a named source. Sources go into rectangles with crop, opacity, rounding and border, and each output picks its own layout. This gives "broadcast = preacher camera plus lower Bible caption, room = full text" from one operator, with no OBS compositing (`roadmap-sources.md`, README).

**2. Layout choice cascades.** The layout resolves as item → item-kind default → output default → full screen. With nothing configured, output was compared pixel for pixel with the previous release and matched (v2.1.0 notes). It is a good pattern for adding power without changing anyone's Sunday.

**3. Layout bar with preview/take.** Layouts appear as buttons under the viewers. Ctrl+1–9 stages one and Shift+F9 takes it, defaulting to the broadcast output only. A switched layout reverts at the next cue item unless pinned. The author's browser test reports the same `<video>` element surviving the switch, so cameras do not restart (`ai-chat-and-scenes.md`).

**4. AI edits as a small, validated command set.** The inspector's AI tab can only emit seven commands (replace_text, resplit, set_part_marks, set_order, set_key, edit_slide, ask_user). A validator rejects text that is not really in the line, the user sees a −/+ diff card, and one Ctrl+Z reverts. There are no commands for send or delete. A plan is refused if the item changed since it was made, and a live deck is left untouched.

**5. AI through a consumer subscription CLI.** The chat editor first drives the Antigravity CLI (`agy`, a Gemini subscription) in an empty temp folder with a JSON schema, then deletes that one conversation. It falls back to OpenRouter only on quota, missing CLI or login errors. Churches can use AI without managing an API key; first use asks consent that lyrics leave the PC.

**6. Plain-language commands with a fenced action list.** Typing `>` in search turns a sentence into a shown step list that runs only after confirmation. Send, delete, output window and settings are not available steps. Common phrases work by rules without any key (`saycmd.rs`).

**7. Local sermon following that stops at "next".** An on-demand whisper.cpp server listens to the preacher and lists spoken references, optionally loading them into preview, never live. Audio stays on the PC, models are hash-checked, and live broadcast captions go to the overlay output only by default. The author's synthetic-speech benchmark reports about 95% on Sino-Korean-numeral references with the small model at about 2 s latency; real sermons are untested.

**8. Pre-service and post-service automation.** A rule-based cue check finds empty lyrics, bad references, missing files and differences from the printed bulletin. After the service, send timestamps become YouTube chapters, a description with copyright lines, sermon summary material and Shorts candidate time ranges. A pre-service builder makes a looping show from last week's verse cards and this week's devotional passage.

**9. Bulletin to cue sheet, several ways.** A bulletin (hwp, hwpx, docx, pdf, photo, txt) can be read by AI, pasted as plain order text without AI, or round-tripped through any chat AI by pasting its answer back. A church homepage can also publish a documented `feed.json` that becomes the cue sheet and announcement slides. Sermon manuscripts yield reference, point and quote slides the same way.

**10. Basket drawer.** Frequently used slides, items, media and captions are dragged to a bottom drawer with an "always" group and a "this service" group saved with the cue sheet. After an off-script send, the cue list marks "got this far", and one F9 resumes the planned order. Entries are copies, can be dragged back into the cue, and one extracted slide follows later edits.

**11. Follow-along cue page for the team.** Each song slide change posts title and section name (`V1`, chorus, bridge) to an external web page or the church's web edition. A separate thread keeps only the latest signal and retries, so a dead network never delays a slide; a test asserts under 50 ms. On the page, a manual advance pauses auto-follow for 15 seconds.

**12. Phone as a wireless camera, no app.** A QR code opens an HTTPS page served by the app with a self-signed certificate; video travels by LAN-only WebRTC with no STUN and then appears in every camera picker. It reconnects and keeps the screen awake. It has only been tested with browser fake cameras, and does not yet reach LAN outputs.

**13. Rust control UI, web output kept.** The operator UI is native egui, while room and OBS output stay the 1.x HTML renderer. The egui previews reimplement the CSS rules (keep-all line breaking, binary-search font fit, gradients), and a parity harness compares them with real browser output; 46 cases matched in font size on 11-15. This is a release gate after previews once differed from the real screen. The cost is maintaining two renderers.

**14. Small operator safeguards.** Esc must be pressed twice within 1.2 s to close the room output, and the phone remote needs a long press for "all off". The output window is shown only after fonts and images are drawn, avoiding a white flash. Updates download and verify SHA-256 but never restart on their own.

**15. Connectivity self-service.** One screen checks output, OBS and cue problems and says how to fix each. A firewall helper reads the Windows rules and, with one UAC prompt, adds a local-subnet allow rule. A camera test checks whether the room window and OBS can open the same camera at once.

## Tech stack

**Confirmed** (Cargo manifests, README)
- Rust workspace: `wp-core` (logic, servers), `wp-app` (operator UI), `wp-output` (output window). Edition 2024.
- UI: eframe/egui 0.37. Output: tao + wry (WebView2 on Windows) in a separate `wp-output.exe`; HTML/CSS/JS renderer in `web/`.
- Servers: axum + tokio; rustls/rcgen for phone camera; tungstenite.
- Data: rusqlite (bundled SQLite). Slides and documents: own PPTX reader/renderer in Rust, resvg, roxmltree, zip, cfb. Audio: rodio.
- Speech: external whisper.cpp server. AI: OpenAI-compatible chat completions (OpenRouter, DeepSeek, OpenAI) and the `agy` CLI.
- Secrets in Windows Credential Manager or macOS Keychain. NSIS installer; macOS DMG built in GitHub Actions, unsigned.
- Once-a-day anonymous usage ping (install ID, version, language, OS), can be turned off.

**Inferred**
- macOS output uses WKWebView, as wry does there.
- `THIRD_PARTY_NOTICES.md` on `rust` still lists Electron, dockview and the IeumOffice JS PPTX engine, so it looks partly carried over from 1.x.
- Docking is inconsistent in the docs: 2.4.0 release notes announce free panel docking, while `docs/basket.md` says the real screen is a fixed layout. The basket doc probably predates the merge.

## Sources

- https://github.com/hahadark/WorshipPresenter
- https://github.com/hahadark/WorshipPresenter/releases
- https://github.com/hahadark/WorshipPresenter/blob/main/README.md
- https://github.com/hahadark/WorshipPresenter/tree/rust (README.md, CLAUDE.md, Cargo manifests, THIRD_PARTY_NOTICES.md, `crates/wp-core/src`)
- https://github.com/hahadark/WorshipPresenter/blob/rust/docs/ai-features.md
- https://github.com/hahadark/WorshipPresenter/blob/rust/docs/ai-chat-and-scenes.md
- https://github.com/hahadark/WorshipPresenter/blob/rust/docs/basket.md
- https://github.com/hahadark/WorshipPresenter/blob/rust/docs/cue-link.md
- https://github.com/hahadark/WorshipPresenter/blob/rust/docs/roadmap-sources.md
- https://github.com/hahadark/WorshipPresenter/blob/rust/docs/slide-parity.md
- https://github.com/hahadark/WorshipPresenter/blob/rust/docs/contistudio-and-choseong.md
- https://github.com/hahadark/WorshipPresenter/blob/rust/docs/easylive-ideas.md
- https://github.com/hahadark/WorshipPresenter/blob/rust/docs/worshipcaster-ideas.md
