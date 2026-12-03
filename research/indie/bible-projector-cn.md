# 圣言投屏 / bible-projector (mpureagent)

**圣言投屏** ("ShengYan Projector", repo `mpureagent/bible-projector`) is a Chinese-language, fully offline, two-window Bible projection app for Sunday services: the operator picks a passage in a control window and the congregation sees it on a second screen (TV/projector). Developer: GitHub user `mpureagent` (single author, no stars, no stated licence: GitHub reports `license: null`). Platforms: Windows 7 SP1 x64 / 10 / 11 x64 (Win7 is a declared baseline only, unverified on real hardware); an experimental browser/Node "web host" mode exists on `main` but is not in a release. Price: free; source public, but no licence file means all rights reserved by default. Current release: **v0.9.2-m5** (2026-10-18); last push 2026-11-02, about 50 commits, repo created 2026-10-11. Note: GitHub's "Python" language tag is misleading; the Python bytes are vendored `.qoder/skills/*` helper scripts, not app code. The app is Electron + TypeScript.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-10-11 | repo init | Offline simplified-CUV (和合本) SQLite database committed; technical plan v1/v2, ADRs, tickets (T1-T5) |
| 2026-10-12 | v0.9.0-m4 | First delivery (M1-M4): dual-window skeleton, book grid + cascade picker, pinyin search, history tab, paginated projection layout, style panel/themes, hotkeys, NSIS/Portable/zip packaging |
| 2026-10-18 | v0.9.2-m5 | "R1-R8 interaction rebuild", incompatible with v0.9.0 (which was marked SUPERSEDED): on-demand projection window, continuous paragraph flow, vertical waterfall scroll, 8 themes, auto-migration of user data folder |
| 2026-11-01 | (unreleased, `main`) | W1 web host: Node server + browser bridge; W2 phone single-column UI; SSE watchdog falling back to polling behind tunnels; gzip + font caching (first load 27.8 s to 9.6 s over a public tunnel); W3 current-verse highlight decoupled from selection |
| 2026-11-02 | (unreleased) | W3 single-tap highlight fix (touch scroll never fires `click`, so a suppress flag stuck) |

## Features (current version)

- **Projection model**: no projection window until "投屏" is pressed; "取消投屏" destroys it. External display gets fullscreen on the second screen; with a single screen it is a floating "projection preview" window that does not hijack the main display. Black/lock screen removed on purpose (just un-project).
- **Passage picker**: one four-column cascading popup (book | chapter | start verse | end verse) that auto-closes; no cross-chapter ranges; left sidebar with search, OT/NT/History tabs.
- **Search**: pinyin-initial book lookup (`sp` finds 诗篇, `mkfy` finds 马可福音), abbreviations and full names. Book-name search only, deliberately no verse-content search.
- **Typography**: scripture flows as natural paragraphs, superscript verse numbers inline (toggleable), sentence-level highlight of the current verse inside the paragraph.
- **Projection interaction**: vertical waterfall scroll with drag, inertia; PgUp/PgDn one screen; arrow keys move the highlight and auto-follow; thin progress bar that fades after 3 s idle.
- **Styling**: 8 preset themes (ink-gold default, cream, navy, parchment, dark green, charcoal-gold, high-contrast fog, wine-gold); 4 font choices (Song/Hei subsets, Kai, system); size, line height, letter spacing, alignment, margins; background is exactly one of built-in texture, custom image, solid colour.
- **History**: recent passages, one-click return.
- **Packaging**: NSIS installer (about 67 MB), portable single exe, manual zip, plus a theme-gallery zip of 1080p renders.
- **Web mode (unreleased)**: control the app from a phone/browser through a Node server with SSE.

## Innovative ideas

