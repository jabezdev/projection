# Group 23: Production gear

Status: done. Untested against real devices (see "How to test by hand").

## Goal

Let PALTO drive the production gear around a service without ever depending on it: OBS, PJLink projectors, an ATEM switcher, DMX lighting and other presentation programs. Everything is optional and off by default. A device that is missing, off or slow never holds up a service.

## Features covered

| Feature | Research | Status |
| --- | --- | --- |
| OBS control: scene per kind of content, start and stop stream and recording, status | [obs-control](research/features/obs-control.md) | built |
| OBS dock | [obs-dock](research/features/obs-dock.md) | built (the phone remote page as an OBS custom browser dock; no pairing on the same computer) |
| ATEM: program input and upstream keyer per kind of content, cut, auto | [atem-integration](research/features/atem-integration.md) | built, untested on hardware; media pool upload skipped |
| Projectors: PJLink power, blank, status, lamp hours, faults | [projector-control](research/features/projector-control.md) | built; RS-232 and Wake-on-LAN skipped |
| Lighting: Art-Net and sACN, named scenes with fades, scene per kind of content, lights off | [lighting-dmx](research/features/lighting-dmx.md) | built; Hue, CITP, MIDI lighting skipped |
| Driving other presenters: ProPresenter 7, OpenLP and any web address follow next, previous and clear; slide text file | [drive-other-presenters](research/features/drive-other-presenters.md) | partial; keystroke drivers skipped |

## What was built

- `desktop/crates/gear` (new, no Tauri): `obs/` (WebSocket v5: auth, identify, events, requests), `pjlink/` (class 1 over TCP with MD5 auth), `atem/` (UDP handshake, acks, resend, state dump, commands), `dmx/` (Art-Net and sACN packets, scenes, fades), `presenters/` (tiny HTTP client, presets, text file), `link.rs` (health and backoff), `look.rs` (what is on air), `observe.rs` (state to presenter steps), `devices.rs` (links and per-look actions), `actor.rs` (one task, bounded message queue, status published as a watch).
- `desktop/crates/app/src/gear/` and `startup/gear_service.rs`: settings in `gear.json` (set aside and reported if unreadable), Tauri commands `get_gear_config`, `set_gear_config`, `get_gear_status`, `gear_do`, and the follower that turns engine events into `Observed` values.
- `protocol::InputAction`: eleven new actions (OBS stream and recording, projectors on, off, blank, show, ATEM cut and auto, lights off). They work from keys, MIDI, Stream Deck and OSC (`/palto/obs_start_stream` and so on) like every other action.
- Frontend `screens/settings/gear/`: one new tab, Settings, Gear (device sections, one "When this is on air" table, Apply and Undo changes). Nothing in the three columns changed.
- `network_server/remote/remote.js`: on localhost the remote skips pairing, which is what makes the OBS dock work with no code.

## Decisions and assumptions

- **Devices follow what is on air.** Eight "looks" (song, scripture, video, slides and images, camera or screen, logo, black, nothing on air) derived from the service item and display mode. Each device has an optional action per look. Alternative: a free-form cue and macro editor. Not taken: far more UI for a volunteer, and the research shows scene-per-content-type is what churches use.
- **State, not events.** When a device connects (or reconnects) the current look is applied to it, and commands sent while it was away are dropped. Alternative: queue commands. Not taken: a late scene switch after OBS restarts is worse than none.
- **Apply button.** Gear settings are saved and connected together with Apply, not per field, so half-typed addresses are never dialled.
- **One universe, scenes are whole frames.** A lighting scene sets listed channels and everything else goes dark, so switching scenes is predictable. Idle refresh is 2 Hz, fades 30 Hz, only while something is enabled. Alternative: scenes that layer. Not taken: confusing to debug on a dark stage.
- **PJLink opens a connection per poll and per command** (every 10 s). Many projectors allow one connection and drop idle ones. Blank uses video mute (10 or 11) so audio is untouched. Power off is never automatic.
- **Presenters mirror steps, not content.** Next and previous inside an item, moving to the next or previous item, and Black or Clear (their clear). Jumps are not mirrored. Presets: ProPresenter 7 (`/v1/trigger/next`, `/v1/trigger/previous`, `/v1/clear/layer/slide`), OpenLP (`/api/v2/controller/progress`, `/api/v2/core/display`), plus a custom web address with three requests. Alternative: keystroke injection. Not taken: needs focus, fragile, Windows-only.
- **Passwords are stored in `gear.json` in the data folder**, in plain text, like the other settings. They guard a LAN device, not an account.
- **No new top-level UI.** OBS state, projector power and so on are shown only in Settings, Gear. Operators act through the existing Controls bindings (keys, MIDI, Stream Deck, OSC) instead of a new strip.
- **Remote page on localhost needs no pairing.** The server already treated loopback with a local origin as trusted; the page now uses that.

