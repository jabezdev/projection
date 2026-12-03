# Chrome Bible Utilities

Chrome Bible Utilities (store name **"Project verses from bible.com"**) is a Manifest V3 browser extension that turns YouVersion's bible.com into a church Bible projector. The operator clicks verse numbers on the normal website and popup windows on a projector or TV show them. It is built by Nicolae Matei (`nmatei`), with a repository started on 2022-10-14. It runs in Chrome (Chromium compatibility is inferred) and is free, with optional donations. `package.json` says MIT, but the repository has no LICENSE file and GitHub detects no licence.

Current published version: **2.23.0**, updated 2026-11-22 on the Chrome Web Store (about 5,000 users, rated 4.9 from 22 ratings, "Featured"). The repository already carries 2.24.0 in `manifest.json`, marked "soon" in the release notes. It has 547 commits, 13 stars and 5 forks; the last commit seen was 2026-12-02.

## Development history

Dates come from `release-notes.md` and git tags, which sometimes differ by a few days (tags are cut before the store release).

| When | Version | What landed |
|---|---|---|
| 2022-10 to 12 | pre-1.1 | First commits; click-to-project, arrow keys, projector window via `chrome.windows`, first settings, Markdown "live text" |
| 2023-01 | 1.1–1.3 | Parallel view, Russian and Ukrainian verse-numbering mappings, fullscreen button |
| 2023-02 to 08 | 1.5–1.14 | Pinned reference list, `Enter + Enter` to project, copy to clipboard, unit tests |
| 2023-10 to 2024-09 | 1.15–1.34 | Background images, clock position, request a reference from the projector window (1.29), fonts |
| 2024-11 | 2.0.0 | "Slide Master" with multiple layouts |
| 2024-12 to 2025-01 | 2.2–2.5 | Settings export/import; primary and parallel on two separate screens (2.5) |
| 2025-04 to 10 | 2.8–2.11 | Tickable checkboxes on the projected page, screen badges, a different design per window |
| 2025-11 | 2.12.0 | Other extensions can send text/Markdown; DOMPurify sanitising |
| 2026-03 | 2.14–2.15 | Selectors rewritten after a bible.com update; my.bible.com dropped; clock formats |
| 2026-06 | 2.16–2.17 | Toolbar popup, language-independent pins, JSON export of verses |
| 2026-07 to 09 | 2.18–2.20 | One-click projector setup, external web page projection, movable panels |
| 2026-10-17 | 2.21.0 | Runtime fallback that rediscovers verse markup when bible.com changes |
| 2026-11 | 2.22–2.23 | Dark mode; external `getVerses`, `projectVerses` and a live `verse` event feed |

## Features (current version)

**Scripture projection**
- Click a verse number to project it; Ctrl+Click adds, Shift+Click selects a range, Up/Down steps, Esc blanks.
- Primary, parallel or both translations or languages; all translations come from bible.com.
- Grouped references in the header (for example `3:1-3,5`) with the version name.
- Font auto-shrinks to fit the window.

**Pin list (service list)**
- Add references by typing, including several at once and short forms such as `2:4`; accent-insensitive book matching.
- Drag to reorder, edit all as text, `CTRL + Click` projects the whole range.
- Copy to clipboard or save to JSON.

**Live text**
- Free text or Markdown slide with a title, optional live-as-you-type updates, `CTRL + Enter` to send.
- `iframe: https://...` or a pasted embed code shows a full-screen web page.

**Output**
- Up to two projection windows, each with its own on/off and content choice and its own slide design.
- Slide Master layouts: colours, fonts, padding, background images with opacity, clock position and format; export/import.
- Window position and state remembered; `F11` or a button for fullscreen; `ALT + Click` forces the window to the front.

**Operator UI**
- Controls are injected into bible.com; several bible.com tabs can feed the same projector.
- Toolbar popup: open bible.com and projectors in one click, per-window toggles, slide choice, help.
- Follows bible.com's dark mode.

**Integration**
- External extension API: send text or web pages, fetch or project a reference, subscribe to projected verses.

## Innovative ideas

### 1. The Bible website is the operator console
There is no separate Bible library, importer or search UI. A content script adds a few buttons to bible.com, and the site's verse numbers become the "go live" controls. Translations, licensing, search and parallel reading come from YouVersion, so the extension is only about 180 KiB. The cost is dependence on the site's markup and an internet connection.

