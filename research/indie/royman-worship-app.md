# Royman Worship App

A browser-based lyric presentation app for church services by Royman, a frontend developer in Indonesia (`roymandev/worship-app`). It is written in TypeScript and React and runs entirely client-side. No price is listed. GitHub detects no licence file, so reuse rights are unclear (v1's `package.json` says MIT, but it is left over from a project template). The only tags are `v1.0.0` and `v2.0.0-alpha.0` (2026-10-30). v2 is a from-scratch rewrite that is not yet at parity with v1. The repo has 403 commits and 5 stars, last pushed 2026-11-03.

Two caveats, checked 2026-12-03:
- The listed site, https://worship-app.royman.dev/, does not resolve (NXDOMAIN, although `royman.dev` does). Nothing here was seen running; it all comes from source and PR text.
- The GitHub description says "song lyrics and Bible text", but no source file on `main`, `archive/v1` or `feat/live-presentation-panel` contains the word "bible". No Bible feature was found.

## Development history

| When | Version | What landed |
|---|---|---|
| May–Jun 2022 | pre-release | First Vite + React build: playlist, preview, live and output screen, `.WORSHIP`-style import/export; a Next.js migration in June |
| Sep 2022 | pre-release | React rewrite (PR #1) with login (Firebase added) and a song database editor |
| Nov 2022 | pre-release | Dark theme (PR #2), playlist import/export dialogs |
| Jan 2023 | pre-release | Login removed, data moved to localStorage |
| Feb–Mar 2023 | v1 (`archive/v1`) | Mantine UI, Supabase song search, screen settings |
| 2026-10-30 | v2.0.0-alpha.0 | Rewrite: React 19, TanStack Router, Bun, release-please, resizable workspace, playlist panel |
| 2026-10-30 to 11-01 | `main`, unreleased | Item editor (PR #14), preview screen and cue list (PR #17), hotkeys |
| 2026-11-02 to 11-03 | open PR #18 | Live panel, Dexie/IndexedDB persistence, backgrounds and image picker |

A release PR for 2.1.0-alpha.0 (#15) is open.

## Features

### v1 (`archive/v1`, the complete product)
- **Songs:** online database searched by title or lyrics (1 s debounce), add to playlist.
- **Playlist:** named, reorderable, add and edit items; saved in the browser; export and import as a `.WORSHIP` JSON file validated with Zod.
- **Editing:** title plus one plain textarea; blank lines separate slides; `#verse`, `#chorus`, `#end` markers are colour-coded.
- **Control:** separate Preview and Live columns, each with a slide list and a screen thumbnail; Enter or double-click sends to Live.
- **Output:** `/screen` route opened as a popup window to drag to the projector.
- **Overrides:** blank screen, hide text, clear item.
- **Look:** font size, line height, padding, text colour, background colour; reset to default. Text is centred, bold, uppercase.

### v2 on `main` (alpha, no live output yet)
- Resizable three-panel workspace with view and edit layout modes and a layout reset.
- Playlist: add, insert, edit, move, delete with inline confirmation; keyboard grid navigation.
- Item editor with unsaved-change guard; cue list and preview screen.
- Menubar, keyboard shortcut cheatsheet with search.
- Playlist state is in memory with three demo items; nothing persists yet.

### In open PR #18 (not merged)
- Live panel with its own cue list and a Go Live step.
- IndexedDB persistence with debounced auto-sync.
- Slide backgrounds: colour picker, Unsplash image picker with curated categories and search, recent images, brightness.

## Innovative ideas

Most of this app is the conventional playlist, preview, live pattern. The points below are the choices worth noting; they are small and practical rather than new to the field.

**1. Preview follows the text caret (v1 and v2).** While you type, the preview screen shows the slide that contains the cursor. v1 maps the caret's line to a parsed block in `ContentItemEditor.tsx`. v2 does it with `findCueIndexAtCaret` in `cues.ts`, clamping a caret on blank lines to the nearest slide, and shows the unsaved draft before you commit it.

**2. Blank-line text as the whole slide model.** A song is one string and slides are derived from it (`/\n\s*\n+/` in v2). There is no slide editor and no per-slide objects to manage, so pasting lyrics is the entire import step.

**3. Operator-only section markers (v1).** A block starting with `#` gets a type, shown in colour in the operator's list (verse green, chorus grape, end red). `Screen.tsx` prints text only for untyped blocks, so the marker acts as a silent navigation slide that never reaches the congregation. The catch: lyrics written in the same block as the marker are hidden too.

**4. Output window with no server or messaging code (v1).** Live item, slide index and screen settings are Jotai `atomWithStorage` atoms, and `/screen` is the same app on another route. The two windows stay in step through browser storage events. It only works within one browser on one machine.

**5. The projector's shape feeds back to the control window (v1).** On resize, the output page scales a 480×480 base design (font, line height, padding) to its own window and writes the real width and height into the shared settings. The preview and live thumbnails then rescale from those values, so they keep the output's aspect ratio and line wrapping without any display configuration.

**6. Layout lock (v2).** Panel splitters are disabled and their handles hidden in "view" mode. Mod+E enables resizing, and Mod+Shift+R restores the default layout after a confirmation. This guards against dragging the workspace apart during a service.

**7. One typed hotkey registry drives the UI (v2).** `hotkeys.ts` holds each binding with name, group and description. Menus, key hints and a searchable cheatsheet read from it, key symbols adapt to Mac or PC, and searching "ctrl" or "cmd" both match. Some entries (go live, blackout, clear) are declared ahead of the live output on `main`.

**8. Edit protection (v2).** Switching items with unsaved changes raises a discard dialog instead of silently saving or losing the draft. The editor also takes an exclusive hotkey scope, so presentation and playlist keys do not fire while typing.

Not found: remote control, network sync, AI features, stage display, video output or multi-user data.

## Tech stack

### Confirmed
- **v2:** TypeScript 6, React 19, TanStack Router and Hotkeys, Vite 8, Bun, Tailwind CSS 4, Base UI with shadcn-style components, Zustand, React Hook Form, Zod 4, react-resizable-panels, Biome, Husky, release-please, GitHub Actions; unit and component tests with Bun test, Testing Library and happy-dom.
- **PR #18:** Dexie (IndexedDB), Unsplash images.
- **v1:** React 18, Vite 4, Mantine 5, Jotai, React Router, react-split, Zod, Supabase (an RPC named `search-songs`), `vercel.json` for hosting.
- **Data:** v1 playlist items are `{id, title, content: [{text, type?}]}`; v2 items are `{id, title, content: string}`.

### Inferred
- No custom backend; Supabase was v1's only server dependency.
- v2 appears to be built with AI coding assistance (TanStack Intent skills config, highly uniform PR descriptions). This is a guess.
- v2 does not yet read v1 `.WORSHIP` files; no import code exists on `main`.

## Sources
- https://github.com/roymandev/worship-app
- https://github.com/roymandev/worship-app/tree/archive/v1
- https://github.com/roymandev/worship-app/blob/main/CHANGELOG.md
- https://github.com/roymandev/worship-app/pull/18
- https://github.com/roymandev/worship-app/pulls?q=is%3Apr
- https://github.com/roymandev
- https://worship-app.royman.dev/ (did not resolve on 2026-12-03)
