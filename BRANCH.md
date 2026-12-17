# Group 3: live sources

Status: done. Everything builds and its logic is covered by tests, but no real camera, NDI runtime, phone or Windows machine was available, so the hardware paths are untested (see "How to test by hand").

Base: `main` at 874aa06. Branch: `group-03-live-sources`.

## Goal

One source layer for any video that arrives live: cameras, capture cards, NDI, phones and laptops sending their camera or screen, and web pages (YouTube, Google Slides, Canva and any address). The screens and windows capture that already existed is the same layer, so a live source is cued, shown on the projection and confidence screens, faded to black when it fails, and switched between like the screen captures were.

## Features covered

| Feature | State | Notes |
|---|---|---|
| [camera-input](research/features/camera-input.md) | built | FFmpeg device input (DirectShow on Windows, V4L2 on Linux), reconnects every 2 s after an unplug. Checked end to end with FFmpeg's virtual `lavfi` device; no physical camera tried. |
| [capture-input](research/features/capture-input.md) | partial | USB and HDMI capture cards work as cameras. Native SDI and DeckLink input skipped (needs the Blackmagic SDK). |
| [phone-camera](research/features/phone-camera.md) | built | Phone page over local HTTPS with a QR code per sender slot. Not tried on a real phone. |
| [ndi-input](research/features/ndi-input.md) | built | NDI runtime loaded at run time from NDI Tools. Discovery by name; no static IPs or groups yet. Not tried against a real runtime. |
| [screen-capture-input](research/features/screen-capture-input.md) | built | Screen and window capture already existed. Added screen sharing from other computers and Android phones through the same sender page. No audio. |
| [web-page-item](research/features/web-page-item.md) | built | Hidden webview window captured like any window. Not tried on Windows. No clicking into the page from the operator screen yet. |
| [online-video](research/features/online-video.md) | partial | YouTube and Vimeo links become clean embeds with autoplay and start time. Needs internet while cued. No download for offline use. |
| [google-slides-canva](research/features/google-slides-canva.md) | partial | Slides and Canva links open in their embed players, with Previous and Next. The deck must be shared by link. No account sign-in or picker. |

## What was built

Protocol (`desktop/crates/protocol/src/library.rs`)
- `CaptureKind` gains `camera`, `ndi`, `phone`, `web`. `CaptureSource` gains an optional `mode` (camera size and speed, web page size) and `CaptureSource::new`.

Camera (`media_engine/src/camera/`)
- `list.rs` lists devices through `avdevice_list_input_sources`, `run.rs` opens, decodes and converts to BGRA, `mode.rs` parses `1280x720@30`. Falls back to the device's own mode when the asked one is refused.

Source layer (`app/src/capture/`)
- `input.rs`: the `Input` trait (list, start, problem text) next to the existing screen `Backend`.
- `captures.rs`: starts by kind, keeps a source running for 3 seconds after it leaves the air (`LINGER`), restarts a source when its mode changes. Starting never blocks the scene thread: every input opens its device on its own thread and reports problems through `FrameSlot::lose`, which a returning picture now clears.
- `camera.rs`, `phone.rs`, `ndi/` (`ffi.rs` is the thin C layer, `mod.rs` the receive loop), `web/` (`url.rs` turns links into embeds, `host.rs` is the Tauri window, `mod.rs` ties a window to a window capture).
- `windows.rs` and `x11.rs`: `own_window` so the web source can capture the app's hidden window; own windows are listed nowhere in the pickers.
- Commands: `get_inputs`, `list_input_sources`, `web_page_key`, `check_web_address`.

Phone sender (`network_server/src/live/`, `app/src/senders.rs`)
- HTTPS and WebSocket listener on port 8443 with its own certificate (`tls.rs`), the sender page (`send.html`), a hub of four slots, and `Hub` hooks the app uses to attach a sink and tell the phone when to start and stop sending.
- Commands: `get_senders`, `set_senders_enabled`. New config field `senders_enabled`.

Control window (`app/frontend/src`)
- Insert picker (`MiniLibrary`): the "Captures" chip is now "Live" and lists cameras, NDI sources and the four sender slots next to the screens and windows, plus a "Web page..." tile that opens an address field (`WebAddressForm`).
- Source picker in the stream card (`SourcePicker`) lists the same. The stream card (`CaptureCard`) shows the right icon and name per kind, and web pages get Previous, Next (slides and Canva only) and Reload.
- Item editor (`CaptureSettings`, `kinds/live/`): a "Kind of source" menu, then the matching fields: device lists with a size menu for cameras, NDI list, sender slots with an on/off switch and QR code, web address and page size.
- Labels and icons by kind live in `library/liveSources.ts`; the system check lists cameras and whether the NDI runtime is installed (`system/check/live.rs`).

Installer: `build-windows.sh` also copies `avdevice` and `avfilter` into the bundle; the deb depends on them.

## Decisions and assumptions

