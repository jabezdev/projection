# Group 20: Styling and motion

Status: done. Branch `group-20-styling`, base `main`.

## Goal

Extend what PALTO already has (Looks, Themes, cue effects, SDF outline, shadow and glow, cut, fade and slide) with text bands, a gradient fill, font upload, more transitions, kinetic text and a reduce-motion switch. Nothing existing was rearranged or restyled.

## Features covered

| Feature | Research | Status |
| --- | --- | --- |
| Text bands behind lines | [text-bands](research/features/text-bands.md) | built (fit each line, widest line, full width) |
| Gradient fill, extra text effects | [text-effects](research/features/text-effects.md) | partial: gradient fill built; reflection, pattern fills, 3D tilt, per-word colour skipped |
| Font upload | [fonts](research/features/fonts.md) | built on this computer; sync to the team and a missing-font dialog skipped |
| More transitions | [transitions](research/features/transitions.md) | built: wipe, fade through black, zoom, drift (next to cut, fade, slide) |
| Kinetic text | [kinetic-typography](research/features/kinetic-typography.md) | partial: five entrance animations on lyrics built; exit animations, tickers, lyric scrolling and word highlighting skipped |
| Reduce motion | [reduce-motion](research/features/reduce-motion.md) | built |
| Themes | [themes](research/features/themes.md) | no new work: Looks and emphasis Themes already cover it, and every new setting above is a Look key |

## What was built

- **Settings and Looks**: `protocol::output_config` gains `bandMode`, `bandColor`, `bandOpacity`, `bandPadding`, `textGradient`, `gradientColor`, `textIn`, `textInMs` (all Look keys, 41 in total in `LOOK_KEYS` and `looks.ts`), new `transitionKind` values, and the global `reduceMotion` (not a Look key). All are optional with defaults, so existing settings files and Convex looks load unchanged.
- **Bands**: `text/layout.rs` records a `LineBox` per visible line; `main_scene/bands.rs` turns them into rectangles; `renderer.rs` draws them under the text and they follow the transition. HTML previews approximate bands in `song/bandStyle.ts`.
- **Transitions**: `render_engine/src/scene/layer_look.rs` (`Transition::look`) gives each layer an offset, scale, opacity and clip. Lyrics (`main_scene/renderer.rs`) and backgrounds (`main_scene/media_stage.rs`) both use it. `DrawList::text_placed` and `Placement` carry scale for text.
- **Kinetic text**: `paint/reveal.rs` (`Reveal`) gives each glyph an alpha and a lift; `PlacedGlyph.word` and `TextLayout.words` come from `text/layout.rs`; `paint/batching.rs` applies it to the fill and to shadow, glow and outline. `main_scene/lyrics.rs` keeps when each slide appeared, and `activity` keeps redrawing until the animation ends.
- **Gradient fill**: one extra shader path (`GRADIENT_MASK` in `paint/paint.wgsl`), a colour at the top and bottom of each glyph from its place in the block. No extra pass.
- **Font upload**: `text/uploads.rs` (`Fonts::add_font`, `remove_family`, `families`, `set_upload_dir`), `app/src/library/fonts.rs` (copy, list, remove into `<data>/fonts/`), `app/src/commands/fonts.rs` (`list_fonts`, `upload_font`, `remove_font`, `read_font`). Frontend: `output/useFonts.ts`, `output/FontOptions.tsx`, `screens/settings/output/FontUploads.tsx` (a "Fonts" fieldset in Settings, Projection, Base text style). Uploaded fonts are also registered in the control window with `FontFace` so HTML previews use them.
- **Reduce motion**: `app/src/output/scene/style.rs` and `projection.rs` apply it when scenes are built. The control window gets `data-reduce-motion` on the root and a CSS rule next to the existing `prefers-reduced-motion` one.
- **Settings UI**: bands, gradient, transition and text animation sit in the existing Look editor (`LookFields.tsx`), the Projection tab, and (bands only) the Bible look editor. Reduce motion is in the Transition fieldset.

## Decisions and assumptions

