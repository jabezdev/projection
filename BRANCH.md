# Group 1: Output model (`group-01-output-model`)

Status: done (checks green; behaviour proven by unit tests only, never run on a real display)

## Goal

Replace PALTO's fixed two-output model (Projection + Confidence) with a flexible multi-output model supporting up to 8 native wgpu outputs, each with its own role, size, aspect, geometry, look override, layer visibility, line limit, safe inset, mirror, mask, video-wall tile, cursor visibility, test patterns, hotplug recovery, single-monitor safety, and live preview/multiview. Add lower-third and overlay layers to the engine and fit slides per output at each output's real size and aspect instead of once at 16:9.

## Features covered

- [Multiple outputs](research/features/multiple-outputs.md): **built** — up to 8 configurable native outputs (`Audience`, `Stage`, `LowerThird`) with permanent `projection` and `confidence` built in, dynamic add/update/remove without restart.
- [Per-output looks and content](research/features/output-looks.md): **built** — per-output Look override (from `OutputConfig.looks` or follow default/song/bible look) and per-output layer visibility (`background`, `words`, `graphics`, `lowerThird`, `overlays`).
- [Output layers](research/features/output-layers.md): **built** — `lower_third` (F7) and `overlays` (F9) layers added alongside `background`, `slide`, `graphics`, `audio`, and `messages` in protocol, `core_engine`, scene builder, and operator `LayerControls`.
- [Aspect ratios and resolutions](research/features/aspect-resolution.md): **built** — per-output aspect ratio (`16:9`, `16:10`, `4:3`, `21:9`, `32:9`, `9:16`, or fill) and resolution presets; slides fit at each output's actual aspect/size.
- [Lines per slide / reflow](research/features/lines-per-slide.md): **built** — per-output `maxLines` (`0` = auto fit, `1`–`8` = balanced line cap with wrap-line measurement), primary service fitting tracks Projection's actual size/look/maxLines, and secondary outputs with stricter `maxLines` expose sub-slide stepping (`output_sub_step`).
- [Custom output geometry](research/features/output-geometry.md): **built** — exact pixel `(x, y, width, height)` override per output in screen settings, plus per-output safe overscan `inset` (%) and horizontal `mirror`.
- [Windowed output](research/features/windowed-output.md): **built** — windowed mode with preset sizes, optional window title bar (`decorations`) and taskbar entry for OBS/Zoom capture or rehearsal; closing a windowed output hides it cleanly.
- [Single-monitor mode](research/features/single-monitor-mode.md): **built** — when an output targets the operator monitor or only one display is connected, fullscreen automatically falls back to a movable 960x540 window with title bar so it never covers the control window, with an explicit opt-in checkbox to allow fullscreen there.
- [Display unplug/replug handling](research/features/display-hotplug.md): **built** — background hotplug watcher detects topology changes, pauses live outputs whose display disappeared instead of jumping onto the operator screen, notifies the operator, and restores them automatically when the saved display returns (matched by EDID device path / name / bounds); newly attached unrelated displays never hijack live outputs.
- [Identify screens and test patterns](research/features/identify-test-patterns.md): **built** — 4-second Identify overlay (number, name, resolution) across all outputs plus per-output test patterns (`Color bars`, `Alignment grid`, `Safe areas`, `White field`) rendered natively in `render_engine`.
- [Hide mouse cursor](research/features/hide-cursor.md): **built** — per-output `hideCursor` (defaults on), applied on window creation and placement.
- [Output previews / multiview](research/features/output-preview-multiview.md): **built** — dynamic still JPEG previews and live GPU monitors for every output ID, plus an "All outputs" Multiview modal accessible from the Projection bar.
- [Output masks](research/features/output-masks.md): **built** — per-output GPU post-process mask shapes (`Rounded`, `Ellipse`, `Arch`) with smooth feather and independent top/right/bottom/left edge crops, shown identically on physical outputs, live monitors, and previews.
- [Video walls and edge blending](research/features/video-wall-blending.md): **built** — per-output wall grid (`columns`, `rows`, `column`, `row`) cropping its slice of the shared canvas with cosine-ramped, gamma-corrected software edge blending along interior shared edges.

