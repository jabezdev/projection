# Realtime motion graphics: After Effects-style text inside PALTO

Goal: animate text and apply effects live on outputs, so nobody renders alpha MP4s in After Effects and triggers them.

## Where we stand (bea560f)

- Outputs are native wgpu 30 surfaces, one thread each, using Fifo vsync. The redraw loop is event-driven. `Activity.redraw` keeps it ticking. Files: `render_engine/src/output/presenter.rs`, `scene.rs`.
- Text is shaped by cosmic-text 0.19. Each glyph is rasterized into an SDF R8 atlas (`text/sdf.rs`), and the result is a `TextLayout` of `PlacedGlyph`s.
- Shadow, glow and outline are extra SDF instances drawn at wider distance bands (`paint/batching.rs:78`). They are not true blur, and their spread is capped at 96.
- `DrawList` is a flat list rendered by a single `paint.wgsl` pipeline. Each instance already carries translate and rotation.
- What's missing:
  - offscreen targets
  - multi-pass rendering
  - blend modes
  - masks
  - a timeline
- Animation is limited to `Fade`, the `Cut/Fade/Slide` transitions and five easing curves (`render_engine/src/scene.rs`).
- Styling is global per output (`protocol/src/output_config.rs`). Nothing is set per slide or per theme.

## Decision: our own small engine on wgpu, with no Lottie, Skia or Rive runtime

| Option | Verdict |
|---|---|
| vello / vello_hybrid | Compute-heavy for the 2200G iGPU, still pre-1.0, and has no glow or blur |
| velato (Lottie on vello) | No text layers and almost no effects |
| skia-safe + skottie | Best Lottie fidelity, including text animators. It is a large dependency, brings a second GPU API and needs wgpu interop. Keep it in mind for import only |
| rlottie, Rive | rlottie runs on the CPU and is barely maintained. Rive needs its own editor and has no wgpu path |
| **cosmic-text + SDF instancing + post passes** | **Fits what we already have, costs scale with glyph count, and it runs on an iGPU** |

## Model (copied from AE and Lottie `t.a`, kept small)

- **Motion template**: size, fps and layers, plus named fields (`line`, `name`, `title`, `ref`, `verse`). It has three regions: `in`, `hold` (open-ended until the operator triggers out) and `out`. An optional `update` region runs when a field's data changes, for example on the next lyric line.
- **Layer**: text, shape, solid, image or video. Each layer has in/out points, a parent, and a transform (anchor, position, scale, rotation, opacity, skew). Every property is either static or a list of keyframes.
- **Keyframe**: time and value, plus easing that is a cubic bezier pair or hold. We write the solver ourselves, in about 30 lines next to the existing one.
- **Text animator**: a range selector and a property set.
  - The selector has a basis (char, char without spaces, word or line), a start, end and offset, a shape (square, ramp, triangle or round), ease high and low, an amount, smoothness and a random seed.
  - The properties are position, scale, rotation, opacity, fill, stroke, tracking and blur.
  - A layer can stack several animators, which Lottie players don't support.
- **Effects stack** per layer: glow, gaussian blur, drop shadow, stroke, gradient fill, tint, track matte and mask.

## Render plan, in three slices

1. **Per-glyph animators.** Add a `MotionText` draw item that takes the `PlacedGlyph`s plus a per-glyph state (offset, scale, rotation, alpha, color, blur) evaluated on the CPU each frame. Add scale to the `Instance` transform. SDF bands handle stroke, cheap glow and shadow. Drive redraws with `Activity.redraw` while a template is animating. This covers about 70% of presets.
2. **Offscreen compositor.** Insert it between `DrawList` and `Painter`.
   - Render each effected layer to a pooled texture.
   - Run a dual-Kawase blur at half or quarter resolution, used for glow, blur-in and soft shadow.
   - Composite with blend modes. Use the alpha texture for mattes and lyon-tessellated paths for masks.
   - Motion blur takes 4 to 8 subframe samples per glyph.
   - The same texture feeds `capture.rs` and a future NDI output.
3. **Template plumbing.**
   - Add a `MotionTemplate` to `protocol`, attachable per output or per item.
   - Add a `MainScene.motion` stage next to `Lyrics` (`main_scene/`).
   - Give the engine the commands `play`, `next`, `out` and `update(fields)`.
   - The phone remote and the operator UI fire the same commands.

## Editor (frontend)

- Start with presets: duration, stagger, easing, direction and amount, with a live preview through the existing offscreen `preview.rs`.
- Add a timeline later: layers on the left, a keyframe dope sheet, the bezier graph editor, and the animator selector drawn over the text.

## Starting presets

1. Cut
2. Fade
3. Slide-up and fade
4. Slide-side and fade
5. Scale pop with overshoot
6. Blur-in
7. Typewriter
8. Per-character fade-up
9. Random character fade
10. Tracking-in
11. Per-word fade-up
12. Per-word mask rise
13. Per-word scale-in
14. Line stagger
15. Current-line highlight
16. Underline or bar wipe
17. Karaoke fill
18. Glow pulse loop
19. Crossfade update
20. Ticker

## Interop (later)

- Import Lottie text and shape layers through our own JSON parser, mapped onto this model.
- Treat OGraf or CasparCG HTML templates as a possible export target.

## Open questions

- Per output, per item or per theme? Where should a template attach first?
- Do we ship a presets-only first release, or build the timeline editor from the start?
- Does slice 2 (true blur, masks) belong in the first release, or should slice 1 ship alone?
