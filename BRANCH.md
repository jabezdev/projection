# Group 4: Elements (branch `group-04-elements`)

Status: done. Base: `main` at 874aa06 (v0.5.0).

## Goal

One layout of placed text, image and field boxes, shared by slide designs, lower thirds and the stage screen, with dynamic text, QR codes, builds and per-slide style overrides.

## Features covered

- [Slide editor](research/features/slide-editor.md): built. A canvas editor (drag, resize, snap, nudge keys, undo, layers list with hide/lock/order, duplicate) for text, field, image, QR and shape boxes. No guides, shape masks, Bezier paths or drawing tools.
- [Slide templates](research/features/slide-templates.md): partial. Starter layouts (plain text, title, announcement with QR, quote, two columns) are copied into a slide; "field" boxes are the fillable parts and the slide's text fills the main one. No community templates, no remembered church details, no field form separate from the layout.
- [Dynamic text](research/features/dynamic-text.md): built. `{key|fallback}` tokens (date, time, service, item, song, credits, slide, next slide, message) and per-layout variables; works in layouts and in every graphic's cue fields. No conditions, no file or web data, no global variables.
- [QR codes](research/features/qr-codes.md): built as a layout element (any link or text). No Wi-Fi, contact or SMS presets; the link is fixed text (tokens are not expanded in it).
- [Builds and animations](research/features/builds-animations.md): partial. Per element: fade, rise, drop, from either side, zoom and line by line, with a start time and length, replayed whenever a slide is shown. One shared fade out. No click-by-click reveals, no exit or emphasis builds, no keyframe editing.
- [Lower thirds](research/features/lower-thirds.md): built. "New lower third" in the Themes window starts from three designs or empty; they are ordinary themes, so they fire as song graphics. Names and roles are field boxes. No stream-only output (group 2), no name list or favourites.
- [Stage layout editor](research/features/stage-layout-editor.md): partial. Stage layouts are designed in the same editor (Settings, Confidence screen, "Stage layout") and replace the confidence screen when chosen; two starters. No timers or count-up (group 13), no per-layout password or phone delivery, no chords.
- [Style cascade](research/features/style-cascade.md): built for layouts. Operator's output style, then layout, then element, then one slide of an item, each level shown in the inspector with where a value comes from. Lyrics keep the existing song/Bible look cascade untouched.

## What was built

- Model: `protocol::model::layout` (`Layout`, `Element`, `Build`, tokens, `program_vars`, starters, `compile`). Coordinates are integer per-mille of the canvas so the model stays `Eq`.
- Compile: a layout becomes a `motion::MotionTemplate` (fields, text layers, box layers, shapes, image and QR layers, builds as keyframes and a line animator). Text layers gained a vertical anchor (`TextVertical`), image layers a size and fit, fields a `fixed` flag.
- Drawing: `render_engine` draws image layers and QR codes in motion scenes (`qr.rs`, `main_scene/motion/draw.rs`); the confidence screen can draw a stage layout (`ConfidenceScene.layout`).
- Engine and storage: `Theme.layout` (the engine recompiles its motion on save); `ItemContent::Text.layout` and `SessionItem.layout` (a text item can carry its own slide design); `ProgramState.slide_started_ms` so builds replay on each slide; `OutputConfig.stageLayout`.
- Scene building (`app/src/output/scene/elements.rs`): expands tokens, picks the slide layout, builds the stage layout; the scene feed re-checks every 15 s only while a stage layout is up, so the clock moves.
- Sync: the Convex text item accepts an optional `layout`; `web` test added.
- UI: `screens/layout-editor/` (editor, starter picker, inspectors), `layout/` (pure operations with tests), a "Design this slide" row in the text item editor, "New lower third" in the Themes window, a "Stage layout" box in Settings.

## Decisions and assumptions