## What was built

- **Protocol (`desktop/crates/protocol`)**:
  - `src/outputs/mod.rs`, `src/outputs/validate.rs`, `src/outputs/tests.rs`: `OutputsConfig`, `OutputDef`, `OutputKind`, `OutputLayers`, `OutputMask`, `MaskShape`, `OutputWall`, `OutputGeometry`, `TestPattern`, repair and validation.
  - `src/program.rs`, `src/commands.rs`, `src/input.rs`: `Layer::LowerThird`, `Layer::Overlays`, `Cleared` additions (optional/defaulted), `ProgramState.output_sub_step`, `EngineCommand::StepSubSlide`, `InputAction::ClearLowerThird` (F7) and `InputAction::ClearOverlays` (F9) with version 4 binding upgrade.
  - `tests/typescript.rs`: updated wire fixtures including `outputsConfig` and the new layer commands.
- **Core engine (`desktop/crates/core_engine`)**:
  - `src/engine/layers.rs`, `src/engine/commands.rs`, `src/engine/selection.rs`, `src/engine/tests/layers.rs`: 5-layer visual clear/black preset logic, navigation un-clearing for `lower_third`, sub-slide stepping and automatic reset on slide/item change.
- **Render engine (`desktop/crates/render_engine`)**:
  - `src/engine/{mod,windows,scenes}.rs`, `src/output/{mod,worker,presenter}.rs`, `src/monitor/{mod,surface_monitor}.rs`, `src/preview.rs`: generalized from 2 fixed roles to dynamic string output IDs with runtime `add_output` / `remove_output`, per-output `OutputTransform`, and `OverlayPattern`.
  - `src/scene/transform.rs`, `src/monitor/monitor.wgsl`, `src/monitor/scaler.rs`: single-pass GPU post-processing for overscan inset, horizontal mirror, shape/edge masks, and video-wall tile cropping + edge-blend ramp (bypassed with zero overhead when identity).
  - `src/patterns.rs`: native GPU DrawList test patterns (`ColorBars`, `Grid`, `SafeArea`, `White`, `Identify`).
  - `src/main_scene/fit.rs`: `split_to_fit_with_lines` balancing explicit and wrapped line counts at arbitrary output dimensions.
- **Desktop backend (`desktop/crates/app/src`)**:
  - `output/outputs_store.rs`: `outputs.json` persistence, dynamic Tauri window creation/destruction, `get_outputs` / `add_output` / `update_output` / `remove_output` / `set_output_pattern` / `identify_outputs`.
  - `output/displays/{mod,matching,placement,hotplug,commands,tests}.rs`: custom pixel geometry, windowed decorations, single-monitor window fallback, cursor hiding, debounced hotplug suspend/restore watcher, generalized display commands.
  - `library/fit.rs`, `output/scene/{projection,confidence,media_plan,feed,tests}.rs`: per-output fitting, per-output look and layer filtering, multi-output `SceneFeed` and combined `MediaPlan`.
- **Desktop UI (`desktop/crates/app/frontend/src`)**:
  - `output/outputs.ts`: output model types and `useOutputsConfig` hook.
  - `screens/settings/output/{OutputsTab.tsx,outputs-tab.css}` and `screens/settings/SettingsScreen.tsx`: new **Outputs** settings tab for adding/removing outputs and editing look, layers, max lines, cursor, inset, mirror, masks, video wall, and test patterns with live preview.
  - `modals/multiview/{MultiviewModal.tsx,multiview.css}`: "All outputs" multiview grid dialog through `ui/modal/Modal`, opened from the existing Projection bar.
  - `columns/outputs/screens/{ScreenSwitch,ScreenSettings,useScreens,screens.css}`: custom pixel geometry inputs, window frame toggle, single-monitor fallback notice + override, test patterns, Identify button, and live `output:displays-changed` sync.
  - `columns/outputs/{LayerControls,ProjectionPanel,OutputsColumn,presets,outputs.css}`: `Lower 3rd` and `Overlays` keys in the existing layer strip, compact `All` multiview button and conditional sub-slide stepper in the Projection header.
  - `demo/{types,layers,engine,commands}.ts`: browser sandbox support for multiple outputs and new layers.

