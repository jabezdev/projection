# Serif

Serif is a small web app that shows song lyrics as white text on a black browser page, meant to be layered over visuals in Resolume at the authors' local church. It was written by Hizkia Felix and Jonathan Filbert and published under the `lytebox` GitHub organisation. It runs in a desktop browser from a React dev server or a static deploy. No licence file is in the repository, so the public source carries no stated reuse rights; there is no price. There is no release or tag: `package.json` still reads `0.1.0` under the working name `worshipweb`. The last commit on `master` is dated 2019-08-26, the last push (2022-02-26) matches the date of a Dependabot pull request, and the repository is now archived.

## Development history

| When | Version | What landed |
|---|---|---|
| 2019-06-08 | none | Repository created as `worshipweb` (Create React App), component generators and Redux added, Netlify deploy linked in the README. |
| 2019-07-15 to 07-23 | beta (commit wording) | Home, controller and display pages; lyric input; state saved to Local Storage; SPA redirects for Netlify. |
| 2019-07-23 to 07-28 | none | Controller restyle, clear-screen shortcut, responsive grid, watermark toggle, scrollable lists, song list and schedule ("Barely usable prototype"). |
| 2019-08-02 | none | JSON schemas for song, scripture and user data. |
| 2019-08-19 to 08-25 | none | New design merged, new-song form, song list buttons, song search, lyric selection fix. |
| 2019-08-26 | none | Last commit on `master` (a Dependabot lodash bump); a GDPR notice issue opened the same day. |
| 2022-02-26 | none | Latest Dependabot pull request; the repository was later archived. |

## Features (current version)

**Pages**
- `/` landing page with a "Launch Controller" button.
- `/controller` operator page in three columns: song list / schedule, lyric cards of the chosen song, and "Now Showing".
- `/display` bare output page without the navbar; the navbar opens it in a new tab to be moved to the projector.

**Songs**
- New-song form with title, author, copyright and lyrics; all four are required.
- Blank lines split the lyrics into slides.
- Title search over the song list.
- No editing or deleting of saved songs in the UI, and no import or export.

**Schedule**
- `+` adds a song from the list to the schedule, `-` removes it.
- Clicking a scheduled song loads its lyric cards.
- The schedule is held in component state only, so a reload loses it.

**Live control**
- Click a card to show it; Up and Down arrows step through cards.
- Ctrl+C toggles clear and restore; a Clear button also blanks the output.
- `/` focuses the search box and Esc leaves a text field.

**Output**
- Bold, centred, upper-cased white text on black, in a fixed font and size.
- A first line starting with `[` (a section marker) is hidden on the output.
- No backgrounds, media, themes, transitions or scripture display.

**Present but not working or not wired**
- "Properties" card is an empty heading.
- "Sign in" links back to the home page.
- A watermark component (church community text) is imported by the display page but no longer rendered.
- Scripture and user-data schemas exist with no code using them.

## Innovative ideas

Serif is a short-lived prototype, so these are modest design choices rather than a deep set of inventions.

**Output made to be composited, not to be the final picture.** The app deliberately renders only text on pure black, and leaves backgrounds, effects and mixing to Resolume. The README states this as the church's approach and rejects existing church software as fragile, bloated or ill-fitting. Treating the lyric tool as one layer source for a VJ rig removes most of the usual presenter feature set.

**A browser tab as the projector output, with no server channel.** The controller writes the whole Redux state to `localStorage` on every change, and the display tab listens for the browser's `storage` event and reads `lyricShowing`. This gives live two-window sync with no backend, socket or desktop process. The limit follows from the mechanism: both pages must be in the same browser profile on the same origin, so a phone or second computer cannot drive or mirror it. PR #3 notes the reason: "redux sucks at cross tabs".

**One persisted store as both database and live bus.** Songs and the on-screen lyric live in the same serialised object under one `state` key (`src/store.js`). Persistence and sync come from one `store.subscribe` call, and a reopened display page restores the last lyric. The cost is that every slide change rewrites the whole song library.

**Section markers written inline, operator-only.** A line such as `[Chorus]` at the top of a block is drawn bold and underlined on the controller's card and stripped from the audience output. Song entry stays plain text with no structure editor.

**Extra blank lines as visual grouping.** Splitting on double newlines means a wider gap in the text leaves an empty entry. The lyric list hides it and adds a margin before the next card, so the author's spacing shows up as grouping. Arrow-key stepping can still land on the empty entry, which blanks the screen; this follows from the code and may not be intentional.

**Keyboard-first operation in a web page.** `/` to search, arrows to advance and Ctrl+C to toggle clear cover a service without the mouse once a song is selected. Because clear remembers the current index, pressing it again restores the same lyric.

**Declared data format for portability (unimplemented).** `src/schema/` defines JSON Schema files for songs (with optional per-block `marker`), scripture translations (chapters and verse arrays) and user data keyed by a Firebase user ID. They point to a planned cloud-synced, multi-user version. The running code stores lyrics as plain strings and never validates against them.

## Tech stack

**Confirmed** (README, `package.json`, source)
- JavaScript, React 16.8 (class components plus some hooks), Redux 4 and react-redux.
- React Router 5, Styled Components 4, `styled-normalize`.
- `react-scripts` 0.9.5 (Create React App), Plop generators in `internals/`.
- Browser Local Storage for persistence and cross-tab sync.
- Netlify: README link to `worshipweb.netlify.com` in the first commits, and a `public/_redirects` rule. `worshipweb.netlify.app` returned HTTP 404 on 2026-12-03.
- Run with `npm install`, `npm start`, then `http://localhost:3000`.
- Listed as dependencies but not imported in `src/`: Material-UI, axios, react-tabs, connected-react-router.

**Inferred**
- Firebase was intended for accounts, from the "Firebase User ID" field in the user-data schema; no Firebase package is installed.
- The output reaches Resolume by screen or window capture, or a second display feed; the repository does not say which, and has no NDI, Spout or Syphon code.

## Sources

- https://github.com/lytebox/serif
- https://github.com/lytebox/serif/blob/master/README.md
- https://github.com/lytebox/serif/blob/master/package.json
- https://github.com/lytebox/serif/blob/master/src/store.js
- https://github.com/lytebox/serif/blob/master/src/components/pages/ControllerPage/index.js
- https://github.com/lytebox/serif/blob/master/src/components/pages/DisplayPage/index.js
- https://github.com/lytebox/serif/blob/master/src/components/common/List/index.js
- https://github.com/lytebox/serif/tree/master/src/schema
- https://github.com/lytebox/serif/commits/master
- https://github.com/lytebox/serif/pull/3
- https://github.com/lytebox/serif/issues/8