## Not done and follow-ups

- Nothing was run against real OBS, PJLink projectors, ATEM or lighting nodes. All protocol work is proven against fake servers written from the specifications, which only proves self-consistency.
- The ProPresenter and OpenLP request paths come from their public docs and memory; confirm them against the installed versions.
- ATEM media pool upload (animated lower thirds), macros, multiple mix effects and audio are not built; only ME1.
- No PJLink input switching, RS-232, Wake-on-LAN, Hue, MIDI lighting or CITP.
- Presenters: no keystroke drivers (EasyWorship, MediaShout), no FreeShow, Holyrics or Voxxa-style position check. Use the custom web address for FreeShow and Holyrics.
- A hotkey list for per-scene buttons is not built; scenes follow content.
- The OBS WebSocket client does not support TLS (`wss`), which OBS does not offer by default.

## How to test by hand on the church PC

1. Settings, Gear. Nothing is on. Apply with everything off changes nothing.
2. OBS: Tools, WebSocket Server Settings, enable, set a password. In PALTO enable OBS, enter the password, Apply. Expect "Connected to OBS" and the scene list in the "When this is on air" table. Pick scenes for Song and Black, cue a song and press B: the program scene follows. Start and stop the stream with the buttons (use a test stream key). Close OBS: the line turns amber, PALTO carries on; reopen OBS: the scene is set again within a few seconds.
3. Dock: in OBS add a custom browser dock with `http://127.0.0.1:8080/`; the PALTO remote opens without a code.
4. Projector: enable the network control on it, add its address, Apply. Expect power, lamp hours and faults. Try Switch on, Blank, Show picture, and Black with "Blank the picture".
5. ATEM: enter the address, Apply. Expect the product name and the input list. Set program inputs and the keyer for Song and Black, then cut and auto from the buttons.
6. Lighting: Art-Net node or sACN console, universe, a scene such as `1=255 2=180`, Apply, Try it.
7. Other presenters: add ProPresenter or OpenLP, Apply, "Check connections", then step slides in PALTO.
8. Unplug the network cable of each device during a rehearsal: PALTO must not stutter.

## Merge notes

- Base: `main` at 0.5.0.
- Likely conflicts: `desktop/Cargo.toml` and `Cargo.lock` (new crate), `crates/protocol/src/input.rs` (`InputAction` list and `ALL` length), `crates/app/src/input/mod.rs` (`commands` match and `perform`), `crates/app/src/commands/mod.rs` (handler list), `crates/app/src/startup/mod.rs` and `startup/notices.rs`, `frontend/src/api/input.ts` (labels), `frontend/src/screens/settings/SettingsScreen.tsx` (tab list), `frontend/src/styles/index.css`, `frontend/package.json` (test list), `ROADMAP.md`, `ARCHITECTURE.md` (decision number 17).
- `network_server/remote/remote.js` has a small localhost change near `check()`.
