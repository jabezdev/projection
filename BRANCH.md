# Group 14: Audience messages and overlays (`group-14-audience-messages`)

Status: done (checks green; behaviour proven by unit, GPU scene, HTTP and UI sandbox tests, never run on a real display)

## Goal

Add audience-facing messages (nursery calls, parking alerts, static banners, scrolling tickers with queue and history), persistent overlays/props (lockable across clears with optional auto-clear), concurrent auto-rotating announcement loops (targeting either Projection or dedicated lobby screens), read-only LAN digital signage (`/signage`), and enhanced logo screen styling with idle standby and corner watermark support, all built directly on Group 1's multi-output and `Layer::Overlays` / `Layer::Messages` foundation.

## Features covered

- [Audience messages and alerts](research/features/audience-messages.md): **built** -- saved message templates with `{token}` and `<>` placeholders (Nursery call, Parking alert, Scrolling notice, Silence phones, plus user-created templates), corner badge / static banner / scrolling ticker styles, 6 positions, Info / Notice / Urgent accents, timed auto-hide or ticker pass count, FIFO queue with immediate replace option, recent recall history, and per-output targeting (defaults to Audience screens only so nursery calls never leak onto livestream lower thirds).
- [Persistent overlays / props](research/features/props-overlays.md): **built** -- saved prop library (Church logo bug, Corner clock, Service countdown mirroring the stage timer, Text banner / strap, Persistent ticker, Image overlay), anchor and margin placement, optional self-clear timer, per-output targeting, and lock-across-clears so locked props survive Clear (F1) and Clear Overlays (F9) while hiding on Black (B).
- [Announcement loops](research/features/announcements.md): **built** -- multiple named announcement loops running concurrently in the engine with automatic tick-driven rotation, per-slide duration overrides, shuffle order, slide enable/archive toggle, media image support with `MediaPlan` preloading, Fullscreen / Banner / Corner card display modes, per-output targeting (e.g. run a Lobby loop independently of main Projection), and optional stop-on-cue when advancing the main service.
- [Digital signage](research/features/signage.md): **built** -- both native HDMI lobby outputs (via per-output announcement loop targeting) and an offline-first, read-only LAN browser feed (`/signage`, `/api/signage`, QR code in Overlays -> Signage) for smart TVs, Fire TV, Apple TV, Raspberry Pi or tablets, with rotating slides, live clock, church logo, active service name, optional live lyric mirroring, audience alerts, in-browser slide caching, and strictly allow-listed image serving.
- [Logo screen](research/features/logo-screen.md): **built** -- customizable logo screen background color, fit (Contain / Cover), scale %, custom standby text when no logo image is set, automatic idle standby mode when nothing is cued, and optional live corner logo watermark with corner, scale and opacity controls in Settings -> Logo & backgrounds.

## What was built

- **Protocol (`desktop/crates/protocol`)**:
  - `src/overlays/{mod.rs, messages.rs, props.rs, announcements.rs, validate.rs, tests.rs}`: `OverlaysConfig`, `OverlayTargets`, `OverlayAnchor`, `MessageTemplate`, `MessageHistoryEntry`, `AudienceMessageRequest`, `ActiveAudienceMessage`, `PropDef`, `PropKind`, `PropStyle`, `ActiveProp`, `AnnouncementLoop`, `AnnouncementSlide`, `ActiveAnnouncement`, `AnnouncementControl`, `LogoSettings`, `SignageSettings`, token extraction/substitution, validation and repair.
  - `src/program.rs`, `src/commands.rs`: optional/defaulted overlay fields on `ProgramState` (`audience_message`, `audience_queue`, `active_props`, `announcements`) and `EngineCommand` variants for messages, props, and announcement loops.
  - `tests/typescript.rs` and `desktop/crates/app/frontend/src/api/protocol.fixtures.ts`: updated wire fixtures including `overlaysConfig`.
- **Core engine (`desktop/crates/core_engine`)**:
  - `src/engine/overlays.rs`, `src/engine/{mod.rs, commands.rs, layers.rs, selection.rs}`: FIFO alert queue, immediate replace, auto-expiration, prop lock/auto-clear, concurrent announcement loop playback/shuffle/pause/resume/step/jump, stop-on-cue for main-audience loops, and tick-driven timers.
  - `src/engine/tests/overlays.rs`: unit tests covering alert queueing/promotion, prop locking/auto-clear, and announcement loop timing and stop-on-cue isolation.
