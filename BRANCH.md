# Group 15: Running a service

Status: done. Branch `group-15-running-service`, base `main`.

## Goal

Make the operator's job during a service lighter: see the plan and whether the service is on track, let items start and move on by themselves when the team wants that, run everything with one button, see what has been shown, add things on the fly, and print the order.

## Features covered

| Feature | Research | State |
| --- | --- | --- |
| Planned times and on-track | [service-timing](research/features/service-timing.md) | built |
| Start items at a time | [auto-start](research/features/auto-start.md) | built (clock time per item, one-minute warning); weekday auto-load of a service skipped |
| Auto-advance and loops | [auto-advance](research/features/auto-advance.md) | built (per item and per section, after video ends, repeat, hold); audio-synced, timecode and "then play cue X" skipped |
| Single-button mode | [sequential-mode](research/features/sequential-mode.md) | built |
| Shown markers | [live-progress](research/features/live-progress.md) | built |
| Insert while live | [live-insertion](research/features/live-insertion.md) | built (Ctrl+K, quick text; Bible dialog already did it) |
| Quick text | [quick-text](research/features/quick-text.md) | built (Ctrl+T); live-as-you-type and presets skipped |
| Print the order | [print-service](research/features/print-service.md) | built (print and copy as text); no PDF writer |

## What was built

**Data model** (`protocol::model`, Convex, shared edits)
- `ServiceItem.timing: Option<ItemTiming>` in [timing.rs](desktop/crates/protocol/src/model/timing.rs): `plannedS`, `startMinutes`, `advanceS`, `repeat`. Optional everywhere. New `ItemField::Timing` edit op with the label "Change timing of ...", so it is one undo step and syncs.
- Convex: `itemTiming` in `schema.ts` (`serviceItem` validator and the `serviceItems` table), carried through `records.ts`, `sequence.ts`, `templates.ts`; `web/shared` edit types, field lists and label. A shared case was added to `desktop/fixtures/edits.json`.
- `ProgramState` gained optional `shown_item_ids`, `starts`, `timers_held`, `sequential`, `active_since_ms`. New commands: `SetStarts`, `SetTimersHeld`, `SetSequential`, `ResetProgress`.

