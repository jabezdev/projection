# Branch group-22-operator-polish

Status: done (untested on the church PC, see the hand test list).

## Goal

Roadmap group 22, within the house rule that the control-window layout stays as it is: UI zoom and touch sizes, profiles, first-run setup, built-in help, and keyboard and screen-reader accessibility. Docking, slide views and a dark theme from the same roadmap line were left out on purpose.

## Features covered

- [UI zoom and touch](research/features/ui-zoom-touch.md): built. Zoom 80 to 200 %, touch-friendly sizes. Not built: a separate touch layout.
- [Profiles](research/features/profiles-workspaces.md): built as separate data folders. Not built: role permissions, PIN, password, profile transfer files, several profiles open at once.
- [First-run setup](research/features/first-run-setup.md): built as a self-ticking checklist. Not built: a downloading wizard, a guided tour with highlights.
- [Help](research/features/help-tutorials.md): built as an offline searchable dialog with a live shortcut sheet. Not built: videos, tips of the day, an assistant, a practice simulator (a Practice profile does the job).
- [Accessibility](research/features/accessibility.md): partial. Keyboard, screen reader, contrast, reduced motion and forced colours are built. Not built: the on-screen pointer for deaf congregations and sign-language avatars (these change the projection output, which is another group).

## What was built

- Zoom and comfort: `ui/display/` (`displayPrefs.ts` pure rules and storage, `displayStore.ts` applies them, `useZoomKeys.ts`, `display.css`), `screens/settings/InterfaceSettings.tsx` (new Interface tab). Native webview zoom through `getCurrentWebview().setZoom`, permission added in `capabilities/default.json`.
- Profiles: `desktop/crates/app/src/profiles/` (`registry.rs` pure list, names, ids and `--profile` parsing with tests; `commands.rs` list, create, rename, delete, switch; `mod.rs` chooses the data folder at startup), wired in `startup/mod.rs`. Frontend `screens/settings/profiles/` (new Profiles tab).
- First run: `AppConfig.setup_done` (`settings.rs`, `startup/settings_files.rs`), `modals/setup/` (checklist dialog, pure `setupSteps.ts`, `useSetupFacts.ts`, `useFirstRun.ts`).
- Help: `modals/help/` (dialog, `topics/*.ts` content, `helpSearch.ts`, `shortcutRows.ts`), a Help button next to the settings gear in the rundown header, `?` and Ctrl+/ keys in `app/useShortcuts.ts`.
- Accessibility: `app/attention/OnAirAnnouncer.tsx` and `onAirMessage.ts` (spoken status), `app/focusColumn.ts` (Ctrl+1, 2, 3), `role=main` on the panes, `.sr-only`, wider `:focus-visible`, forced-colors rules.

## Decisions and assumptions

