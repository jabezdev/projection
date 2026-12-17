# Branch group-07-sunday-safety

Status: done. Base: `main` (0.5.0).

## Goal

Make Sunday survivable on the church PC: nothing the operator does by accident ends the service, a bad start steps down instead of failing, work is never lost to a locked file or a crash, and the operator can see what is wrong before the service starts.

## Features covered

| Feature | Research | Status |
| --- | --- | --- |
| Live locks | [live-safety](research/features/live-safety.md) | built (quit guard; load, remove, delete and update guards already existed) |
| Pre-service check | [production-checks](research/features/production-checks.md) | built |
| Autosave and recovery | [autosave-recovery](research/features/autosave-recovery.md) | built |
| GPU fallbacks | [graphics-fallback](research/features/graphics-fallback.md) | built |
| Performance budget | [performance-budget](research/features/performance-budget.md) | built (monitor and warnings; no automatic low-load mode) |
| Crash reports with consent | [telemetry-crash](research/features/telemetry-crash.md) | built (sending needs an address at build time) |
| Operator notices | [notifications-ui](research/features/notifications-ui.md) | partial (history and copy; no short refusal chips) |

## What was built

- **Quit lock.** `startup/quit_guard.rs`, `startup/operator_window.rs`, `commands/system.rs` (`quit_app`), frontend `app/useQuitGuard.ts`. Closing the control window while a screen is shown asks first. A second close within 5 seconds goes through, so a stuck window can never trap the operator.
- **Service check.** `system/service_check/` (`items.rs` checks the loaded service, `machine.rs` the app state and, in the full run, the computer through the existing system-check pieces), `commands/service_check.rs`, frontend `modals/service-check/`. Entry: Schedule options menu, "Check this service". Two seconds after a service loads with the screens hidden, a quiet check runs and a toast offers Review if something needs attention. It never blocks going live.
- **Autosave.** `library/storage/retry.rs`: a failed save is tried twice more (250 ms, 1 s) for antivirus locks; if it still fails a copy goes to `not-saved/` (last 20 kept) and the error says where. `startup/database.rs`: a library that fails `PRAGMA quick_check` is set aside as `app.damaged-<time>.db` and the newest automatic backup is restored, or a fresh library starts, with a popup. After an unclean exit `backups/after-crash-*.db` keeps a copy of the library (last 3). `system/backup.rs` gained `restore_latest` and `snapshot_after_crash`.
- **Graphics ladder.** `render_engine::GpuMode` (automatic, compatible = OpenGL, software = force fallback adapter), `RenderEngine::start` takes it. `system/gpu_ladder.rs` keeps `graphics-state.json`: a start that is not marked settled (45 s or a clean quit) steps the next start down. `output::start_engine` also steps down inside one start when the engine cannot open. Settings, System, Graphics shows what runs, lets the operator pin a mode or try automatic again.
- **Performance budget.** `system/budget.rs`: draw 6 ms, GPU 12 ms per frame, 1500 MB memory, read from the existing render profile every 5 s. Three bad windows in a row raise `system:performance`; the frontend shows a toast and the service check lists it.
- **Crash reports.** `system/crash/` (report, store, send), `commands/crash.rs`, frontend `settings/system/CrashSettings.tsx`. A panic hook writes `logs/crashes/crash-<ms>.json` (version, OS, thread, location, message, backtrace, graphics; home folder and user name scrubbed, 6000 characters max, last 5 kept). An unexpected exit with no panic writes an "unexpected-exit" report. Consent is `ask` (default), `always` or `never` in `app-config.json`.
- **Operator notices.** `api/noticeLog.ts` keeps the last 40 notices, listed with Copy in the service check dialog. Error cards got a Copy button.

## Decisions and assumptions

- **Lock is automatic.** The lock follows "a screen is shown", not a switch. Why: a volunteer will not remember to arm it, and a switch needs new space in the layout. Not taken: FreeShow's manual Output Lock.
- **Never block, only ask.** Every guard is a confirmation or an informational dialog; cueing, clear and freeze always work. Why: a lock that can trap the operator is worse than the mistake.
- **Crash report address is build time.** `PALTO_CRASH_URL` (compile time, overridable at run time, https only). No endpoint exists yet, so builds without it keep reports on the computer and the operator can copy them. Why: no server was decided or paid for, and a setting field would invite wrong addresses. Not taken: sending to GitHub issues or to the team's Convex.
- **Consent is a three-way choice, default ask.** Reports are always written locally (content free); only sending needs consent. `never` deletes pending reports at start. Not taken: opt-out like FreeShow, or analytics of any kind.
- **No usage telemetry.** Only crash reports exist.
- **Graphics ladder steps down on start, not on device loss.** The signal is "the start did not settle". Dev builds do not step down (Ctrl+C would otherwise lower the rung). Why: a killed dev run is indistinguishable from a crash. Not taken: stepping on wgpu device-lost events (follow-up).
- **Software rung uses wgpu's fallback adapter** (WARP on Windows). Not tested on Windows hardware.
- **Budgets are measured from the render profile**, not frame pacing at the display, so they say "drawing is slow", not "frames were dropped".
- **Notices: history in the service check dialog** instead of a new status button, to keep the layout as it is.

## Not done and follow-ups

- Endpoint for crash reports (for example a Cloudflare Worker) and a build secret `PALTO_CRASH_URL`.
- Native crashes (driver faults) leave no backtrace; Windows minidumps are not collected.
- Low-load mode that turns off effects by itself when the budget is exceeded.
- Short refusal chips (2.4 s) instead of confirmations.
- Step down on `device lost`; graphics ladder on a second GPU.
- `cargo test` flake seen once: `media_engine` `standalone_audio_plays_on_the_audio_clock_and_ends` failed under load, passed on rerun; not touched by this branch.

## How to test by hand on the church PC

1. Show the screens, click the window close button: a dialog asks. Click close twice within 5 seconds: it quits.
2. Schedule options, Check this service: open a service with a video, rename the video file, check again: the item is named with what to do. Put the file back.
3. Settings, System: Graphics shows the adapter. Pick Compatible, restart, confirm the screens work; Try automatic graphics again.
4. Kill PALTO from Task Manager within 20 seconds of starting, twice: the next start says it switched to safer graphics.
5. Close PALTO, damage `app.db` (open it in Notepad and type), start: a popup says the library was restored from the backup (needs one automatic backup first).
6. Lock the library file in another program while editing a service: the save retries; if it fails the error names `not-saved`.
7. Kill PALTO while a service is on air: the next start offers a crash report in Settings, System, Crash reports.
8. Play the heaviest background (Aurora with glow): after about 15 seconds of slow frames a toast appears.

## Merge notes

Base `main`. Likely conflicts: `startup/mod.rs` and `commands/mod.rs` (other groups add commands and startup steps), `settings.rs` (`AppConfig` gained `graphics`, `crash_reports`), `RundownToolbar.tsx` and `RundownColumn.tsx` (one menu entry and prop), `app/App.tsx`, `app/attention/Toasts.tsx`, `output/mod.rs` (`start` returns the graphics mode and takes one), `render_engine` `RenderEngine::start` signature (new `GpuMode` argument), `styles/index.css` (one import). `StartupWarnings` is now a `Mutex` with `push`. `NoticeAction` gained `System`.
