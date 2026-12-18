# Group 24: Phones in the room (`group-24-phones-in-room`)

Status: done (`bun run check` and `bun run test:rust` green) for the features below ( behaviour proven by unit and integration tests only, never run on the church PC, real phones or two real computers). Quizzes, media transfer between computers and controller mode are skipped.

## Goal

People in the room use their phones with PALTO: the congregation follows the words, phones message the operator, phones and guest speakers send files, the audience answers polls and asks questions, and a second computer can copy the first.

## Features covered

- Congregation view: [congregation-devices](research/features/congregation-devices.md): built (words only; no chords, no translation switch).
- Operator chat: [remote-messaging](research/features/remote-messaging.md): built (text, quick phrases and replies, read and seen marks, chime and card). Voice, files in chat and channels skipped.
- Uploads from phones: [remote-upload](research/features/remote-upload.md): built, with operator approval.
- Guest uploads: [guest-upload](research/features/guest-upload.md): built. Google Slides and Canva links skipped.
- Polls and Q&A: [audience-interaction](research/features/audience-interaction.md): built (poll, moderated questions with upvotes, show on screen, export). Quizzes, draw lots and history export skipped.
- Several computers: [multi-machine](research/features/multi-machine.md): partial. One computer follows another (screen state and slide), found by mDNS or typed address. No media transfer, no controller mode, no takeover if the first fails.
- QR pairing: [qr-pairing](research/features/qr-pairing.md): partial. The pairing QR now carries the code; the congregation and guest links have QR codes. One-use and role-bound QR skipped.
- Phone remote: [web-remote](research/features/web-remote.md): partial. Added a Chat tab and sending a picture or file. Bible search, editing and mark-then-project skipped.

## What was built

- `crates/room`: the whole state, no engine code. `chat.rs` (bounded messages, rate limit, read and seen), `inbox.rs` (upload list, size and count limits, extension and magic-byte checks, safe names), `guests.rs`, `audience.rs` (poll, questions, votes), `follow/` (plan from one screen state to the next, pairing client, connect and retry loop), `lib.rs` (`Room`: saved settings in `room.json`, a version channel).
- `network_server/src/room_http/`: `congregation.rs` (page, events, vote, ask, upvote), `guest.rs`, `phone.rs` (token routes for chat and uploads), `upload.rs` (streams a body to disk), `sse.rs` (one stream loop, 150 viewers at most), `live.rs` (what is on screen, built from engine events). Pages and scripts in `network_server/remote/`: `room.*`, `guest.*`, `chat.js`, a Chat tab in `index.html`. `discover.rs` finds other PALTO computers.
- App: `app/src/room/` (Tauri commands, approval into the library, notifier that emits `room:changed`, `Followed` which feeds a followed screen into the dispatcher). `remote.rs`: the QR carries the pairing code.
- Control window: `modals/room/` (Room window with Messages, Files and Audience), `screens/settings/room/` (congregation, guest links, follow, inside Settings, Remote), `api/room.ts`.

## Decisions and assumptions

- The Room is a button in the footer under the first column, next to Library, Bible, Themes and Search, with a count badge, and a floating card plus a short chime when a phone writes. Why: the existing pattern for tools; no new space. Not taken: a top bar or a fourth column.
- The congregation page needs no pairing, only an unguessable link, and is off until the operator turns it on. Why: nobody should install or pair anything in a pew. It shows only the words on screen and nothing while black, logo or cleared. Not taken: a password or a six digit code (people would type it wrong, and the QR holds the key anyway).
- Everything sent to the operator waits for approval and is bounded: 30 files and 600 MB waiting, 25 MB pictures, 60 MB PDFs, 80 MB audio, 300 MB video, 200 messages, 200 questions, 150 viewers. Why: a weak PC must not fill its disk or memory on a Sunday. Files are streamed to disk, never held in memory. The waiting list is cleared at start.
- Only paired presenters and operators may upload; a viewer may chat. Guests need a link that expires (default 48 hours) and runs out (default 5 files).
- PDFs are not turned into slides on the computer: accepting one opens the existing presentation editor with the PDF loaded, so rendering stays where it already was.
- Poll and question text go on screen through the existing free-text command, not a new graphic. Why: keeps the engine untouched. Not taken: a poll results graphic.
- Following another PALTO replays screen state as actions (cue by item and slide number, black, logo, freeze, clears, stage message), not video. The follower needs the same service in its own library (cloud sync). Why: light and works with media on each computer. Not taken: sending files by hash to the other computer, which is heavy and needs its own approvals.
- The pairing token for a followed computer is stored in `room.json` in the data folder, in plain text, like other saved settings. It is a viewer token, and removing the device on the other computer stops it.
- Merging the two bases: `Action` gained `ClearLowerThird` and `ClearOverlays` (F7 and F9 keys), `StepSubSlide` is a navigate command for phones, the input bindings file is version 5 and adds only those two keys to older files. ARCHITECTURE decisions 17 and 18 stay, group 6's became 19 and 20.