**Engine** (`core_engine/src/engine`)
- [auto.rs](desktop/crates/core_engine/src/engine/auto.rs): hold time per slide (own `advanceS`, else the section header's, else the old image `advance_ms`), advance on timer, item repeat, section repeat, video "seconds after it ends", scheduled starts, hold. [progress.rs](desktop/crates/core_engine/src/engine/progress.rs): shown list and `active_since_ms`.
- [navigation.rs](desktop/crates/core_engine/src/engine/navigation.rs): in one-button mode `NextItem` and `NextStep` act as `Next`, `PrevItem` and `PrevStep` as `Prev`, and going back lands on the last slide of the item before.
- Tests: [running.rs](desktop/crates/core_engine/src/engine/tests/running.rs) (9), plus the label/round-trip test in `protocol` and the shared fixture.

**App**
- `one_button` in `app-config.json`, `get_one_button` and `set_one_button` commands, applied to the engine at startup (like media autoplay).

**Control window**
- `service/timing.ts` (plan, estimates, pace, starts, parsing; tested) and `service/printOrder.ts` (tested).
- Rundown: planned start in each item's meta line (`~` when estimated, red when it starts before the item above ends), section start time, faded shown items, a "Left off" button on the last shown item when it is not the live one, a pace strip above the footer (`On time`, `4 min behind`, `Ends about 10:41, planned 10:35`), "Reset shown marks" and "Quick text" in the existing Schedule options menu, "Print or copy the order" in the Service actions menu. Files: `columns/rundown/RundownColumn.tsx`, `RundownItem.tsx`, `RundownGroup.tsx`, `useRunPlan.ts`, `status/PaceStrip.tsx`, `running.css`.
- Item editor: a Timing fieldset under the notes of every item kind and section (`screens/item-editor/TimingFields.tsx`).
- Slides bar: `Moves on in 8 s` with Hold, or `Timers held` with Resume (`columns/lyrics/AdvanceStatus.tsx`).
- A floating card one minute before a timed start with Start now and Cancel (`app/attention/StartCard.tsx`, `useStartArming.ts`).
- Quick text dialog (`modals/quick-text`), print dialog with preview (`modals/print-order`), Ctrl+K add after the live item, one-button switch in Settings, Controls.
- The browser sandbox (`demo/running.ts`) mirrors shown marks, hold, starts, one-button flag. It does not run the new timers.

## Decisions and assumptions

- **One `timing` object, not four item fields.** One undo step, one optional Convex object, and templates carry it so a Sunday template can hold the plan. Alternative: separate fields on the item (more places to wire, more churn).
- **A start time is minutes after local midnight of the service day.** Moving the service to another date keeps the plan, and the engine never needs a time zone. The control window turns it into an absolute time. Alternative: absolute milliseconds (breaks when the date changes).
- **The engine owns timers; the window only sends state.** `SetStarts` replaces the whole list, so cancelling is just not sending it again (the window remembers cancelled ones per service). A start more than a minute late is dropped, never fired. Alternative: a timer in React (dies with the window).
- **Hold stops everything timed** (advance and starts). Releasing it waits the full time again rather than jumping on at once. Alternative: pausing and resuming the remaining time (more state for little use).
- **Advance is per slide.** `advanceS` on an item moves slide to slide, then to the next item. On a section it is the default for items without their own. On a video or music it is the delay after the clip ends (0 moves on at once). `repeat` on an item restarts it; on a section it goes back to its first item instead of running into the next section. The old image "hold" keeps working and is overridden by `advanceS`. Alternative: only a global loop mode (OpenLP), which cannot loop one section.
- **Times only show once something is planned** (any planned length or start time), so services that do not use planning look exactly as before. Items without a length get an estimate (songs 25 s per slide between 2 and 7 minutes, text 1 minute, slides 20 s each, video its known length else 3 minutes, music none), marked `~`. Alternative: always show estimates (clutter for most churches).
- **Pace** is the larger of how late the live item went live and how far past its planned end it is now; within a minute counts as on time. Before the first planned time it says `Starts 9:00`. It shows only while the projection is shown. Alternative: compare the current time only (cannot tell ahead from on time).
- **`active_since_ms` comes from the engine**, not from React, so the pace survives a window reload.
- **Shown marks live in the engine** (`shown_item_ids`), so the phone remote can use them later. They are cleared when a service loads. "Left off" is the last shown item when it is not the live one. Marks are not saved across restarts.
- **One-button mode is an engine flag**, not extra key bindings, so keys, clickers, MIDI, Stream Deck, OSC and the phone all follow it. It is saved in `app-config.json`.
- **Items added on the fly stay in the service.** Quick text and Ctrl+K additions go in after the live item and can be removed or undone like any item; the engine only plays what is in the service. Alternative: temporary items outside the service (a second source of truth, lost from history and print). Outputs off means they go at the end instead.
- **Ctrl+K**: when the projection is shown and something is live, Enter adds after the live item and Shift+Enter adds it and shows it. Otherwise it appends at the end as before.
- **Printing** uses the system print dialog from a print-only copy of the sheet, and "Copy as text" for email. "Save as PDF" comes from the print dialog. No PDF library was added. Songs print their play order (`V1 C V2 C`) and each part once.
- Layout: no column or screen was changed. New places: Schedule options and Service actions menu entries, a Timing fieldset in the item editor, a thin pace strip and a countdown chip in existing bars, and a floating start card using the existing toast style.

## Not done and follow-ups

- Pause timers while Clear is on (Crater), audio-synced advance, timecode, "after this cue play cue X", recurring or weekday auto-load of a service, preload before a timed start.
- Time estimates do not learn from past services. Reporting how long each item really took would give better plans.
- The web library does not show or edit timing yet (it keeps and syncs the field). Deploy Convex before pushing a desktop with timing, or pushes of items with `timing` fail validation on the old schema.
- The phone remote does not show shown marks, pace or the start card. Shown marks are not saved across a restart or crash recovery.
- Quick text has no live-as-you-type, presets or on-screen seconds.
- Print has no page-break control for very long lyrics, chords or a PDF file.
- `cargo xwin check` could not run here (the Windows Rust target is not installed on this computer); no Windows-only code changed.

## How to test by hand on the church PC

1. Open a service, give three items a planned length (item editor, Timing) and the first a start time two minutes away. With the projection shown, a card appears a minute before, then the item goes on air by itself. Press Cancel on another to check it does not.
2. Put the service a few minutes late (cue the second item late) and watch the strip turn `behind`, with the projected end.
3. Section: set "Move on after" 5 s and Repeat on a section of announcement images. It loops without leaving the section. Press Hold in the Slides bar, nothing moves; Resume waits the full time again.
4. A video with "Move on after it ends" 2 s moves on 2 s after the last frame.
5. Settings, Controls, One-button mode. Press the clicker's Next through a text, a presentation and a song into the next item, then Previous back (lands on the last slide).
6. Cue the 4th item, jump back to the 2nd: the 4th shows `Left off`. Click it to return. Reset shown marks clears the fade.
7. Ctrl+K during the service: Enter adds after the live item; Shift+Enter shows it. Ctrl+T types and shows a line; check Undo removes it.
8. Service actions, Print or copy the order: toggle Times, Notes and Words, print (check the printer dialog opens on Windows and nothing but the sheet prints), copy and paste into a mail.

## Merge notes

- Base `main`. Every `ServiceItem { ... }` literal gained `timing: None`, so any branch that adds item fields or builds items will conflict there (about 20 places in tests).
- Likely conflicts: `protocol/src/program.rs`, `commands.rs`, `model/service.rs`, `model/edit/*`, `core_engine/src/engine/{mod,commands,selection,navigation}.rs`, `protocol/tests/typescript.rs` and `api/protocol.fixtures.ts` (regenerate with `UPDATE_PROTOCOL_FIXTURES=1 cargo test -p protocol --test typescript`), `desktop/fixtures/edits.json`, `api/useEngine.ts` (ProgramState), `api/models.ts`, `columns/rundown/*`, `ServiceMenu.tsx`, `App.tsx`, `Dialogs.tsx`, `useDialogs.ts`, `useShortcuts.ts`, `styles/index.css` (imports), `web/backend/convex/schema.ts`, `records.ts`, `templates.ts`, `ARCHITECTURE.md` (decision 17) and `ROADMAP.md`.
