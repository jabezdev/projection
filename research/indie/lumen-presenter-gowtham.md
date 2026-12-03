# Lumen Presenter / Cantica (gowthamrajum)

Cantica, formerly Lumen Presenter, is a desktop worship presenter built by GitHub user `gowthamrajum` for Telugu Community Church (DFW), which holds the copyright. The app was renamed on 2026-07-13, one day after the first commit, but the repository keeps the `lumen-presenter` name. It is free; README and `package.json` say MIT, though the repo has no LICENSE file and GitHub detects no licence. The current version is **0.2.65** (2026-11-15). Releases carry a Windows NSIS installer and macOS DMGs (Intel and Apple Silicon), both unsigned, plus a Homebrew tap. Linux has an AppImage target in the config, but CI builds only Mac and Windows and 0.2.65 has no Linux asset.

It is not a general-purpose product so much as one church's whole Sunday system: the desktop app, a phone/web companion (`cantica-web`) and a relay server (`grey-gratis-ice`), all public under the same account. It is bilingual Telugu and English throughout, and its default service order is that church's own.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-07-12 | (first commit) | PPTX import, full Telugu Bible, songs, timers, multi-screen roles, stage display, setlists |
| 2026-07-13 | 0.1.1 | Rename to Cantica, web broadcast for audience and OBS, installers and auto-update, PPTX export, ESV |
| 2026-07-16 | 0.2.0 | Phone remote with swipe operator view |
| 2026-07-16 to 07-19 | 0.2.1 to 0.2.16 | OBS styling, bilingual song splitting, JSON/ZIP export, verse ranges and book autocomplete |
| 2026-08-01 to 08-02 | 0.2.17 to 0.2.27 | Drag line pairs between slides, auto spacing, Parity Display, self-advancing scripture, Sunday template |
| 2026-08-03 to 08-04 | 0.2.28 to 0.2.30 | Services pulled from the web and synced live, sermon verses, audio with transport |
| 2026-08-05 to 08-09 | 0.2.31 to 0.2.46 | PDF import, YouTube, publish to web, verses from the phone, Media section |
| 2026-08-13 | 0.2.47 to 0.2.48 | Take quoted verses off the stream; master PIN |
| 2026-10-25 to 10-26 | 0.2.50 to 0.2.63 | Sermon outline, shared video background library, motion rules, smart rows |
| 2026-10-29 | 0.2.64 | Per-screen backgrounds |
| 2026-11-15 | 0.2.65 | Sermon outline split into several slides |

The history has 262 commits and many releases land hours apart.

## Features (current version)

**Content**
- Offline Telugu Bible and World English Bible (British); optional ESV fetched on demand
- Songs with a section editor, an online Telugu song source, and stanza/slide editing
- PPTX import (text and inherited backgrounds, not pixel-exact), PDF import (page images), images, video, audio, YouTube
- Free text, quick scenes, a slide composer (positioned lines), countdown and clock slides

**Service**
- Ordered items, saved as JSON; a fixed Sunday template that adds Communion on the first Sunday
- Export to PPTX, JSON or ZIP; import and merge of web "Service Builder" files

**Outputs**
- Audience screen(s) and stage display, assigned per display
- Black, Clear and Logo; web audience mirror; OBS browser-source lower third; phone remote
- No NDI, MIDI or OSC support seen in the source

**Look**
- Bundled Anek Telugu font, gradient and animated backgrounds, theme presets, text outline, auto-fit sizing
- Shared video background library with local caching and tag search

**Operation**
- Keyboard control, play/pause/seek/volume transport, auto-update

## Innovative ideas

**Content-timed scripture advance.** Each verse stays up for a time worked out from its own words: a 12 s base plus reading time at 1.5 words/s for Telugu or 2.2 for English, capped at 120 s. On bilingual slides the Telugu sets the pace, because that is what the congregation reads. The operator can Extend or Hold (`readingTime.ts`, `useVerseAutoAdvance.ts`).

**Quoted verses return to the sermon.** A verse added during the sermon is appended inside the sermon item, reads through its passage, then returns to the outline section last shown, or to the sermon card. A Bible passage added as its own section instead advances on into the service. The two auto-advance behaviours follow from where the scripture sits, with no setting to choose.

**Per-channel and per-slide broadcast control.** The audience web page, the OBS stream and the operator view each receive their own slice of the live state, and items can be suppressed from each. A single slide can override its item, so the sermon card stays off air while verses quoted under it go out (`broadcast.ts`, `broadcastUsers`/`broadcastStream`). A phone button removes the whole last quoted passage from the stream only, leaving it on the room screen.