## Not done and follow-ups

- Not run on a real network: SSE behind a router with client isolation, many phones at once, iOS Safari.
- No Windows check: `cargo xwin` is not installed on this machine. The code has no platform-specific parts.
- The congregation page shows words only: no chords, no second language, no whole-service view. Lyrics on personal devices may need a licence; the settings text says so.
- Quizzes, draw lots, leaderboards, poll history, voice chat, files in chat.
- Several computers: no media transfer, no controller mode, no takeover; the stage timer is not followed.
- The browser demo (`bun run dev:ui`) has no room; its buttons do nothing.

## How to test by hand on the church PC

1. Settings, Remote: allow the network. On a phone on the same Wi-Fi, scan the QR while Pair a device shows a code, tap Pair. Open the Chat tab: tap Mic issue. The Room button gets a badge, a card appears and a chime plays. Answer with a quick reply; the phone shows it and then "seen".
2. On the phone, choose Send a picture or file with a photo. Room, Files: Add to service. Try a PDF: Open as slides. Try a .exe renamed to .png: it is refused.
3. Settings, Remote, Congregation view: turn it on, scan the code with another phone. Cue a song: the words follow. Press black: they clear. Press Freeze: they hold.
4. Room, Audience: start a poll, vote from two phones, Show results on screen. Turn on questions, ask from a phone, Approve, Show.
5. Make a guest link, open it on a laptop, send slides. Stop the link and try again: refused.
6. On a second PALTO computer with the same service: Settings, Remote, Follow another PALTO computer; pair with a viewer code. Cue slides on the first.

## Merge notes

- Bases: `group-02-offscreen-outputs` and `group-06-actions`; merge those first.
- Likely conflicts: `ARCHITECTURE.md` (line 21), `ROADMAP.md`, `desktop/Cargo.toml` members, `network_server/src/lib.rs` and `client.rs` (route order), `network_server/remote/index.html`, `remote.js` and `remote.css` (a fourth tab), `app/src/commands/mod.rs` (command list), `columns/rundown/SessionFooter.tsx` and `session-foot.css` (five buttons), `app/dialogs/*`, `app/attention/Toasts.tsx`, `screens/settings/RemoteSettings.tsx`, `styles/index.css`, `screens/presentation/PresentationEditor.tsx`.
- No Convex or protocol type changes beyond the base merge. The remote `Host` trait is unchanged.

## Bases

Stacked on two branches. Their notes, with headings pushed one level down.

## Group 2: Outputs without a window (`group-02-offscreen-outputs`)

Status: done for the built features below (checks green; behaviour proven by unit and integration tests only, never run on a real church PC, a real NDI receiver or a real browser). SDI, OMT and Spout are skipped, and transparent output windows are not built.

### Goal

Let an output exist without a window: draw it off-screen at its own size and frame rate, read it back, and send the picture to NDI, a web page for OBS or a phone, a recording file or a text file. It builds on the output model of group 1 (`OutputDef`, per-output fitting, lower-third kind).

### Features covered