- **Render engine (`desktop/crates/render_engine`)**:
  - `src/scene/overlays.rs`, `src/scene/mod.rs`, `src/lib.rs`: `LogoStyle`, `AudienceMessageLayer`, `PropLayer`, `AnnouncementLayer` on `MainScene`.
  - `src/main_scene/{overlays.rs, announcement_draw.rs, renderer.rs}`: native wgpu `DrawList` rendering for fullscreen/banner/corner-card announcements (with image crossfade via `MediaStage`), image/clock/countdown/banner/ticker props, banner/ticker/corner audience alerts, and enhanced logo screen (custom background color, scale, fit, standby text), with idle-friendly `activity()` that only redraws when tickers scroll, clocks/countdowns tick, or media fades.
  - `src/main_scene/tests.rs` and `tests/scenes.rs`: unit and headless GPU rendering tests.
- **Network server (`desktop/crates/network_server`)**:
  - `src/signage.rs`, `signage/{index.html, signage.css, signage.js}`, `src/{lib.rs, http.rs, client.rs}`: read-only LAN digital signage page and JSON/image API gated by `Listen.signage`, serving only allow-listed image paths from the active signage payload.
  - `tests/feed.rs`: HTTP integration test covering `/signage`, `/api/signage`, allow-listed image serving, and 404 rejection for unknown IDs.
- **Desktop backend (`desktop/crates/app/src`)**:
  - `output/overlays_store.rs`: `overlays.json` atomic persistence, signage payload builder, and Tauri commands (`get_overlays_config`, `save_overlays_config`, `send_audience_message`, `dismiss_audience_message`, `remove_queued_message`, `clear_audience_queue`, `toggle_prop`, `clear_props`, `start_announcement_loop`, `control_announcement_loop`, `get_signage_status`).
  - `output/scene/{overlays.rs, projection.rs, feed.rs, media_plan.rs, tests.rs}`, `startup/{settings_files.rs, outputs.rs, remote_server.rs}`, `remote.rs`, `commands/mod.rs`: per-output overlay routing, idle logo activation, corner watermark injection (suppressed on the Logo screen), locked-prop preservation across clears, and overlay media preloading.
- **Desktop UI & Demo Sandbox (`desktop/crates/app/frontend/src`)**:
  - `output/overlays.ts`: TypeScript overlay types, defaults, template token helpers, and `useOverlaysConfig` hook.
  - `modals/overlays/{OverlaysModal, MessagesTab, PropsTab, AnnouncementsTab, SignageTab, TargetPicker}.tsx` and `overlays.css`: tabbed modal through `ui/modal/Modal` in PALTO's flush style, opened via a compact `Overlays` button in the Projection bar (with live orange count badge when active) or `Ctrl+M`.
  - `screens/settings/output/BackgroundsTab.tsx`: logo screen background, fit, scale, standby text, idle standby, and corner watermark settings inside the existing Logo fieldset.
  - `demo/{overlays.ts, engine.ts, commands.ts, engine.test.mjs}`: browser sandbox simulation and tests for all overlay commands.

## Decisions and assumptions