- Layouts compile to motion templates instead of getting a second renderer. Why: previews, timing, out animations, effects and the GPU path already exist and are tested. Not taken: a bespoke element renderer.
- Positions are per-mille integers, style values are the existing Look keys (strings). Why: keeps `Eq`, reuses `OutputConfig::with_changes` as the cascade, and lets a layout follow the operator's font and colours. Not taken: floats and a new style struct.
- A slide design lives inside `ItemContent::Text` as an optional field. Why: it syncs, undoes and diffs as part of `content` with no new item kind, field op or Convex table. Not taken: a new item kind or `ServiceItem.layout`.
- Slides copy their layout from a starter; nothing links back (matches decision 10). Not taken: live-linked templates.
- A slide's step text fills the field named `text`, else the first field. Boxes without a field keep their own text.
- Stage layouts and lower thirds are stored as themes (`Theme.layout.kind`); stage layouts are hidden from the Themes window and the graphic picker and managed in Settings. Starters are not seeded into the database, so deleting one never brings it back.
- Unknown `{tokens}` and stray braces stay as typed so a typo is visible; a known token with no value becomes its fallback or nothing.
- Slides replay their builds only when the slide changes (stamped by the engine), and are hidden by Clear, Black and Logo like lyrics.
- The stage layout replaces the whole confidence screen (including its lyric scroll and tape) instead of mixing with it. Not taken: layering boxes over the lyric scroll.
- `ServiceItem` is unchanged; `SessionItem` gained an optional `layout`, so about 30 test literals changed.

## Not done and follow-ups

- Images store a file path, so they are device-bound and not matched across computers; use library media ids once group 17 lands.
- No text fitting inside a box (text can overflow); `caps` is ignored by elements; images and QR codes do not rotate; text rotates about its anchor point.
- QR data is fixed text; no style (colours, logo) for the code.
- Clocks and timers on stage: only `{time}`, refreshed every 15 s. Timers, count-up, per-device layouts and stage on phones belong to group 13.
- Per-slide styling is layout-wide; there is no per-element per-slide override in the UI (the model stores whole-layout overrides per slide).
- Global variables (church name, website) are not stored; variables belong to one layout.
- Slides cut between layouts (builds play in); there is no crossfade between two slide layouts.
- The web library shows the slide text but cannot design layouts; Convex keeps `layout` as untyped JSON.
- Clip-style stream lower thirds and alpha output wait for group 2.

## Checks

`bun run check` parts (ui, rust clippy with `-D warnings` including `obs`, web, mockup) and `cargo test --workspace` pass. `cargo xwin check` was not run: this machine has no `rustup`, so the Windows target is missing; no Windows-only code was touched. `media_engine`'s `standalone_audio_plays_on_the_audio_clock_and_ends` failed once under load and passed on the rerun (timing, unrelated).

## How to test by hand on the church PC

1. Themes window, New lower third, pick "Name bar", change the name and role boxes, Save. Add a graphic to a song, pick the theme, fire it: the bar slides in and out.
2. Edit a text item, "Design this slide…", pick "Announcement with QR code", set the link to the church site, Save and add it to the service. Cue it: boxes build in; scan the QR code from a phone across the room.
3. Type `{service.title}` or `{song.title}` into a text box and a graphic's field: the live values appear.
4. Settings, Confidence screen, Stage layout, New stage layout, "Words and next". Cue slides and watch the 720p screen: current slide, next slide, clock.
5. Clear, Black and Logo hide a designed slide; changing slide replays its builds.

## Merge notes

Base `main`. Likely conflicts with other groups: `protocol/src/model/service.rs` (`ItemContent::Text`), `protocol/src/library.rs` (`SessionItem`), `protocol/src/program.rs`, `protocol/src/output_config/mod.rs` (group 1, `stageLayout`), `render_engine/src/scene/confidence.rs`, `render_engine/src/output/renderer.rs`, `render_engine/src/confidence/*`, `app/src/output/scene/{projection,feed,confidence,mod}.rs` (groups 1, 13, 20), `motion/src/model/layer.rs`, `web/backend/convex/schema.ts`, and the frontend files `app/dialogs/Dialogs.tsx`, `screens/item-editor/ItemEditorScreen.tsx`, `screens/themes/*`, `screens/settings/output/ConfidenceTab.tsx`. Every `SessionItem { .. }` literal in tests needs `layout: None`.