## Decisions and assumptions

- **Permanent Projection & Confidence plus up to 6 extra free outputs (8 total)**: Keeps the out-of-the-box church setup zero-config and prevents volunteers from accidentally deleting the main screen, while covering side screens, foyer displays, lower-third feeds, and multi-projector walls (matching ProPresenter/Proclaim's 8-output ceiling without adding GPU memory pressure on a GTX 1050 Ti). Alternative not taken: completely free 0-based output list (easy for a volunteer to delete Projection and get confused) or fixed 3–4 roles (too rigid for video walls and extra feeds).
- **Single-pass GPU post-process in `Scaler` (zero-overhead identity bypass)**: Masks, video-wall blending, horizontal mirror, and overscan inset share one WGSL pass that runs only when an output actually enables them (or scales for a monitor/preview). Keeps idle/normal church rendering at zero extra GPU cost. Alternative not taken: separate mask/blend render passes per frame (unnecessary bandwidth on a GTX 1050 Ti).
- **Per-output slide fitting without altering `Next`/`Prev` navigation semantics**: `Fitter::apply` fits `LiveService` against Projection's real size/aspect/look/maxLines instead of hardcoded 1920x1080, while secondary outputs (such as a 2-line Lower Third) fit independently in `SceneFeed` and expose explicit sub-slide stepping (`output_sub_step`). Alternative not taken: making `Next` silently hold Projection while stepping lower-third sub-pages (confusing for a volunteer operator watching the main room).
- **Automatic window fallback on single-monitor setups**: Opening fullscreen on the operator's own monitor defaults to a 960x540 movable window with a title bar and clear status note, with an explicit opt-in checkbox if fullscreen on the operator screen is genuinely wanted. Alternative not taken: taking over the only monitor and relying on Escape (traps volunteers who forget the key).
- **Polling hotplug watcher (900 ms) instead of OS-specific message hooks**: Uses Tauri's `available_monitors()` + Windows CCD EDID device paths (`display_names.rs`) with pure testable reconciliation logic, working identically on Windows and XWayland Linux with negligible CPU usage. Alternative not taken: Win32 `WM_DISPLAYCHANGE` subclassing + XRandR event thread (more platform fragility for the same result).
- **Multiview as a modal + Outputs as a Settings tab**: Preserves the settled three-column operator layout, right-column Projection/Confidence/Audio stack, and flush visual style without rearranging existing panels. Alternative not taken: replacing the right column with a multi-card grid (would disrupt the tested single-projector workflow).

## Not done and follow-ups

- **Not run on real hardware or in the GUI**: this branch was verified with `bun run check` and `bun run test:rust` only (the brief forbids launching the app). Hotplug, window placement, single-monitor fallback, cursor hiding, masks, mirror, video walls and test patterns are covered by pure-logic and scene tests, not by eyes on a projector. Do the hand test below before relying on it.
- **Windows cross-check not run**: `cargo xwin check --target x86_64-pc-windows-msvc -p app` could not run here because the Windows Rust target is not installed on this machine's Arch toolchain. The branch adds no new `cfg(windows)` code; the only new `cfg` is `target_os = "linux"`.
- **Fixed on resume**: `Fitter::set_config` locked the same mutexes twice in one expression and deadlocked, which would have frozen app startup and hung the `lower_third_output_uses_its_look...` test. It now clones the state first.
- **Off-screen / transparent / broadcast outputs (NDI, browser source, SDI, Spout, recording)**: Explicitly scoped to **Group 2: Outputs without a window**, which will build directly on `OutputsConfig` and `RenderEngine`'s dynamic output IDs.
- **Per-output language or Bible translation selection**: Depends on multi-language song lines (Group 5) and slide/element layout (Group 4).
- **Custom image/PNG masks and freeform Bezier warp/keystone**: Built-in parametric shapes (`Rounded`, `Ellipse`, `Arch`) and independent edge crops cover common room shapes without heavy mesh editors; image masks can extend `OutputMask` later if needed.
- **Persistent non-motion overlay elements (clocks, nursery calls, tickers)**: Scoped to **Group 14: Audience messages and overlays**, which plugs directly into the `Layer::Overlays` and `OutputLayers.overlays` plumbing added here.

## How to test by hand on the church PC

1. **Single-monitor safety**: Unplug the projector and toggle Projection **On** — verify it opens as a 960x540 window with a title bar instead of covering the control panel, and closing that window flips the switch back to **Off**.
2. **Hotplug recovery**: Plug in the 1080p projector and 720p confidence display, assign them, turn both **On**, then unplug the projector HDMI cable — verify the output pauses (shows `Paused` and a floating notice) without jumping onto the laptop screen, then plug HDMI back in and verify it returns automatically.
3. **Identify and test patterns**: Open the Projection screen popover and click **Identify screens** — verify large amber numbers and names appear for 4 seconds on all outputs. Switch Test pattern through **Color bars**, **Alignment grid**, **Safe areas**, **White field**, and back to **Off**.
4. **Multiple outputs and lower third**: Open **Settings → Outputs**, click **+ Lower third**, confirm it defaults to the Lower third look with background off and max 2 lines, and open **All** (Multiview) from the Projection bar to verify all 3 live thumbnails update together. Toggle **Lower 3rd (F7)** and **Overlays (F9)** in the layer strip.
5. **Per-output fitting and aspect**: Change Projection to **4:3** or set **Max lines = 2** in **Settings → Outputs** and verify long song stanzas and scripture passages re-split to match the new shape.
6. **Masks, inset, mirror, video wall, custom geometry**: In **Settings → Outputs**, test **Arch** mask with feather, **Safe overscan inset**, **Mirror horizontally**, and a 2x1 **Video wall** with 15% overlap; verify each appears identically on the physical screen and preview. In the screen popover, choose **Custom geometry (pixels)** and enter custom X/Y/W/H bounds.
7. **Hide cursor**: Move the mouse onto a live output window and verify the cursor is hidden when `Hide mouse cursor` is enabled, and visible when unchecked.

## Merge notes

- **Base**: `main` (commit `874aa06`). Pushed from local branch `t3/output-model-1` to `origin/group-01-output-model` (the local `group-01-output-model` name is held by another worktree).
- **Files likely to conflict with other groups**:
  - `desktop/crates/protocol/src/{lib.rs,program.rs,commands.rs,input.rs}` and `desktop/crates/protocol/tests/typescript.rs` + `desktop/crates/app/frontend/src/api/protocol.fixtures.ts` (Group 6 actions & Group 5 song model also touch protocol commands/fixtures).
  - `desktop/crates/app/src/commands/mod.rs` and `desktop/crates/app/src/startup/{mod.rs,settings_files.rs,outputs.rs}` (other groups register new Tauri commands and startup state).
  - `desktop/crates/app/frontend/src/app/{App.tsx,dialogs/Dialogs.tsx,dialogs/useDialogs.ts}` and `desktop/crates/app/frontend/src/screens/settings/SettingsScreen.tsx` (new tabs/dialogs).
  - `desktop/crates/app/frontend/src/styles/index.css` (new feature stylesheet imports).
  - `ROADMAP.md` and `ARCHITECTURE.md` (each group ticks its roadmap line and may append a numbered decision).