- [Transparent output](research/features/transparent-output.md): **partial**. A feed with a transparent background carries real alpha to NDI, the browser source (PNG) and ProRes recordings. A transparent operating-system window (see the desktop through the output window) is not built.
- [Alpha / key and fill](research/features/alpha-key-fill.md): **built** for NDI (straight or premultiplied alpha, plus a separate "Key" NDI source that carries the alpha as grey). Hardware key and fill on SDI is skipped.
- [Chroma key colour mode](research/features/chroma-key-mode.md): **built**. A feed can use a solid key colour (default `#00ff00`) as its background, and the web page accepts `bg=#rrggbb`.
- [Lower-third output](research/features/lower-third-output.md): **built**. "+ Lower-third feed" makes a 1920 x 360 transparent strip with the lower-third look, 2 lines and no background (group 1 defaults); slides are fitted to that size.
- [NDI output](research/features/ndi-output.md): **built, untested against the real runtime**. Name, frame rate, receiver count, optional Key source, loaded at run time.
- [Browser source](research/features/browser-source.md): **built**. `/output/<id>?key=...` is a transparent page that follows the output through server-sent events.
- [Output recording](research/features/output-recording.md): **built, picture only**. Start and stop per feed, MP4 (H.264) or ProRes 4444 `.mov` with transparency, crash-tolerant fragmented files. No sound.
- [Output to phone](research/features/output-to-phone.md): **built**. The same address with `view=phone` (JPEG, fitted, black background) works for feeds and for window outputs (their existing preview stills), with a QR code.
- [SDI / DeckLink output](research/features/sdi-output.md): **skipped** (see decisions).
- [OMT](research/features/omt.md): **skipped** (see decisions).
- [Syphon / Spout](research/features/syphon-spout.md): **skipped** (see decisions).
- [Text / subtitle file output](research/features/text-file-output.md): **built**. Plain text or a one-cue `.srt`, rewritten when the words change.

### What was built

- **Protocol** (`desktop/crates/protocol/src/outputs/feed.rs`, `mod.rs`, `validate.rs`, `tests.rs`): `FeedDef` (size, rate, backdrop, key colour, alpha mode, NDI, recording folder and alpha), `ShareDef` (the key), `TextFileDef`. `OutputDef` gains optional `feed`, `share`, `textFile`, all skipped when empty, so existing `outputs.json` files and wire fixtures are unchanged. `OutputsConfig::add_feed`, validation, and a rule that a window output never turns into a feed or back.
- **Render engine** (`desktop/crates/render_engine/src/feed/`, `engine/feeds.rs`): `FeedWorker`, a thread per feed that renders with the normal renderers into a transparent or solid backdrop, only when the scene or an animation changes, reads the frame back, converts premultiplied to straight alpha, and calls a `FrameSink`. An idle feed repeats its last frame once a second. `RenderEngine::add_feed / remove_feed`; feeds take part in canvas sizes, previews, the live monitor and media retention like any output.
- **Feeds crate** (`desktop/crates/feeds`): `FeedHub` joins everything. `ndi/` loads the NDI runtime with `libloading` (nothing is linked), `record/` encodes with FFmpeg (NVENC, then AMF, then libx264, then MPEG-4), `store.rs` and `encode.rs` keep the latest frame and encode PNG or JPEG once per version, `pages.rs` answers the web requests, `text.rs` writes files atomically.
- **Network server** (`desktop/crates/network_server/src/pages.rs`, `client.rs`, `lib.rs`): a small `OutputPages` hook for `/output/...`, with server-sent events. It uses the existing rule that other computers need "Allow phones and other computers" on.
- **App** (`desktop/crates/app/src/output/feeds.rs`, `outputs_store.rs`, `startup/outputs.rs`, `startup/remote_server.rs`, `shutdown.rs`): feeds start with the app, restart when edited, stop recordings cleanly on quit, are skipped by every window and display routine, and report problems through the `output:feed-notice` event (floating card). Commands: `add_feed_output`, `get_feed_status`, `start_recording`, `stop_recording`, `get_output_links`.
- **Control window** (`desktop/crates/app/frontend/src/screens/settings/output/`): in the existing Outputs settings tab, two buttons ("+ Feed", "+ Lower-third feed") in the existing add row, and fieldsets "Picture without a window", "NDI", "Recording", "Web page" and "Text file" in the existing editor. Window-only fieldsets (geometry, mask, video wall, test patterns) are hidden for feeds. The multiview dialog labels feeds "No window". Sandbox commands added in `demo/`.

### Decisions and assumptions