- **Reduce motion is applied at scene build time, not in the renderer.** Why: one place, and tests are plain Rust. Alternative: a flag on `MainScene` read by the renderer. It makes every transition a cut, backgrounds still, cue effects off, text animation off, the confidence fade 0 ms and the control window static. Emphasis Themes that are animated by design still play their own animation (the operator fires them on purpose).
- **Reduce motion is global, not a Look key.** Why: a person's need does not change per song.
- **New transitions are drawn from one `look()` function** with fixed amounts: drift moves 6 % of the area, zoom scales 10 %, fade through black is dark exactly halfway. Why: simple, same on text and backgrounds, easy to test. Alternative: per-transition settings sliders (more choices for an operator who wants none).
- **Wipe clips the outgoing layer to the part not yet covered** so old and new words never overlap.
- **Text animation replaces the crossfade for the incoming slide when the transition is Fade** (otherwise words would fade twice). With other transitions it stacks on them.
- **Text animation covers the song or Bible text and its parallel column, not the small caption line**, and runs once when a slide appears. Off by default.
- **Gradient is vertical only, two colours, across the whole text block.** Why: one shader branch, no extra pass, keeps the 1050 Ti light. Alternative: angle dial and many stops.
- **Bands add no vertical padding** so lines touch like a stripe; padding is horizontal, as a percentage of the font size.
- **Fonts are copied into `<data>/fonts/` and loaded by every `Fonts::load()`** through `set_upload_dir`, so the fitter, previews and projection agree. Files over 40 MB or without a readable family are refused with a reason. Only `.ttf`, `.otf`, `.ttc` and `.otc`; web fonts (`.woff`) are not read.
- **The font box lists system, uploaded and bundled families** (the icon font is hidden), as a plain datalist, so typing still works.

## Not done and follow-ups

- Fonts do not sync to the team or to another computer, and a song that names a missing font silently uses the fallback; a missing-font warning and syncing fonts by hash (like media) are the follow-up.
- Exit animations, tickers, lyric scrolling and word-by-word karaoke highlighting (the rest of kinetic-typography.md).
- Text effects not built: reflection, pattern or video fills, 3D tilt, per-word colours, small caps.
- Per-transition settings (amount, softness of the wipe edge) and the transitions on the confidence screen.
- HTML thumbnails (Look cards) approximate bands and gradient, and show the finished text with no animation; the native preview in Settings is exact. The gradient thumbnail drops the shadow.
- Reduce motion does not read the Windows "Show animations" setting for the outputs; the control window does through `prefers-reduced-motion`.
- Nothing was run on a real church PC or projector. Only wgpu captures on the dev machine's adapter.

## How to test by hand on the church PC

1. Settings, Projection, Base text style: set Text band to "Fit each line", then "Widest line", then "Full width" over a busy background; the band must match the projection preview.
2. Set Transition to each of Wipe, Fade through black, Zoom and Drift, click through slides and a background change; check no flicker or tearing at 1080p.
3. Set Text animation to each choice with 700 ms; step slides quickly (clicker) and confirm the new slide never stays half drawn and the CPU and GPU stay calm.
4. Turn on "Fade to a second color" with a bright top and dark bottom colour and check it reads from the back of the room.
5. Fonts: Add font file with a licensed `.ttf`, pick it in the Font family box, confirm the projection, the preview and a Look card all use it; remove it and confirm the fallback; restart and confirm it is still there.
6. Reduce motion: switch it on and confirm every slide change is a cut, shader backgrounds hold still, and the control window stops animating.

## Merge notes

- Base `main` at `874aa06`. Windows check passes with `cargo xwin check --target x86_64-pc-windows-msvc -p app` (needs an empty `desktop/crates/app/windows/ffmpeg/` folder, which is gitignored).
- Likely conflicts: `protocol/src/output_config/mod.rs` and `protocol/src/model/look.rs` (other groups adding fields or Look keys), `api/protocol.fixtures.ts`, `output/outputState.ts`, `output/looks.ts`, `screens/looks/LookFields.tsx`, `screens/settings/output/ProjectionTab.tsx`, `main_scene/renderer.rs` and `paint/batching.rs` (output model group), `commands/mod.rs`, `startup/mod.rs`, and the last lines of `ROADMAP.md` and `ARCHITECTURE.md`. Keep every side's fields; the `LOOK_KEYS` array length and its twin in `looks.ts` must list the union.
