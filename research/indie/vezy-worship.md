# VezyWorship

VezyWorship is Dutch-language presentation software for the hall projector ("beamer") and the livestream at once. It is published by the GitHub organisation VEZwolle and credited in `package.json` to Jan-Paul Kleemans and Jeroen Faber. It ships as a web app (vezy-worship.web.app) and an Electron desktop app (README: tested on Windows; the release workflow builds Windows only). It is free with public source under CC BY-NC 4.0 (non-commercial), but the hosted cloud functions need an API key from the makers, or your own hosting. Current release: 2.2.9, 2026-04-27. The repository dates from 2022-04-24, with about 1,217 commits and 12 stars. Unreleased restyling work (new house style, fonts, "multisheet") was still being pushed on branches up to 2026-12-01.

Some of it is specific to the authors' own church: bundled offering, prayer and end-of-service slides, preset announcements such as calls for extra childcare helpers, and a song index labelled "VEZ projectie". Many 2024 to 2026 releases only update those slides.

## Development history

| When | Version | What landed |
|---|---|---|
| 2022-04 | none | Project start; moved to Quasar within days. |
| 2022-06-18 | 1.0.0, 1.1.0 | First release; arrow-key stepping, per-song background, live video control. |
| 2022-07 to 08 | 1.2.0, 1.3.0 | Different image per output, Bible texts, announcements, output previews, alpha from PNG transparency. |
| 2023-04 to 06 | 1.5.0-beta to 1.6.5-beta | Standard slides, song arrange tools, chroma-key background, Planning Center (PCO) import, video start/stop points, file version upgrading. |
| 2023-08-06 | 1.7.0 | Desktop auto-update, unsaved-changes prompt, outlined SVG text. |
| 2023-10-09 | 1.8.0 | Local and Algolia cloud song databases, compare with database, automatic 4-line beamer split, clear livestream only. |
| 2023-12-04 | 1.9.0 | Stage display and PCO Live output. |
| 2024-02 to 04 | 1.9.5, 1.9.6 | Alpha beamer output, dark mode, second cloud database, presenter-remote mode, continuous setlist stepping. |
| 2024-11 | 1.9.11 | Image reuse within a service, media memory clean-up. |
| 2025-01 to 02 | 2.0.0 (pre-release), 2.1.0 | Quasar Vite and ESM rewrite, better video sync, multiple-tab warning. |
| 2025-04-02 | 2.1.3 | OSC output for texts and messages, tested with Resolume. |
| 2025-10-11 | 2.2.0 | Load whole Bible chapters; automatic splitting of Bible and caption text into lines. |
| 2025-12 | 2.2.1 to 2.2.4 | Resolume Arena 7.23 OSC fixes. |
| 2026-01 to 04 | 2.2.5 to 2.2.9 | DeepL authorisation fix; church slide updates. |

## Features (current version)

**Service and operation**
- Setlist, Preview and Live columns; Go Live auto-loads the next item into Preview.
- Quick Live menu (right-click Go Live) for the standard slides.
- Clear (hide and restore) for everything, or for the livestream only.
- Presenter-remote mode and keyboard shortcuts; optional continuation into the next item.
- New-service dialog creates a countdown, theme, host and speaker captions and the standard slides.

**Item types**
- Songs with optional translation, section labels, arrange dialog and bulk clean-up tools.
- Bible passages (NBV21, NBV, HSV, NBG, BGT per the help), whole chapter or verse range.
- Captions (name bar, notice) with separate beamer and livestream layouts.
- Images with per-output file, zoom, rotation and position; PNG transparency kept.
- Video with start and stop points and remaining-time display.
- Countdown or clock (livestream only, per the help), placeable in a corner.
- Per-item background and darkening.

**Outputs**
- Beamer, livestream, alpha versions of both, stage display, PCO Live window.
- Chroma background colour; "Standard" and centred all-caps "Glow" song themes.
- Thumbnails under Preview and Live; visibility-check overlay.
- Timed announcement bar on the beamer.
- OSC text and trigger output (desktop only).

**Libraries and integrations**
- Local song database file and two Algolia cloud indexes (typo-tolerant), with cloud-to-local download.
- Planning Center import of items, lyrics and names; DeepL translation.
- Service saved as one `.vez` file including media; append another `.vez` to the setlist.

## Innovative ideas

**1. One cursor, two line granularities.** A song is split into beamer pages (4 lines by default), and each page into livestream sub-slides (2 lines, or 1 line plus 1 translation line). The operator steps through the small livestream units and the beamer page follows when the last one is passed (HelpSong, HelpLive, `SongSplit.js`, `presentation-control-create.js`). A "beamer only" toggle collapses the sub-steps so there are fewer clicks.

**2. Bible and caption text split by different rules per output.** The author sets maximum lines for the beamer and maximum characters for the stream (default 7 lines and 500 characters). The splitter prefers line breaks and sentence punctuation, then commas, colons and spaces. Each output also has its own layout choice, including "none", so one item can be a name bar on stream and invisible in the hall (HelpCaption, `presentation-types.js`).