- **Default audience-message target is `AudienceOnly` (excludes `LowerThird` and `Stage`)**: Prevents nursery calls and parking alerts from leaking onto the church's YouTube/livestream lower third by accident, while still allowing one-click opt-in to `AllAudience`, `AllOutputs`, or explicit output checkboxes. Alternative not taken: broadcasting alerts to all outputs by default (frequent volunteer mistake reported across church presenter forums).
- **Single modal (`Overlays`, `Ctrl+M`) from the existing Projection bar + Logo fields inside Settings -> Logo & backgrounds**: Preserves the settled three-column operator layout, right-column stack, and flush visual style with minimal footprint (one button beside `All` in the Projection bar). Alternative not taken: adding a fourth column or permanent right-column drawer (would crowd the 1080p/720p operator layout).
- **Engine-owned timing with `overlays.json` definitions**: `core_engine` owns active/queued alerts, active props, and running announcement loops with deterministic `now_ms` deadlines, while `overlays.json` stores templates, prop definitions, slides, logo styling, and signage settings. Keeps live state in the engine (Architecture Decision #3) and avoids pushing large slide lists over every `ProgramChanged` event. Alternative not taken: storing full prop/slide definitions inside `ProgramState` (bloats wire snapshots) or running timers in React (violates engine ownership).
- **Read-only LAN `/signage` web feed gated separately from remote control**: Any lobby smart TV, Fire TV, Apple TV, or tablet can open `http://palto.local:8080/signage` with zero install and zero pairing friction, while remaining strictly read-only and allowing only explicitly referenced slide/logo image paths (same security posture as `/feed/v1` for OBS). Alternative not taken: requiring device pairing for read-only foyer TVs (painful on TV remotes) or building a separate native TV app (scoped to Group 26).
- **Locked props survive Clear (F1) and Clear Overlays (F9), hidden only by Black (B)**: Matches FreeShow locked overlays and MediaShout Key Objects so a church logo bug or wall clock stays up through transitions and clears, while Black remains the absolute emergency mute-visual button. Alternative not taken: making locked props survive Black (breaks operator trust in Black as an emergency kill switch).

## Not done and follow-ups

- **Not run on real hardware or in the GUI**: verified by `bun run check` and `bun run test:rust` only (the brief forbids launching the GUI app or binding port 8080 in parallel). Hand-test the items below on the church PC before Sunday.
- **Windows cross-check**: no new `cfg(windows)` code was added by this branch.
- **Remote phone UI tabs for nursery alerts**: paired remote devices can already send the new `EngineCommand` variants over `/ws`, and a dedicated LAN nursery submission form can be added on top of Group 6's unified action/role system.
- **Calendar-scheduled signage playlists and HDMI-CEC TV power control**: out of scope for the church-PC offline baseline; belongs with Group 16 (Calendar) and Group 23 (Production gear).
- **QR code props and rich slide canvas editor for announcement slides**: depends on Group 4's unified slide/element model.

## How to test by hand on the church PC

1. **Nursery call & queue**: Press `Ctrl+M` (or click **Overlays** in the Projection bar), pick **Nursery call**, type `42`, press Enter — verify the amber corner badge appears on Projection (and NOT on a Lower third output if added). Send a second alert with **Add to queue**, dismiss the first, and verify the queued alert appears automatically and auto-hides after its duration.
2. **Scrolling ticker**: Pick **Parking alert**, enter a plate number, click **Show alert** — verify smooth scrolling at the bottom of Projection and that pressing `F5` hides/restores messages.
3. **Persistent props & locks**: Open **Props**, toggle **Corner clock** (locked) and **Guest Wi-Fi** (unlocked). Press `F1` (Clear) and `F9` (Clear Overlays) — verify **Guest Wi-Fi** clears while **Corner clock** stays visible. Press `B` (Black) — verify both hide, then press `B` again to return.
4. **Concurrent announcement loops**: Add a second Audience output ("Lobby TV") in **Settings -> Outputs**, then in **Overlays -> Announcements** target an announcement loop to **Lobby TV** and click **Start**. Cue songs on Projection and verify **Lobby TV** keeps rotating announcements independently while Projection shows worship lyrics.
5. **LAN Digital Signage**: Open **Overlays -> Signage**, check **Share read-only digital signage page on this network**, scan the QR code or open `http://<church-pc-ip>:8080/signage` on a phone or smart TV browser — verify slides rotate with clock, title, optional live lyrics mirror, and live alerts.
6. **Logo screen & watermark**: Open **Settings -> Logo & backgrounds**, set a custom logo background color, adjust **Logo scale**, enter **Standby text**, enable **Show logo screen automatically when nothing is cued**, and test **Corner logo watermark** — verify the watermark shows over live slides and hides on the Logo screen.

## Merge notes

- **Base**: `origin/group-01-output-model` (commit `f798c8b`).
- **Files likely to conflict with other groups**:
  - `desktop/crates/protocol/src/{lib.rs, program.rs, commands.rs}` and `desktop/crates/protocol/tests/typescript.rs` + `desktop/crates/app/frontend/src/api/protocol.fixtures.ts`
  - `desktop/crates/app/src/{commands/mod.rs, remote.rs}` and `desktop/crates/app/src/startup/{settings_files.rs, outputs.rs, remote_server.rs}`
  - `desktop/crates/app/src/output/scene/{mod.rs, projection.rs, feed.rs, media_plan.rs}`
  - `desktop/crates/app/frontend/src/app/{App.tsx, useShortcuts.ts, dialogs/Dialogs.tsx, dialogs/useDialogs.ts}`
  - `desktop/crates/app/frontend/src/columns/outputs/{OutputsColumn.tsx, ProjectionPanel.tsx}`
  - `desktop/crates/app/frontend/src/screens/settings/{SettingsScreen.tsx, output/BackgroundsTab.tsx}`
  - `desktop/crates/app/frontend/src/styles/index.css`
  - `ROADMAP.md`, `ARCHITECTURE.md`, and `BRANCH.md`