- Zoom uses the webview's own zoom, not CSS `zoom`, so layout, `100dvh` and the live monitor rectangles stay correct (they multiply by `devicePixelRatio`, which includes the zoom). In the browser sandbox it falls back to CSS zoom. Alternative: CSS zoom on the root, which breaks viewport units and rectangle maths.
- UI preferences (zoom, touch, reduced motion, contrast) live in `localStorage`, per computer, so they survive profile switches. A projector PC and a touch PC want different zoom, a profile does not. Alternative: store in `app-config.json`, which would make them per profile.
- Touch sizes: Automatic follows `(pointer: coarse)`, and On or Off override it. Buttons and fields get at least 40 px and icon buttons 44 px through `--control-h` and one CSS block. Nothing is rearranged. There was no right-click menu to mirror: the app has none.
- Profiles are whole data folders, because every file (database, settings, media copies, Bibles, themes) already lives in one folder. Main is the existing folder, so nothing is migrated and old installs are untouched. Other profiles are `profiles/<id>` inside it. Alternative: a profile column in the database, which would have meant touching every table and the Convex mirror.
- Switching a profile restarts the app (`app.restart()` after `shutdown_native`) and is refused while any screen is shown, the same rule as updates. A marker environment variable (`PALTO_PROFILE_SWITCHED`) stops a `--profile` argument from overriding the switch after the restart. Alternative: hot-swapping the database, engine and outputs, which is far riskier for a feature used rarely.
- `--profile=Name` (or `--profile Name`) opens a profile for that start only, matching by id or name. An unknown name opens the last used profile and shows a startup notice. A profile cannot be deleted while in use, and Main cannot be deleted or renamed.
- Settings that are about hardware (capture, decoder, ports) are per profile too, not global like in Crater. Simpler, and a second profile on the same PC starts at defaults; the remote port is shared, so two profiles cannot run at once anyway.
- First run is decided by whether `app.db` existed before startup, then persisted as `setup_done = false` in `app-config.json`. The field defaults to true, so every existing install (0.5.0 and earlier) never sees the checklist. A new profile counts as a fresh install and shows it once. The checklist is skipped when startup notices are showing, and it comes back next start until finished. The Help dialog reopens it.
- The checklist ticks from facts (two displays and a projection assignment, screens shown, projection look changed, phone remote on). It never blocks and never changes settings by itself.
- Help is plain TypeScript data, offline and tiny, searched with a word-match scorer. The shortcut sheet is built from the keys bound right now, plus the fixed app keys.
- Help opens on `?` and Ctrl+/, not F1: F1 is Clear all by default and must never open a dialog during a service.
- Screen reader status is one polite live region reading "Live: title, slide N: words", and states for black, logo, clear and frozen. It lives outside the columns so it adds nothing visible.
- Reduced motion also follows the OS setting (the existing media query stayed). "Higher contrast" only lifts grey text and focus outlines; it does not restyle. Forced colours mode gets focus and selected outlines.
- Slide tiles keep Tab order as they are. Arrow keys already step the slides through the global bindings, so a roving tab index would have added risk for little gain.

## Not done and follow-ups

- `cargo xwin check --target x86_64-pc-windows-msvc -p app` could not run here (the Windows target is not installed and there is no rustup). Nothing added is Windows-only code.
- Hand test on Windows 10 with WebView2: native zoom with the live monitors on, 125 and 150 % display scaling together with 150 % UI zoom, and a touch monitor.
- A profile picker at startup and a profile name chip in the header (the window title shows the name for non-Main profiles).
- Practice mode with sample content in an isolated profile; today it is "make a profile called Practice" (written in Help).
- Interface text is still English strings in components (roadmap group 8).
- Arrow-key navigation inside the Bible number grid and menus was not audited screen by screen.
- Narrator and NVDA were not run; only the markup and live region are tested.

## How to test by hand on the church PC

1. Settings, Interface: pick 150 %, then press Ctrl+0. Check both live monitors still line up with the buttons around them. Set Touch to On and tap through the three columns.
2. Settings, Profiles: create Practice, switch (PALTO restarts, the title says PALTO: Practice), see the demo service, switch back to Main and confirm your services are all there. Try switching while a screen is shown: it must refuse.
3. Run `PALTO.exe --profile=Practice` from a shortcut.
4. Delete the test profile.
5. New install (or a new profile): the checklist appears once. Connect the projector and watch step 1 tick. Finish, restart, it must not return. Press `?`, search "projector", open Keyboard shortcuts and compare with Settings, Controls.
6. With Narrator on, click a lyric line and hear "Live: title, slide N". Press Ctrl+1, Ctrl+2 and Ctrl+3 to jump between columns.

## Merge notes

- Base: `main` at 0.5.0.
- Likely conflicts: `ROADMAP.md` and `ARCHITECTURE.md` (the 17th line, renumber if others also add one), `desktop/crates/app/src/commands/mod.rs` (handler list), `startup/mod.rs` and `startup/settings_files.rs` (data folder choice, `load_app_config` gained a `fresh` argument), `settings.rs` (`AppConfig.setup_done`), `app/App.tsx`, `app/useShortcuts.ts`, `app/dialogs/*`, `screens/settings/SettingsScreen.tsx` (two new tabs), `columns/rundown/RundownColumn.tsx` (Help button and `onOpenHelp` prop), `styles/index.css`, `ui/Icons.tsx`, `frontend/package.json` (test script).
- Other groups that add settings tabs, dialogs or app config fields touch the same lines; the changes here are additive.