### 2. Self-healing page selectors
Selectors match only the stable CSS-module suffix (`[class*="_verse"]`), because bible.com's build hashes change on each deploy. If they still match nothing, `selector-fallback.js` rediscovers verses from `data-usfm` attributes, or failing that by finding elements that share a class and read 1, 2, 3… in order. It then uses those classes until an update ships. The maintainer also has scripts to capture live pages and check the shipped selectors, plus an agent skill for repairing them.

### 3. Verse-numbering mapping between translations in parallel view
Russian, Ukrainian and Romanian/English Bibles number some chapters and verses differently (Psalms especially). `bible-mappings.js` maps a reference between schemes, derives the reverse direction automatically, and loads the other chapter in the background so the correct text is shown side by side. The tables are covered by unit tests. This tackles an error that matters in bilingual services.

### 4. Pinned references that survive a language change
Each pin stores its USFM book key (such as `JHN`) alongside the text the user typed. Switching the Bible version re-localises the list (`Ioan 3:16` becomes `John 3:16`), while the user's own abbreviations are kept as typed.

### 5. Control from the projector window itself
Pressing Tab or moving the mouse to the bottom edge of the projector window reveals a dock bar where a reference can be typed and projected. This helps one-person or single-screen use. The window is normally clean.

### 6. Interactive checklists on the output
Markdown checkboxes in live text can be ticked on the projected page itself, and the change is written back into the Markdown source in the editor. The audience screen is therefore a two-way surface, useful for agendas or teaching points.

### 7. Independent outputs by translation and by design
Window 1 and window 2 can carry primary and parallel text respectively (two languages on two screens), and each can use a different Slide Master layout, for example projector and TV. Numbered badges on the windows show which is which.

### 8. Projector as a service for other extensions
Over Chrome's extension messaging, another app can send Markdown or a web page (`updateText`, `updateFrame`), resolve a reference to verse text without showing it (`getVerses`), or project it (`projectVerses`). A long-lived port streams each projected or cleared verse per window, so a song app knows what is on screen. A send also opens a missing projector window, and bible.com in the background. A real consumer is `unu-unu-ro/norless-improvements-extension` for songs.

### 9. Any web page as a slide
A live-text line beginning `iframe:` puts a web slide deck, video or countdown full-screen over the verses. Only HTTPS or localhost URLs are accepted, camera, microphone, location and clipboard are not granted, and with live updates on the page loads only on submit. Sites that forbid embedding will not display.

### 10. One-click projection start-up
The popup button reopens the last bible.com page, opens or focuses the enabled projector windows with their remembered bounds, then returns focus to bible.com so typing a search can start at once. A status dot shows whether a projector window is already open.

### Gaps
No song library, media playback engine, stage display, phone remote, NDI or offline mode was found. The `i18n` JSON files are essentially empty, and the UI is English.

## Tech stack

**Confirmed**
- Manifest V3 extension: content scripts, background service worker, popup, settings page and projector pages; permissions `activeTab`, `tabs`, `storage`.
- Plain HTML, CSS and JavaScript with no framework or bundler; roughly 11,000 lines under `views/`, including vendored libraries and CSS.
- `chrome.windows` / `chrome.tabs` / `chrome.runtime` messaging; `chrome.storage.sync` for settings, pins and window bounds; `localStorage` for a day-long verse cache.
- `marked` for Markdown and `DOMPurify` for sanitising.
- Verse and book data from the rendered bible.com page and from `nodejs.bible.com/api/bible/{version,chapter}/3.1`.
- Jest with ts-jest and jsdom for unit tests; zip packaging through npm scripts.
- `AGENTS.md`, `CLAUDE.md`, Copilot instructions and mirrored agent skills are in the repository.

**Inferred**
- Works in other Chromium browsers that install Chrome Web Store extensions (not tested or stated).
- AI coding assistants are used in development (from the agent files and a commit mentioning AI-generated code).
- Multi-screen placement relies on the user dragging each window once; no display-enumeration API permission is requested.

## Sources

- https://github.com/nmatei/chrome-bible-utilities (README, `release-notes.md`, `manifest.json`, `package.json`, `AGENTS.md`, source and git history, read 2026-12-03)
- https://github.com/nmatei/chrome-bible-utilities/blob/master/docs/external-api.md
- https://chromewebstore.google.com/detail/project-verses-from-bible/fklnkmnlobkpoiifnbnemdpamheoanpj
- https://github.com/unu-unu-ro/norless-improvements-extension (cited by the README; not inspected)
- https://github.com/nmatei/chrome-bible-utilities/issues/2 (cited by the release notes; not inspected)