**Two operator seats on phones.** One phone holds the "service" seat (next, previous, blackout, end) and another the "sermon" seat (put verses up, take them down). Seats are 40 s leases that free themselves if a phone dies, and a separate master PIN takes over from whoever holds one (`grey-gratis-ice/server.js`, `BroadcastMenu.tsx`). The phone resolves the reference itself and sends finished lines, one slide per verse.

**Live service sync that will not change the screen.** The service is edited on phones while the desktop runs it. The relay pushes "something changed" events, with a 60 s poll as backup, and only items that came from that web service are replaced. An update to the item currently live is held, shown as a notice, and taken once the operator moves on or applies it (`useRemoteServices.ts`, `SchedulePanel.tsx`).

**Merge by slot into a template.** A service file from the web builder is a pick-list rather than a whole order: each item carries a slot. Songs, communion song, offering song, sermon outline and clips are filed into their places in the standing Sunday order, with "Praise & Worship" cards added before each worship song (`mergeImport.ts`).

**Smart rows and a size band for lyrics.** Lines are measured in the real font; a long line is split only if the text then grows by at least 8%, preferably at a sung pause, with the transliteration split at the same word. Across one song, no slide may be more than 15% above the median size, which stops text size jumping between slides (`smartRows.ts`, `songSizing.ts`).

**Spacing first, then font size.** On the projector, auto spacing aims at a line height of 1.8 and gives the font the remaining room, backing off only when text would get too small. That spacing field is stripped from relay payloads, so phones and OBS stay compact (`useFitText.ts`, `types.ts`).

**Parity Display.** The operator can see the live slide as each of the outputs shows it. For the web outputs it loads the relay's actual served pages in iframes instead of imitating them, so the preview cannot drift from what viewers see (`ParityDisplay.tsx`).

**Bilingual-aware rules.** Telugu and its transliteration stay on the same slide. The OBS lower third picks one language by content type (Telugu for scripture, transliteration for songs), holds to two lines and strips singing marks such as repeat markers. Bible books can be found by romanised Telugu names with tolerant spelling (`translit.ts`).

**Motion background rules.** Video backgrounds play only behind songs, only on one screen the operator chooses, and never on phones, which get a still. The shared library is administered on the web and cached on each machine, so playback does not depend on church Wi-Fi (`motion.ts`, `bgLibrary.ts`).

**Countdowns that run only on air.** A countdown holds its remaining time while off screen, so it cannot expire in the schedule before it is used.

**A browser can be the presenter.** `cantica-web` can broadcast a saved service itself, with no desktop and no OBS, publishing the same frames and listening to the same remote channel (`lib/livecast.ts`). It lasts only while the page stays open.

**Session export as PowerPoint.** A hidden 1920×1080 window renders each slide with the same Stage component as the projector and captures it, giving a faithful fallback deck (`ExportHost.tsx`).

**Trade-offs.** Web, OBS and remote features depend on a hosted relay (default `grey-gratis-ice.onrender.com`, overridable by environment variable). The relay is open by default, using a random room slug and 4-digit PINs. Much of the behaviour is hard-coded to one church's liturgy and languages.

## Tech stack

**Confirmed** (repo files):
- Electron 43, React 18, TypeScript, Zustand, electron-vite / Vite, electron-builder, electron-updater
- `pdfjs-dist` for PDF; `fflate` with custom PPTX read and write code
- Main process: IPC, a `lumen-media://` protocol, a loopback HTTP server so YouTube embeds get a web origin
- Relay: Node server with SQLite, in-memory broadcast rooms, Server-Sent Events, web push, R2 media storage file (`r2.js`)
- `cantica-web`: React 19, Vite, Tailwind, PWA, Capacitor
- GitHub Actions release to GitHub Releases; Homebrew cask

**Inferred:**
- The commit volume and long explanatory comments suggest heavy AI-assisted development; the repo was not checked for a statement either way.
- Linux builds may work from source, but no release evidence shows they are tested.

## Sources

- https://github.com/gowthamrajum/lumen-presenter (README, source, commit history, `STREAMING_AND_PARITY_PLAN.md`)
- https://github.com/gowthamrajum/lumen-presenter/releases
- https://github.com/gowthamrajum/cantica-web
- https://github.com/gowthamrajum/grey-gratis-ice
- https://github.com/gowthamrajum/homebrew-lumen
- https://teluguchurchdfw.org (cited by the project; not visited)
