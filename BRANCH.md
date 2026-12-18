# Group 28: Last

Status: done (five of the seven features built, two skipped on purpose).

## Goal

The low-priority leftovers, each small, optional and self-contained, with nothing heavy added for the church PC.

## Features covered

| Feature | Research | State |
| --- | --- | --- |
| Quiz | [games-quiz](research/features/games-quiz.md) | built (question and answer slides) |
| Draw lots, wheel, scoreboard | [games-quiz](research/features/games-quiz.md) | skipped |
| News feed (RSS and Atom) | [weather-rss-items](research/features/weather-rss-items.md) | built |
| Weather | [weather-rss-items](research/features/weather-rss-items.md) | built (now plus up to 5 days) |
| Drawing on the output | [drawing-annotation](research/features/drawing-annotation.md) | partial (pen, highlight, spotlight from the control window; no phone remote, no laser) |
| Lyric video export | [lyric-video-export](research/features/lyric-video-export.md) | skipped |
| DVD and CD | [dvd-cd](research/features/dvd-cd.md) | skipped |
| Cross references | [bible-study](research/features/bible-study.md) | built (optional import) |
| Strong's, interlinear, notes | [bible-study](research/features/bible-study.md) | skipped |
| Giving link | [giving-integration](research/features/giving-integration.md) | built (a slide with the link, no QR yet) |

## What was built

- **Widget item** (quiz, feed, weather, giving). `protocol/src/model/widget.rs` holds the model and turns a widget into text steps. `ItemContent::Widget { widget }` is the only new item kind. `persistence/src/repo/resolve.rs` resolves it to a text item, so the fitter, rundown, confidence screen and remote need no changes.
- **Background fetching.** `app/src/widgets/`: `plan.rs` decides what is due (feeds 15 minutes, weather 30, retry after 2), `rss.rs` and `weather.rs` parse, `fetch.rs` does the HTTP (10 s timeout, 512 KB cap), `mod.rs` runs the loop every 20 s. Results go to `app_meta` through `persistence/src/repo/widgets.rs`.
- **Widget editor.** `screens/item-editor/kinds/WidgetEditor.tsx` and `QuizQuestions.tsx`; the add menu has one button, "Quiz, news, weather, giving", in the existing foot of the mini library. `service/widgets.ts` mirrors the slide text for the browser sandbox.
- **Convex and web.** `widget` is an additive item kind in `schema.ts` and `records.ts`; the web service page lists it read-only ("edited in PALTO").
- **Drawing.** `protocol/src/drawing.rs` (`Drawing`, `Stroke`, `EngineCommand::SetDrawing`, `ProgramState.drawing`), cleared by the engine when the item or step changes. `render_engine/src/main_scene/drawing.rs` draws it with the existing `ShapeRenderer` (anti-aliased strokes, spotlight as a huge ring). `app/src/output/scene/drawing.rs` maps the state to the scene. UI: a "Draw" key in the Projection bar and a pad popover in `columns/outputs/draw/`.
- **Cross references.** `bible/src/crossrefs.rs` imports the openbible.info list, keeps the 12 best-voted links per verse, stores them gzipped next to the imported Bibles. `app/src/library/crossrefs.rs` serves them; `modals/bible/CrossRefs.tsx` shows them under the slides in the Bible dialog; `screens/settings/CrossReferenceSettings.tsx` imports and removes the list.

## Decisions and assumptions