- **A feed is an output with no window, not a new kind of thing.** It reuses roles, looks, layers, per-output fitting and the live monitor. Why: no second pipeline to keep in step. Not taken: a separate "stream" object.
- **NDI and recording count as in scope, but only the picture.** The roadmap's open question said "streaming is not planned"; the user answered yes to both. No streaming service, no encoder to RTMP.
- **NDI loaded at run time, symbols by name.** `NDIlib_initialize`, `send_create`, `send_send_video_v2` and friends are looked up in `Processing.NDI.Lib.x64.dll` (or `libndi.so.6`, `libndi.dylib`, also under `NDILIB_REDIST_FOLDER`). Missing runtime gives a message in the settings and a floating card, never a failure at start. Alternative not taken: bundling the NDI DLL (licence and size).
- **Straight alpha by default**, with a "premultiplied" switch. Why: what NDI receivers and OBS expect. The renderer produces premultiplied pixels, so the worker un-multiplies on the CPU.
- **Send RGBA/RGBX directly**, no colour conversion. Why: lightest on a 2200G; NDI converts on its side.
- **Nothing is sent while no receiver is connected**, and an idle feed costs one repeated frame a second. Why: keeps the system light.
- **Key source as a second NDI source.** Why: hardware switchers take fill and key as separate inputs.
- **Web page uses server-sent events plus PNG or JPEG fetched per change**, not MJPEG or WebRTC. Why: transparent in OBS, tiny code, only encodes when a page is open and the picture changed. Alternative not taken: WebRTC (much more code and CPU).
- **Every page address carries an unguessable per-output key** and works on this computer without any setting; other computers need the existing "Allow phones and other computers" switch. Turning sharing off and on makes a new key. Why: OBS cannot pair like a phone remote.
- **Phone view of a window output uses its existing 640 px preview still.** Why: nothing extra is drawn. Make a feed if a sharper picture is wanted.
- **Recording is MP4 with fragments (`empty_moov`)**, ProRes 4444 `.mov` for transparency, constant frame rate from wall-clock ticks. Why: a crash or power loss leaves a playable file. QSV is not tried (needs hardware frames). Alternative not taken: encoding on the render thread.
- **Recording has no sound.** The media engine owns the only audio output; tapping its mix is a separate job (see follow-ups).
- **Text file is written from the same scene each output draws**, so look, line limit and layer switches apply. A blank path means not set yet.
- **SDI, OMT and Spout are skipped.** SDI needs the Blackmagic Desktop Video SDK and a card to test; OMT needs its native library and a licence for its codec; Spout needs sharing a DirectX texture with wgpu. None can be tested here and none is needed on a weak church PC. A feed's frame sink is where they would plug in.
- **Transparent operating-system windows are not built.** wgpu's DirectX 12 window surfaces do not give per-pixel alpha without DirectComposition. NDI, browser and recording cover keying.
- **Feeds ignore the output mask, mirror, wall and test pattern settings.** They make no sense for a picture sent to software.

### Not done and follow-ups

- Not run on real hardware: no real NDI runtime, receiver, OBS or phone was used. The NDI frame layout is checked against the SDK header by size and offset tests and through a mock; confirm it with NDI Studio Monitor first.
- `cargo xwin check --target x86_64-pc-windows-msvc -p app` was not run: `cargo-xwin` is not installed on this machine. The new code has no `cfg(windows)` parts; the NDI library name and `libloading` are the only platform-dependent bits.
- Recording sound: tap the media engine's mix and add an AAC stream.
- The `Black` display state draws opaque black even on a transparent feed; a feed could treat it as clear.
- A file picker for the folder and text file paths (they are typed).
- HTTP is plain on the local network; HTTPS is not set up.
- ProRes recording and the hardware encoders (NVENC, AMF) were not exercised here; libx264 was.

### How to test by hand on the church PC

1. Install the NDI Runtime from ndi.video/tools. Settings, Outputs, **+ Lower-third feed**, tick **Send this picture on the network as an NDI source**. In OBS (NDI plugin) or NDI Studio Monitor pick "PALTO Lower third feed"; cue a song and check the words appear over transparency and follow slide changes. The settings show the receiver count.
2. Without the NDI Runtime, tick NDI again: a floating card names what to install and PALTO keeps working.
3. Tick **Share this output as a web page**, copy the address into an OBS Browser source (1920 x 360). Words should appear on the video, transparent, and change with the slide. Try a chroma background and check the key colour.
4. Turn on network access in Settings, Remote, open the phone address on a phone on the same Wi-Fi, or scan the QR code. Do the same for Projection (its window output) and check the picture follows.
5. **Start recording**, cue a few slides, **Stop recording**, play the file in VLC. Check the length, then try **Keep transparency** with a transparent feed.
6. Tick **Text file**, point it at `C:\Users\Church\Documents\now.txt`, add it as an OBS text source, change slides.
7. While recording, edit the feed size: a card says the recording stopped and where it was saved. Quit PALTO while recording and check the file still plays.
8. Watch the Task Manager with a feed idle: CPU and GPU should stay near zero.