**3. Language detection used to un-mix bilingual lyrics.** Pasted lyrics that interleave two languages are sent line by line to DeepL, and only the detected source language is used: Dutch lines go to the translation column and the rest to the lyrics column (`/api/language`, `SongArrangeDialog.vue`). The help claims 95 to 100% correct placement. Machine translation of a missing language is a separate button.

**4. Two-column line arranger.** The arrange dialog edits original and translation side by side, or interleaved in one column where removed lines can be restored. Lines can be moved between columns, deleted, labelled, or copied as whole sections and pasted with or without the label (HelpSong). Companion tools equalise blank lines and strip stray spaces and end punctuation.

**5. Diff-based library sync.** The setlist version of a song, or every song in the setlist, can be compared with the database. Candidates are ranked by text similarity with inserted and deleted counts and a highlighted HTML diff; below 40% similarity it defaults to "add as new" instead of replace (`BaseSongDatabaseCompare.vue`, `HtmlDiff.js`). This closes the loop from Sunday's corrections back to the shared library.

**6. Shared cloud library with a free offline copy.** Multiple churches or teams can each have an Algolia index, with separate read and edit keys. The whole index can be downloaded to a local file for offline use (`api.js`, `algolia.js`). A scheduled cloud function pings the index twice a month, apparently to keep the free-tier index from going idle (inferred).

**7. Projector as a client of someone else's lighting and video rig.** Rather than rendering effects itself, it pushes plain text over OSC into Resolume text generators and triggers clips. Addresses are mapped globally per item type and caption layout, overridable per item, and exportable as a `.vezosc` file; a matching Resolume composition is in `dev/`. Announcements and countdown text go out too.

**8. Video follow over OSC.** With `resolumePlayPauzeSync` on, an item sends play/pause, relative playhead position (0 to 1) and play mode to the linked Resolume clip, so the external copy tracks the operator's scrubbing (HelpOsc, `OutputOsc.vue`).

**9. Generated key mattes.** Beside each fill output there is a matching alpha output, white where content shows and black where the camera should remain, for a hardware or software keyer without NDI or SDI alpha. Background images are flattened with `filter: brightness(0) invert(1)` (`BaseOutput.vue`), and operators can preview the matte.

**10. Hall visibility overlay.** The output thumbnails can be overlaid with an image marking what is actually readable from all corners of the room, or inside TV overscan for the stream. Default type size and line spacing were tuned from a legibility test in the hall (1.6.0-beta notes).

**11. Armed video start.** With Clear on, a video can go live and be scrubbed without showing; releasing Clear starts it from that point on all outputs. This is the documented way to keep beamer and stream copies in step, since each window plays its own copy, and it waits for players to report ready (HelpVideo, 2.1.0 notes, `VideoOutput.vue`).

**12. Same app at home and in church.** A service is prepared in the browser and opened on the church desktop as one self-contained zip (`.vez`) with `service.json` and all media (`filesystem.js`). It uses the File System Access API, and remembers file handles and the last folder in IndexedDB. Old files are upgraded on open and their HTML is sanitised.

**13. Planning Center import with a review step.** The user ticks which plan items to take, can switch the guessed type (song, caption, scripture) per item, and sees which names are already applied. Re-importing later does not overwrite imported items (HelpMainSetlist). PCO Live opens in its own output window for the linked plan.

**14. Small operator safeguards.** Standard arrow keys can be set to stop at item ends, continue through the setlist (stepping back lands on the previous item's last slide), or also accept presenter-remote keys. The stage display hides the next-item preview while a countdown is live because the screen is visible as people walk in. The web app warns when open in more than one tab, since tabs share live state.

**15. Timed announcement independent of the live item.** A toolbar field sends a message (such as a parent being called) that slides in over the beamer, counts down 15 seconds on the send button and removes itself. Presets and previously typed messages are offered again during the session (`MessageControl.vue`).

## Tech stack

**Confirmed**
- Vue 3, Quasar 2 (Vite), Pinia; `pinia-shared-state` to mirror state between operator and output windows.
- Electron 38, `electron-store`, `electron-updater` with GitHub releases; per-monitor output assignment.
- Firebase Hosting and Cloud Functions (Express, `europe-west1`) proxying DeepL, PCO OAuth and Algolia; Firestore holds the Bible verses.
- Algolia search; `@zip.js/zip.js` for `.vez`; `idb-keyval`; `osc-min` over Node UDP; SVG text with custom wrapping for caption and scripture output.
- GitHub Actions for the Firebase deploy and Windows build; JavaScript, ESLint, no tests (`test` script is a stub).

**Inferred**
- Outputs are ordinary browser windows rendering HTML/CSS; no NDI or SDI code was seen, so capture and keying are left to external hardware or software.
- Output sync in the web build is confined to one browser on one machine, which implies no networked remote control or second-computer stage display.

## Sources

- https://github.com/VEZwolle/vezy-worship (README, HowTo, source, in-app help under `src/components/help/`, branches)
- https://github.com/VEZwolle/vezy-worship/releases
- https://vezy-worship.web.app