- **One item kind for four things.** Quiz, feed, weather and giving all become text slides, so every existing screen works. Alternative: four kinds, rejected as four times the Convex, editor and rundown work.
- **Network never blocks.** Resolving reads only the cache. The fetch task never touches the engine except `RefreshService`, and it holds that refresh back while the widget's item is on air, so on-air text never changes by itself (it updates when you move on and back). A failed fetch keeps the last value and retries after 2 minutes; nothing is fetched unless a loaded service has an online widget. Alternative: fetch at resolve time, rejected because it blocks the engine.
- **Cache in `app_meta`.** No schema bump, so no migration conflict with other groups. Not synced, not in the service, so a widget never carries stale text between computers.
- **Open-Meteo for weather.** Free, no key, one geocoding call (cached per place) and one forecast call. Alternative: the user types latitude and longitude, rejected as unfriendly.
- **Quiz is slides, not a game.** Each question is a slide, each answer a slide after it; Next steps through. The stage timer already counts the time. No scoreboard: scores need audience input, which is the phones group.
- **Drawing is bounded and throttled.** At most 48 strokes of 400 points, sent at most every 90 ms while drawing and once on release, never per frame. The pad shows the slide text, not a live picture, because the native preview sits under the dialog layer (the same reason the screen popover covers it). Marks clear with the slide, and Clear drawing or Undo remove them sooner. Only the projection shows them; the confidence screen does not.
- **Cross references are imported, not bundled.** The list is 340,000 lines under CC BY; importing keeps the installer small and the licence the user's choice. Only the top 12 per verse load, lazily, about 5 MB while the Bible dialog is used.
- **Giving is a link slide.** A QR code needs the element model (group 4); a plain large link works on any screen now.

## Not done and follow-ups

- **Lyric video export (skipped).** It needs timed lyrics and attached audio (group 5) to be worth having, a headless GPU render of the main scene, and an H.264 encoder that the lean FFmpeg 9 build used here does not include. A silent slideshow video is not what the research products offer. Revisit after group 5 and 2 (off-screen outputs).
- **DVD and CD (skipped).** Needs libdvdnav and libdvdread (or a bundled player) and CSS decryption, a licence and size burden on a PC that should stay light, and DVD menus cannot be driven by the shared decoder. Rip the disc and import the file; audio CDs likewise.
- **Strong's, interlinear, notes (skipped).** They need a tagged Bible (Strong's numbers per word) and a 14,000-entry lexicon, with licence and size to match, plus a new dialog. Cross references were the cheap, valuable part.
- **Draw lots, wheel, scoreboard (skipped).** Need random state and animation in the engine; low value next to the quiz.
- **Drawing from phones and a laser pointer.** Wire shape is ready (`SetDrawing`); the remote needs a role and approval first (group 24).
- **QR code on the giving slide** once group 4 lands.
- Weather and feeds only refresh while PALTO runs with the service loaded; a feed with a login or non-UTF-8 text may show badly.

## How to test by hand on the church PC

1. Add item, "Quiz, news, weather, giving": make a two-question quiz, cue it, press Next through question and answer slides.
2. Add a news feed with a real RSS address and a weather item for your town. Within a minute the slides fill (the first shows "Waiting for the first update"). Unplug the network, restart: the last values still show.
3. Cue a feed, wait 20 minutes: the text on air must not change; move to the next item and back, it has updated.
4. Open Draw in the Projection bar: pen and highlight on the pad, the marks appear on the output; spotlight dims everything but a circle; change slide and the marks go; Undo and Clear drawing work; check frame rate stays smooth.
5. Settings, Bible: import `cross_references.txt` from openbible.info; open the Bible dialog, pick John 3:16: links appear under the slides, a click picks the verse.
6. Giving item: heading, link and note on one slide.

## Merge notes

- Base: `main` (v0.5.0). No dependency other than `quick-xml` added to `app` (already in the lock file).
- Likely conflicts: `protocol/src/model/service.rs` and `edit` code (other new item kinds), `persistence/src/repo/resolve.rs` and `history.rs` (match arms), `protocol/src/commands.rs` and `program.rs` (new command and field), `core_engine/src/engine/{commands,selection,coalesce}.rs`, `render_engine/src/scene/mod.rs` and `main_scene/renderer.rs` (new field and call), `app/src/commands/mod.rs` and `startup/mod.rs` (registration), `ARCHITECTURE.md` line 17, `ROADMAP.md`, frontend `ui/Icons.tsx`, `styles/index.css`, `ProjectionPanel.tsx`, `MiniLibrary.tsx`, `ItemEditorScreen.tsx`, `BibleSettings.tsx`, `web/backend/convex/schema.ts`.