1. **Projection window that exists only while projecting.** Instead of a permanent output window with black/blank/lock states, the output window is created on "投屏" and destroyed on "取消投屏". Hiding content is therefore a lifecycle event rather than a mode, which removes a whole class of "is the screen blank or locked?" mistakes. Evidence: release notes R1-R8 explicitly delete the B/L blackout and lock functions; README "投屏模型".
2. **Single-owner state, both windows are pure subscribers.** The Electron main process holds the only `AppState` (`AppStateStore.dispatch/getState/onState`); control and projection windows only dispatch intent and render. Preview and output also share one layout core (`shared/passage.ts`: `applyStageStyle`, `buildPassage`), with the preview just a 0.4x scale of the same output, so WYSIWYG holds by construction. The same bridge interface was later reimplemented over HTTP+SSE for the browser, which is why the web host was cheap to add. Evidence: README architecture section, `BridgeApi` interface, commit W1.
3. **Sentence-level "current verse" lighting in a continuous paragraph.** Mainstream tools show verse lists or one slide per verse; this renders Scripture as flowing prose with superscript numbers and lights up the verse being read, so the congregation can follow. In W3 the highlight was decoupled from the selected range (`currentVerse` added to state) after a bug where pressing down shrank a 6-verse selection to one verse. Evidence: README, W3 commits.
4. **Scroll-first projection instead of pagination.** The earlier paginator (greedy bin-packing of verses into viewport pages) was removed in favour of a touch-friendly waterfall with inertia and a self-hiding progress bar, aimed at touchscreen laptops and TVs. Evidence: v0.9.0 `paginate.ts` commit versus v0.9.2 note "废除水平翻页/分页引擎/单节模式".
5. **Pinyin-initial book search plus a compact cascade picker.** Typing two or three Latin letters resolves a Chinese book name without an IME switch, a practical operator-speed idea for Chinese churches. Plan documents describe a three-way index (pinyin prefix, abbreviation, full name) with a fixed ranking function. Evidence: README, T1b/T3-search commits.
6. **Zero runtime dependencies, deliberately offline, Win7-capable.** Scripture is baked into the renderer bundle at build time from a committed SQLite DB (normalisation steps N1-N6 reconciling 3,589 verses' text), fonts are subset to just the characters the Bible plus UI needs, and Electron is pinned to 22.3.27 (last Chromium for Windows 7) via ADR-0001. Three artifact types (NSIS, portable, zip) hedge against church PCs that block installers. Evidence: README tech-choice table, `subset-font.mjs` commit.
7. **Tunnel-hardened browser control.** The web bridge detects that SSE is being buffered by a tunnel (connection opens, no events arrive) with a watchdog that degrades to polling; static assets are gzip-streamed to avoid blocking the event loop that pushes SSE. This is an unusually concrete remote-control pattern for worship software. Evidence: commits on 2026-11-01.
8. **AI-agent-driven delivery process as a documented artefact.** The repo carries specs, ADRs, ticket files with acceptance criteria and a "PM independent re-verification" step against the real running windows (265 vitest tests). This is process rather than product, but explains the unusual rigour in a one-person project. Evidence: README "开发流程", `docs/tickets/`, vendored `.qoder/skills`.

## Tech stack

**Confirmed** (README, `package.json`, releases): Electron 22.3.27; TypeScript; vanilla DOM with no UI framework; Vite (two renderer entries: control, projection); electron-builder (NSIS/Portable/zip, appId `com.shengyan.projector`, asar); better-sqlite3 at build time only; Vitest (265 tests); ESLint; empty runtime `dependencies`; scripture CUV simplified, 1919, public domain; state persisted as `config.json` / `history.json` in `%APPDATA%\圣言投屏`; strict CSP injected at build; Node >= 16.17.

**Inferred**: web host uses only Node built-ins (`http`, `zlib`) per the W1 commit; layout uses CSS transforms for the 0.4x preview; Windows-only testing (no macOS/Linux builds); development largely assisted by AI coding agents (Qoder skills, "GLM" model names in commit messages).

## Sources

- https://github.com/mpureagent/bible-projector (README, `package.json`, commit history, docs)
- https://github.com/mpureagent/bible-projector/releases/tag/v0.9.2-m5
- https://github.com/mpureagent/bible-projector/releases/tag/v0.9.0-m4
- https://api.github.com/repos/mpureagent/bible-projector (metadata, languages, tree)
- research/indie/_candidates.md row for bible-projector (mpureagent)