### Merge notes

- **Base**: `group-01-output-model` (`f798c8b`), itself on `main`.
- `BRANCH.md` is replaced by this file; keep one per merged group as the repository chooses.
- Likely to conflict with other groups: `desktop/crates/protocol/src/outputs/` (any group changing `OutputDef`), `desktop/crates/app/src/output/outputs_store.rs`, `startup/outputs.rs`, `startup/remote_server.rs`, `commands/mod.rs`, `desktop/crates/network_server/src/{lib,client}.rs`, `desktop/crates/render_engine/src/{lib.rs,engine/mod.rs,engine/scenes.rs}`, `desktop/Cargo.toml` and `Cargo.lock` (new crate), `screens/settings/output/OutputsTab.tsx`, `modals/multiview/MultiviewModal.tsx`, `output/outputs.ts`, `demo/{commands,engine}.ts`, `styles/index.css`, `ROADMAP.md`, `ARCHITECTURE.md`.

## Group 6: One list of actions

Status: done. Cloud remote is built but has only been tested against the Convex test backend, not a deployed one. Branch `group-06-actions`, base `main`.

### Goal

Every input maps to one named action list, and the API sends state, not toggles. Keys, clickers, USB pedals, MIDI, Stream Deck and OSC moved onto it; then a REST API, a command line, macros, an action log, a command palette, MCP, and roles and security for phones and tokens.

### Features covered

| Feature | State |
|---|---|
| [Custom keyboard shortcuts](research/features/custom-shortcuts.md) | built: rebindable per action, conflict message, reserved keys refused (Ctrl+K, Ctrl+B, Tab, F12), state choice (switch, turn on, turn off) per binding |
| [Clicker support](research/features/clicker-support.md) | built: clickers are keys (Page Up/Down, B, period); 80 ms debounce on devices; long-press layers and a clicker profile per model skipped |
| [HID devices](research/features/hid-devices.md) | partial: raw reports from pedals and button boxes (off until enabled); untested on hardware; global hotkeys and F13 to F20 skipped |
| [REST API](research/features/rest-api.md) | built: `/api/v1` state, actions, log, run by POST, run by GET with a token; no WebSocket subscribe beyond the existing `/ws` |
| [CLI](research/features/cli.md) | built: the app executable doubles as `palto` (state, actions, log, any action, mcp) |
| [Scripting, macros and triggers](research/features/scripting-macros.md) | partial: macros of actions and waits, run by key or MIDI or API, "when PALTO starts"; triggers on slides and items and conditions skipped |
| [Action log](research/features/action-log.md) | built: 750 events with source, result and reason, export to a file; in memory only |
| [Command palette](research/features/command-palette.md) | built into Ctrl+K quick search: actions beside songs and media, `>` for commands only |
| [MCP and AI agents](research/features/mcp-ai-agents.md) | built: `palto mcp` over stdio, view-only unless `--allow`, 120 calls a minute; OAuth and a remote MCP endpoint skipped |
| [Remote roles](research/features/remote-roles.md) | built: operator, presenter, viewer per paired phone and per token, changeable later |
| [Remote security](research/features/remote-security.md) | built: roles, per-token hashes (already), lockout after 5 wrong tokens for 15 minutes, request rate limit per address, local-only commands, no GET side effects without a token; HTTPS and approval per action skipped |
| [Cloud remote](research/features/cloud-remote.md) | partial: team members press Next, Back, Black and Logo on the web "Now showing" page; the church computer picks the commands up during a live service when it is switched on in Settings, Cloud sync; tested only with the Convex test backend; no live video or slide editing from the cloud |
| [MIDI](research/features/midi.md) | built earlier, now on the action list; MIDI out and faders skipped |
| [OSC](research/features/osc.md) | built: `/palto/<action>`, `/on` and `/off` set states, values fill parameters; feedback port skipped |
| [Stream Deck](research/features/stream-deck.md) | built earlier on the action list; Companion works through the REST GET links or OSC; key images and a Companion module skipped |

### What was built

