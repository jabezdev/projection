# Group 13: Stage screen (branch `group-13-stage`)

Status: done. Base: `group-04-elements` at ff4c0bc.

## Goal

Make the stage useful for a band and a speaker: more timer kinds with warning colours, clocks and notes on stage layouts, the stage on phones, and the next slide and speaker notes for presentations.

## Features covered

- [Timers](research/features/timers.md): partial. Count down (existing), count up and count to a time of day, with +/-1 minute and pause. One timer at a time; no timer from a calendar event, no per-item or service-start timers, no end action.
- [Clocks](research/features/clocks.md): partial. `{time}`, `{time.24}` and `{time.seconds}` tokens in any layout, 12 or 24 hour. No analogue clock, no time zones.
- [Over-time warning](research/features/overtime-warning.md): built. Timer text in a stage layout turns amber at the confidence "warn" minutes (Settings, default 2) and red past zero, with the status words Time left, Wrap up, Over time. No flashing or pulsing. Count-up never warns.
- [Stage layout editor](research/features/stage-layout-editor.md): partial. Timer, status, clock, notes and slide-picture tokens in the existing editor, a "Live picture" choice on picture boxes, three new starters (Band with timer, Big timer and clock, Speaker with notes). No per-layout password, no per-device layout.
- [Stage on phones](research/features/stage-remote-device.md): partial. A read-only page at `http://palto.local:8080/stage` with Words, Speaker and Clock views chosen on the phone. It does not draw the designed stage layout. No chord notation, no password, no layout pinning from PALTO.
- [Stage messages](research/features/stage-messages.md): partial. Eight quick messages (one tap shows, tap again hides) next to the existing note box. No saved custom list, scrolling ticker or auto-clear.
- [Stage display](research/features/stage-display.md): partial. Speaker notes and next slide for presentations, next and notes on phones. No live mirror of the audience output.

## What was built

- Timers: `TimerKind` and `StageTimer.kind` (`protocol/src/program.rs`), `TimerAction::StartUp` and `StartTo` (`commands.rs`), engine in `core_engine/src/engine/commands.rs`. The old timer JSON still loads as a countdown. Confidence footer shows Elapsed, Starts in, Wrap up, Over time (`render_engine/src/confidence/stage.rs`, `StageClock.up`, `to_time`).
- Control window: `columns/outputs/stage/TimerModes.tsx` (Count up, Until a time) under the presets, `untilTime.ts` (next occurrence of a clock time, with a test), `quickMessages.ts` and a chip row in `StageNote.tsx`. Pause is hidden for count-to-time.
- Layout tokens: `protocol/src/model/layout/timer.rs` (`timer_view`, `timer_vars`, `format_clock`), `vars.rs` (`notes`, `slide.image`, `next.image`, slide number for presentations), token list in `tokens.rs` and `frontend/src/layout/tokens.ts`.
- Scene building (`app/src/output/scene/elements.rs`): timer and clock variables, amber and red tint for any text box that uses `{timer}` or `{timer.label}`, image paths expanded from tokens, `stage_refresh` picks 1 s or 15 s. `feed.rs` uses it instead of the fixed 15 s.
- Notes: `ItemContent::Presentation.notes` (one per slide, optional), a note field per slide in `PresentationEditor.tsx`; the item's own notes are the fallback. Convex presentation items accept optional `notes` (`web/backend/convex/schema.ts`).
- Starters: `protocol/src/model/layout/stage_starters.rs`.
- Phones: `protocol/src/stage_feed.rs` (`StageFeed`), `network_server/src/stage.rs`, routing in `client.rs` and `http.rs`, page in `network_server/remote/stage.{html,js,css}`, `stage_enabled` in settings, a "Stage on phones and tablets" box in Settings, Remote, and a system-check line. Tests: `network_server/tests/stage.rs`.

## Decisions and assumptions

- A timer is one record with a kind; count to a time is a countdown whose length is fixed when started (the engine takes the target time of day, the UI picks the next occurrence). Why: one `remaining_at`, one renderer path, old data unchanged. Not taken: separate timer types and several timers at once.
- Warnings are colour only, using the existing "warn" minutes setting; no flashing. Why: stays light, nothing redraws faster, and flashing is hard on speakers. Not taken: two thresholds and four flash modes.
- Timer tint is applied to any text box that uses a timer token, not a new "timer" element. Why: the editor and model stay as they are.
- Stage on phones is a separate read-only feed and page, off by default, with no pairing, like the OBS feed. Why: musicians join in one tap, nothing can be controlled, and remote roles belong to group 6. Anyone on the network can read the stage text while it is on. Not taken: reusing the paired remote (pairs give control) or a password per layout.
- The phone page uses three fixed views, not the designed layout. Why: no second layout renderer in JavaScript. Timers on phones run from the server clock offset so they stay in step.
- Presentation notes are one text per slide, stored only in the service item (`ServiceItem.content`), not in `SessionItem`; `program_vars` reads them from the live service. Why: `SessionItem` literals stay unchanged.
- Warn minutes for phones are fixed at 2 (the setting default); the page does not know the configured value.

## Not done and follow-ups

- Windows check (`cargo xwin check`) not run: no Windows-only code was touched and this machine has no `rustup`.
- Timers: calendar or service-start timers, end actions, several timers, analogue clocks, progress bar or ring display.
- Phones: draw the designed stage layout, per-device chord and layout choice, password, pin layout by URL.
- Messages: saved custom messages, ticker, auto-clear after a time.
- Notes: import from PowerPoint (group 19); there is no notes field in a PDF.
- Slide pictures on stage load images from the same paths as the projection; they are not downscaled for the 720p screen.

## How to test by hand on the church PC

1. Settings, Confidence screen, Stage layout, New stage layout, "Speaker with notes". Add a presentation, type a note under a slide, choose the layout and cue the slide: the slide, next slide and note show on the 720p screen.
2. Under the confidence preview press Count up: the footer shows Elapsed. Type a time in Until and press play: it shows Starts in, then Wrap up in the last two minutes (amber) and Over time (red).
3. Choose "Big timer and clock" or "Band with timer" and repeat step 2: the timer text turns amber and red.
4. Tap a quick message: it shows on the stage, tap it again to hide.
5. Settings, Remote, tick "Show the stage screen on devices on this network", open the address on a phone on the same Wi-Fi. Tap the screen to switch Words, Speaker and Clock; start a timer and cue a song.

## Merge notes

Base `group-04-elements`; replaces its `BRANCH.md` (keep both when merging). Likely conflicts: `protocol/src/program.rs`, `protocol/src/commands.rs`, `protocol/src/model/service.rs` (`ItemContent::Presentation`), `protocol/src/model/layout/{vars,tokens,starters,mod}.rs`, `protocol/src/lib.rs`, `app/src/output/scene/{elements,feed,confidence}.rs`, `app/src/{remote,settings}.rs`, `network_server/src/{lib,client,http,mdns}.rs` (`Listen` and `Advert` gained a field), `web/backend/convex/schema.ts`, `frontend/src/screens/settings/RemoteSettings.tsx`, `frontend/src/columns/outputs/stage/*`, `api/protocol.fixtures.ts` (regenerate with `UPDATE_PROTOCOL_FIXTURES=1 cargo test -p protocol --test typescript`).
