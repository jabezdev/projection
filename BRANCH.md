# Group 2: Outputs without a window (`group-02-offscreen-outputs`)

Status: done for the built features below (checks green; behaviour proven by unit and integration tests only, never run on a real church PC, a real NDI receiver or a real browser). SDI, OMT and Spout are skipped, and transparent output windows are not built.

## Goal

Let an output exist without a window: draw it off-screen at its own size and frame rate, read it back, and send the picture to NDI, a web page for OBS or a phone, a recording file or a text file. It builds on the output model of group 1 (`OutputDef`, per-output fitting, lower-third kind).

## Features covered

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

## What was built

- **Protocol** (`desktop/crates/protocol/src/outputs/feed.rs`, `mod.rs`, `validate.rs`, `tests.rs`): `FeedDef` (size, rate, backdrop, key colour, alpha mode, NDI, recording folder and alpha), `ShareDef` (the key), `TextFileDef`. `OutputDef` gains optional `feed`, `share`, `textFile`, all skipped when empty, so existing `outputs.json` files and wire fixtures are unchanged. `OutputsConfig::add_feed`, validation, and a rule that a window output never turns into a feed or back.
- **Render engine** (`desktop/crates/render_engine/src/feed/`, `engine/feeds.rs`): `FeedWorker`, a thread per feed that renders with the normal renderers into a transparent or solid backdrop, only when the scene or an animation changes, reads the frame back, converts premultiplied to straight alpha, and calls a `FrameSink`. An idle feed repeats its last frame once a second. `RenderEngine::add_feed / remove_feed`; feeds take part in canvas sizes, previews, the live monitor and media retention like any output.
- **Feeds crate** (`desktop/crates/feeds`): `FeedHub` joins everything. `ndi/` loads the NDI runtime with `libloading` (nothing is linked), `record/` encodes with FFmpeg (NVENC, then AMF, then libx264, then MPEG-4), `store.rs` and `encode.rs` keep the latest frame and encode PNG or JPEG once per version, `pages.rs` answers the web requests, `text.rs` writes files atomically.
- **Network server** (`desktop/crates/network_server/src/pages.rs`, `client.rs`, `lib.rs`): a small `OutputPages` hook for `/output/...`, with server-sent events. It uses the existing rule that other computers need "Allow phones and other computers" on.
- **App** (`desktop/crates/app/src/output/feeds.rs`, `outputs_store.rs`, `startup/outputs.rs`, `startup/remote_server.rs`, `shutdown.rs`): feeds start with the app, restart when edited, stop recordings cleanly on quit, are skipped by every window and display routine, and report problems through the `output:feed-notice` event (floating card). Commands: `add_feed_output`, `get_feed_status`, `start_recording`, `stop_recording`, `get_output_links`.
- **Control window** (`desktop/crates/app/frontend/src/screens/settings/output/`): in the existing Outputs settings tab, two buttons ("+ Feed", "+ Lower-third feed") in the existing add row, and fieldsets "Picture without a window", "NDI", "Recording", "Web page" and "Text file" in the existing editor. Window-only fieldsets (geometry, mask, video wall, test patterns) are hidden for feeds. The multiview dialog labels feeds "No window". Sandbox commands added in `demo/`.

## Decisions and assumptions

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

## Not done and follow-ups

- Not run on real hardware: no real NDI runtime, receiver, OBS or phone was used. The NDI frame layout is checked against the SDK header by size and offset tests and through a mock; confirm it with NDI Studio Monitor first.
- `cargo xwin check --target x86_64-pc-windows-msvc -p app` was not run: `cargo-xwin` is not installed on this machine. The new code has no `cfg(windows)` parts; the NDI library name and `libloading` are the only platform-dependent bits.
- Recording sound: tap the media engine's mix and add an AAC stream.
- The `Black` display state draws opaque black even on a transparent feed; a feed could treat it as clear.
- A file picker for the folder and text file paths (they are typed).
- HTTP is plain on the local network; HTTPS is not set up.
- ProRes recording and the hardware encoders (NVENC, AMF) were not exercised here; libx264 was.

## How to test by hand on the church PC

1. Install the NDI Runtime from ndi.video/tools. Settings, Outputs, **+ Lower-third feed**, tick **Send this picture on the network as an NDI source**. In OBS (NDI plugin) or NDI Studio Monitor pick "PALTO Lower third feed"; cue a song and check the words appear over transparency and follow slide changes. The settings show the receiver count.
2. Without the NDI Runtime, tick NDI again: a floating card names what to install and PALTO keeps working.
3. Tick **Share this output as a web page**, copy the address into an OBS Browser source (1920 x 360). Words should appear on the video, transparent, and change with the slide. Try a chroma background and check the key colour.
4. Turn on network access in Settings, Remote, open the phone address on a phone on the same Wi-Fi, or scan the QR code. Do the same for Projection (its window output) and check the picture follows.
5. **Start recording**, cue a few slides, **Stop recording**, play the file in VLC. Check the length, then try **Keep transparency** with a transparent feed.
6. Tick **Text file**, point it at `C:\Users\Church\Documents\now.txt`, add it as an OBS text source, change slides.
7. While recording, edit the feed size: a card says the recording stopped and where it was saved. Quit PALTO while recording and check the file still plays.
8. Watch the Task Manager with a feed idle: CPU and GPU should stay near zero.

## Merge notes

- **Base**: `group-01-output-model` (`f798c8b`), itself on `main`.
- `BRANCH.md` is replaced by this file; keep one per merged group as the repository chooses.
- Likely to conflict with other groups: `desktop/crates/protocol/src/outputs/` (any group changing `OutputDef`), `desktop/crates/app/src/output/outputs_store.rs`, `startup/outputs.rs`, `startup/remote_server.rs`, `commands/mod.rs`, `desktop/crates/network_server/src/{lib,client}.rs`, `desktop/crates/render_engine/src/{lib.rs,engine/mod.rs,engine/scenes.rs}`, `desktop/Cargo.toml` and `Cargo.lock` (new crate), `screens/settings/output/OutputsTab.tsx`, `modals/multiview/MultiviewModal.tsx`, `output/outputs.ts`, `demo/{commands,engine}.ts`, `styles/index.css`, `ROADMAP.md`, `ARCHITECTURE.md`.