**Actions (`protocol/src/action/`).** `Action` is an enum with 34 named actions. `info()` gives each its id, label, group, access level (view, navigate, operate), whether it has a state and its parameters; `catalog()` lists them, and the TypeScript fixtures carry the list. `commands(snapshot)` turns an action into engine commands: `black {on:true}` sends nothing if the screen is already black. `from_parts(name, args)` reads an OSC address, a CLI line or a GET link (`black/on`, `timer_start 300`). `StateDigest` is the small "what is on screen" answer. `Role`, `Access` and `Origin` carry who is asking. `access_of_command` says what each raw engine command needs; the file and library commands need to be local.

**Bindings (`protocol/src/input.rs`).** `InputBinding` is now the trigger plus the action, flattened (`"action":"black","on":true`). Version 3 files load unchanged (`clear` still reads as `clear_slide`). New trigger `hid`.

**Dispatcher (`app/src/actions/`).** One `Dispatcher` checks the role, resolves, sends and logs. It is also the `network_server::Host`, so phones, REST and OSC all go through it. `macros.rs` runs macros on their own thread (4 at a time, stop all, no macro inside a macro, 50 steps, 10 minute waits). `log.rs` is the ring of 750.

**Inputs (`app/src/input/`).** `triggered` debounces, learns or runs the bound action. `hid.rs` reads non-keyboard HID devices when enabled; it shares one HID handle with the Stream Deck reader (`hidapi.rs`) because the library allows one at a time.

**Network (`network_server/src/`).** `api.rs` is REST, `guard.rs` the per-address limit and lockout, `pairing.rs` gained roles and `create_token`. WebSocket commands from phones now go through the role check (before, any paired phone could send any engine command, including saving services). The phone page hides the controls its role cannot use (`/api/check` returns `role`).

**CLI and MCP (`app/src/cli/`).** Any argument on the command line runs the CLI instead of the window. It reads the port from `app-config.json`, and needs no token on this computer. `mcp.rs` is a small JSON-RPC server: tools `palto_state`, `palto_log` and one per action up to the chosen level.

**Cloud remote (`web/backend/convex/remote.ts`, `app/src/sync/remote.rs`).** Additive Convex only: a `remoteCommands` table, a `remote` permission (admin, operator and leader), `remote:send` (a team member), `remote:allowed`, and `remote:take` (the paired church computer). Admins and operators become operator-role commands, leaders presenter-role. `take` hands over at most 20, deletes them and drops anything older than 10 seconds, so a command is never run late. The sync loop calls `take` once a second only while the setting is on and this computer holds the live service; commands go through the same dispatcher, with source "cloud NAME", so they are role-checked and in the action log. The setting is off by default.

**Interface.** Settings, Controls: the action list is built from the catalog (with a "Switch / Turn on / Turn off" select on state actions and a row per macro), the Devices box gained the USB switch, and two boxes were added under it: Macros and Action log. Settings, Cloud sync: one checkbox for the cloud remote. Web "Now showing": a row of buttons above the text for people who may use it. Settings, Remote: a role select before pairing and in the devices list, and a "Scripts, Companion and AI assistants" box for tokens; the OSC help text lists the new addresses. Ctrl+K quick search lists actions below songs and media. No existing screen, strip or layout was moved or restyled.

### Decisions and assumptions

- **Actions are an enum, not strings with params.** Compile-checked resolution and one serde shape for bindings, REST, macros and MCP. Alternative: a loose name plus JSON map, rejected because every consumer would re-validate.
- **`on` is optional; absent means switch.** Hardware buttons have no state to send, and old binding files mean switch. REST, MCP and the CLI document the state forms first. Alternative: separate `black_on` and `black_off` actions, rejected as a longer list.
- **Setting a state compares against the engine snapshot, then sends the existing toggle command.** Engine commands stay as they were (released wire). Race: two setters at the same instant can both see the old state.
- **Loopback programs without a token are operators; a browser never is.** A request with a non-local `Origin`, or a POST that is not `application/json`, is refused, and GET links that act need a token. Same trust the WebSocket already used. Alternative: always require a token, rejected because the CLI would need setup.
- **Roles are three: operator, presenter, viewer.** Presenter moves through the service and runs media transport (a preacher or worship leader with a phone); viewer only watches. Old paired devices stay operators.
- **Raw `SetBackground`, `SetActiveText`, music by file path and service or theme edits are local-only.** A paired phone could send them before; none of the phone page's buttons do.
- **The CLI is the app executable.** No second binary to bundle in the Windows installer. On Windows it attaches to the parent console (`AttachConsole`). Cost: a few milliseconds before the window code starts, and `PALTO.exe` with any argument never opens a window.
- **MCP defaults to view only.** A wrong assistant call must not blank a live screen; the person who sets it up opts in with `--allow`. A token on `--token` gives server-side enforcement; `--allow` only filters the tool list.
- **HID is opt-in and reads by report, not by button.** Opening devices the user did not choose can clash with other software; a press is "the report changed to something not idle", so any pedal works without a device database. Keyboard and mouse collections are never opened.
- **The log lives in memory.** It is for the service in progress; export writes a file. Persisting every press would add disk writes on the church PC.
- **The cloud remote is off by default and only runs while this computer holds a live service.** Control from outside the building should be a choice. The server also needs the sender to be a team member with the `remote` permission; singers and librarians cannot send.
- **Cloud commands expire after 10 seconds.** A phone with a bad connection must not replay a Next press a minute later.
- **Command palette is the existing Ctrl+K.** One box instead of two; `>` limits it to commands.