1. **Hidden webview, not CEF.** Web pages open in a borderless window of the app's own webview, parked off screen, and the existing window capture reads it. CEF would add about 250 MB to the installer and a second Chromium to a 8 GB computer; WebView2 is already there. Alternative not taken: CEF off-screen rendering (cleaner frames, much heavier). On Windows the window gets its own WebView2 profile and browser flags so the browser does not pause an off-screen window and videos may autoplay.
2. **FFmpeg for cameras, not a camera crate.** FFmpeg is already in the app, reads DirectShow and V4L2, decodes MJPEG and YUY2, and can be tested with a virtual device. Alternative: MediaFoundation through `nokhwa` (a new dependency, no way to test here).
3. **JPEG frames over a WebSocket, not WebRTC.** The phone page sends 15 fps JPEGs at up to 1280 px. This is about 150 to 300 ms behind, which suits IMAG and slides but not lip sync. A WebRTC stack would add around a hundred crates and more CPU on the 2200G. The phone is told to stop sending when its source is not live, which saves battery and Wi-Fi.
4. **HTTPS with the app's own certificate, one sender per slot, four slots, key per launch.** Phones only allow the camera on HTTPS pages, so the sender page is served on port 8443 with a self-signed certificate (kept in the data folder). Phones show a one-time warning. The link carries a random key made at launch, so old links stop working after a restart, and the listener is off until the operator ticks the switch (picking a phone source ticks it). A new sender in a slot replaces the old one.
5. **No audio for phones, screen sharing or NDI.** Video only. A web page's sound plays straight to the computer's default speakers, outside the PALTO mixer, master volume and fades.
6. **NDI is loaded, never bundled.** The runtime comes from the free NDI Tools (`NDILIB_REDIST_FOLDER` or the system path) so no licence terms ship in the installer. Frames are requested as BGRA, so the receiver does the conversion.
7. **Source details stay on the computer.** Camera names, NDI names, sender slots and web addresses stay in `device_binding` with the screens and windows and never sync, and no Convex function changed. The cost: a YouTube link added on one computer is not on the other. Alternative: sync web addresses (needs an optional field in Convex).
8. **3 second grace.** Cueing away from a camera or page and back within 3 seconds reuses it; otherwise it is closed, so a camera light goes off and a page stops playing.
9. **Preset sizes.** Cameras ask for 1280 x 720 at 30 by default (menu offers 1080p30, 720p60, 540p, 480p); web pages render at 1280 x 720 or 1920 x 1080. Pictures reach the screens at most every 33 ms, so 60 fps modes show 30.
10. **Existing layout kept.** No column, strip or screen moved. Additions: a chip renamed, a tile, a menu and fieldsets in the existing editor, three buttons in the existing source panel.

## Not done and follow-ups

- Run the hand tests below, especially the web source on Windows: if the hidden window does not deliver frames, the fallback is WebView2 `CapturePreview` (slower) or CEF.
- Slides and Canva stepping uses synthetic key presses; confirm they move the embed players.
- IP camera and HLS or RTSP addresses (FFmpeg can read them; needs a URL field in the camera tab).
- NDI static addresses, groups and low-bandwidth proxy; NDI and camera audio.
- Click, scroll and keyboard forwarding into web pages from the operator screen.
- Offline YouTube (yt-dlp), Google Drive and Canva sign-in pickers.
- A live thumbnail in the item editor and cue card instead of an icon.
- WebRTC for lower delay and audio, if IMAG over the phone page proves too slow.
- Numeric hot keys for switching cameras: items with several sources already switch with Take live.
- Installer deb package names for the new FFmpeg libraries follow the existing pattern and were not checked.

## How to test by hand on the church PC

1. Plug in a USB camera or capture card. Add an item, choose Live, pick the camera, cue it. Unplug it: the screens go black and the cue says why; plug it back: the picture returns within 2 seconds. Try 1080p30 with the capture card.
2. Install NDI Tools, run Studio Monitor or OBS with NDI on another computer, pick it under Kind of source, NDI. Without NDI Tools the editor and Settings, System check explain what to install.
3. Phone: add a Phone or laptop item (this switches sending on). Scan the code with a phone on the same Wi-Fi, accept the certificate warning, allow the camera. The phone says "waiting for the operator" until the item is live, then "On air". Try an Android phone's screen share and a laptop's. Check the Windows firewall prompt for port 8443.
4. Web: add a Web page item with a YouTube link, a Google Slides link shared with anyone, a Canva share link and a normal page. Cue each and watch the projection; check the picture is not black, the sound comes out of the default speakers, and Previous and Next change slides. Look in Task Manager for the extra WebView2 process while it is cued and that it goes away after.
5. Leave a source live for 30 minutes and watch CPU on the 2200G (one 1080p camera and one web page should stay well below half).
6. Update the installer build and check that `avdevice` and `avfilter` DLLs are in the install folder.

## Merge notes

- Base `main`; no other group's branch is needed. Group 19 (presentations) builds on this one.
- Likely conflicts: `ARCHITECTURE.md` (lines 17 and 18) and `ROADMAP.md` (group 3 line); `desktop/Cargo.toml` (ffmpeg `device` feature), `crates/app/Cargo.toml` (`url`, `libloading`), `crates/network_server/Cargo.toml` and `src/lib.rs` (`pub mod live`); `app/src/settings.rs` (`senders_enabled`), `commands/mod.rs`, `startup/outputs.rs`, `main.rs`, `system/check/devices.rs` and `mod.rs`; `protocol/src/library.rs`; `ui/Icons.tsx`, `MiniLibrary.tsx`, `CaptureCard.tsx`, `CaptureSettings.tsx`.
- Any branch that writes `CaptureSource { kind, id, name }` as a literal must switch to `CaptureSource::new` (or add `mode: None`) after merging.
- Group 2 (NDI out, outputs without a window) will want NDI loading too: `capture/ndi/ffi.rs` already loads the runtime and could be shared.