### Not done and follow-ups

- **Cloud remote on a real deployment.** Needs the web app and Convex production deployed (ROADMAP "Cloud sync for real"), then a phone on mobile data. More buttons on the web page (media, stage timer) are one line each in `NowShowing.tsx`.
- Global (unfocused) hotkeys and F13 to F20; clicker long-press layers.
- Triggers on slides and items, conditions in macros, a visual macro timeline.
- OSC feedback and a Companion module; Stream Deck key images; MIDI out and faders.
- HTTPS for the phone page, approval per action, token expiry, per-device action allowlists.
- OAuth for MCP and a remote MCP endpoint.
- The log is not kept across restarts.

### How to test by hand on the church PC

1. Settings, Controls: bind a clicker's buttons (Add, then press the button). Set Black to "Turn on" on one key and "Turn off" on another: pressing "on" twice must leave the screen black.
2. Plug in a foot pedal that does not act as a keyboard, turn on "Read buttons from USB pedals", bind it. Unplug and replug it.
3. Make a macro "Start": Black on, wait 2 seconds, Logo on. Bind it to a key and set "When PALTO starts" on a second one; restart PALTO.
4. Settings, Remote: allow the network, pair a phone as Presenter. The phone should show Next and Back but no Black or Stage. Change it to Viewer from the devices list: controls disappear after reconnecting.
5. Make an operator token, then from another computer: `curl -H "Authorization: Bearer TOKEN" http://PC:8080/api/v1/state`, and `curl -X POST -H "Content-Type: application/json" -d '{"action":"black","on":true}' http://PC:8080/api/v1/actions`. Six wrong tokens in a minute lock that computer out for 15 minutes.
6. In a terminal on the PC: `PALTO.exe state`, `PALTO.exe black on`, `PALTO.exe log 10`.
7. Companion or Stream Deck "Website" button: `http://PC:8080/api/v1/do/black?on=true&token=TOKEN`.
8. Ctrl+K, type `black`: "Black: turn on" runs without a service loaded. Type `>` for the full list.
9. Add `PALTO.exe mcp` as an MCP server in an assistant; it can read the state and log only. Add `--allow navigate` and it can press Next.
10. Settings, Controls, Action log: every press above should be listed with its source.

### Merge notes

Base `main` at 0.5.0. Files other groups are likely to touch: `protocol/src/input.rs` and `lib.rs` (the `InputAction` type is gone, replaced by `Action`), `network_server/src/lib.rs` and `client.rs` (the `CommandSink` and snapshot closures became one `Host` trait), `app/src/startup/mod.rs` and `remote_server.rs`, `app/src/commands/mod.rs` (handler list), `app/src/main.rs` (CLI check at the top of `main`), `ControlsSettings.tsx`, `RemoteSettings.tsx`, `QuickSearch.tsx`, `protocol.fixtures.ts` (regenerate with `UPDATE_PROTOCOL_FIXTURES=1 cargo test -p protocol --test typescript`). `AppConfig` gained `hid_enabled` and `cloud_remote`; Convex gained the `remoteCommands` table, the `remote` permission and `remote.ts` (and `_generated/api.d.ts` lists the new module by hand, so run `convex codegen` after merging if another group added modules too); `Device` in `remote-devices.json` gained `role`; `input-bindings.json` is now version 4; new files `macros.json`.
