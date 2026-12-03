# U-Control

U-Control is a free, open-source church presentation system by Bruno (`brunomint`), from Brazil; all 421 commits are by that one author. One computer runs a Flask server (Windows installer, Raspberry Pi/Linux script or Docker), and operators, screens and musicians use browsers on the LAN at port 8585, with no internet needed during the service. It covers lyrics with chords, Bible, photos, video, PowerPoint, service orders, team scheduling and stage monitoring. Code is MIT (bundled Bibles carry their own licences), the interface is Portuguese and English, and the current version is **1.2.0, released 2026-11-25** (1 GitHub star when checked on 2026-12-03).

## Development history

It began as one church's Raspberry Pi system: the first commit is "baseline identical to what runs today on the Raspberry Pi". Many design notes cite problems seen in actual services.

| When | Version | What landed |
|---|---|---|
| 2026-08-05 | `v0-legacy-pi` | Existing Pi app put into git, followed by logging, tests, CI, migrations and a split into blueprints |
| 2026-08 to 2026-09 | pre-1.0 | JSON-to-SQL migration, Docker image, CSRF, print-quality chord PDFs |
| 2026-10-13 | v1.0 | New visual design, deployed on the church's Pi |
| 2026-10-21 | 1.0.0 / 1.0.1 | First public Windows installers; PC screen sharing fixes |
| 2026-10-22 | 1.0.2 / 1.0.3 | Animated PowerPoint, backup and merge, song importers, two-version Bible, Stream Deck URLs, website on screen |
| 2026-10-26 to 28 | 1.0.7 to 1.0.11 | English UI, song section order, black/white/logo screens, OpenSong import, per-musician capo |
| 2026-11-15 | 1.1.0 | Themes with video backgrounds, transitions, Holyrics theme import, announcement slides, per-screen ownership for several operators, live service order |
| 2026-11-25 | 1.2.0 | `/lite/` for old tablets, Android team app (in the repo), animated backgrounds, named slide sets and lists, faster search, OBS lower band, song title card |

## Features (current version)

**Songs and music**
- Lyrics on the audience screen, chords on the stage monitor with the next section shown
- Section order (verse, chorus, verse...) with the chorus written once; keys 1–9, C, B, P, I, F jump to sections
- Per-device transpose and capo; chord PDF printing
- Sheet music editor (VexFlow) with MusicXML import/export in the source
- Chord import from Cifra Club; YouTube or uploaded song audio
- Import from Holyrics, OpenLP/OpenLyrics, OpenSong, ChordPro and plain text

**Bible**
- Bundled openly licensed or public-domain translations (Portuguese, English, Russian, Chinese, Arabic); others can be added privately
- Reference search and two versions at once, with credit lines for CC texts

**Screens and output**
- Audience, stage monitor, OBS page, presenter view, clock, countdown, ticker
- Black, white and church-logo screens
- Themes (fonts, outline, shadow, band, position, dim), video or animated backgrounds, fade/slide/zoom transitions
- Inline lyric formatting (bold, italic, colour, size)
- Photos, video, URLs, split screen; PowerPoint with animations (via LibreOffice)
- Computer screen sharing (WebRTC); website on the projector (Windows)
- Announcement and list slides

**Planning and team**
- Service orders, calendar and team rota, PDF and WhatsApp export, calendar image export
- Multiple user accounts, action log, screen log
- Backup, plus merge-style export/import between installations

**Devices and control**
- Browser control from phone, tablet or PC; Stream Deck/Companion URL commands
- Android screen app for TVs and a separate Android team app
- `/lite/` pages for old browsers
- Windows tray app that opens full-screen windows on the second monitor

## Innovative ideas

**Per-screen ownership with "Take over".** Each output (audience, stage) has one responsible person, identified by login rather than device. Changing someone else's screen requires an explicit two-tap "Assumir" (take over); a new device starts owning nothing, and a screen is freed when its owner's devices all disconnect (`destinos.py`). The server rejects unauthorised actions and says why.

**Shared "lead" with per-screen "follow".** Choosing and advancing songs, slides, Bible and video is open to any logged-in user, last tap wins. Each screen's owner separately decides whether it follows. Following is content-aware: the stage turns lyrics into chords and does not take the Bible or video, so musicians keep their chart (`destinos.py`, 1.1.0 notes).

**Prepared content scoped per device.** Preview/release state is stored per browser, so one operator's cued item cannot be released by another with a different target-screen mode. The source records that this caused content to go to the wrong screen in the service of 2026-11-01 (`preparado.py`).

**Different slide breaks for congregation and band.** A line containing only `||` splits a section into parts on the audience screen and OBS only. The stage keeps the whole section and shows "audience 1/2", and arrows, pedal and Stream Deck step through the parts.

**Per-musician charts.** The big screen, stage monitor and each musician's phone are different renderings of one song. Transpose and capo live on the musician's device; capo was deliberately removed from the shared stage TV because one guitarist's capo would change the keyboardist's chords (`KANBAN.md`).

**Offline team app that records the web pages.** The Android "Equipe" app loads each chord page in a hidden browser and stores everything it fetched, by content hash, so shared CSS is stored once. Offline, it serves those files back, so transpose, scrolling and sheet music work without reimplementing them natively. It auto-downloads the next 15 days of services and personal playlists, and finds the church server by scanning the LAN (`docs/APP_EQUIPE.md`). Distribution was still undecided in that document.

**A second front end for 2011-era hardware.** Instead of dropping old tablets, `/lite/` serves ES5-friendly pages that poll every 1.5 s, with automatic detection by syntax support and a cookie override. It was tested on a Galaxy Tab 10.1 and an iOS 10.3.4 iPad (`docs/PLANO-LITE.md`). Its simple controller uses plain form posts and relays "next" to an open Control page.

**Screen log aligned with the sermon recording.** Every change to the public screen is logged with exact time, the literal text shown and a copy of the theme, so later song edits do not rewrite history. The "Registro da tela" page plays a locally chosen service recording beside the log to measure the screen's delay against the audio; the file is never uploaded (`registro_tela.py`).

**Who-did-what action log.** Operator actions are logged with user, device and mode, excluding passwords and lyrics. It was added after a two-operator service where the team could see what aired but not who sent it (`registro_acoes.py`).

**Web control that knows its limits.** For hardware buttons, the server runs commands it can resolve itself (blank, hide text, countdown) and forwards lyric/Bible next/previous to the last-used Control page, which knows the position, behaving like a pedal press (`blueprints/atalhos.py`).

**Website on the projector driven by DevTools Protocol.** Rather than an iframe (many sites refuse embedding), it launches real Chrome/Edge on the projector with its own persistent profile. Phone or PC controls send keys, scroll, zoom and back over CDP without stealing keyboard focus from the operator (`navegador_telao.py`). The README credits the same behaviour to Holyrics as the model.

**Animated PowerPoint as synchronised SVG players.** LibreOffice converts the deck to SVG and every screen runs its own player, with the server tracking slide and animation step. Each command carries its starting position so a lagging screen catches up first; embedded EOT fonts are extracted for both conversion and browser rendering (`blueprints/apresentacao.py`, `pptx_fontes.py`).

**Self-correcting video sync.** The server keeps only a video clock; each screen plays its own file, checks every 10 s and seeks if more than 0.5 s off, learning how much to overshoot on slow devices (`static/js/video_sync.js`). The project's to-do notes say this had only been tested with simulated delay.

**Merge-style transfer between computers.** Separate from full backup, a `.zip` package carries chosen songs, services, photos and themes with their backgrounds. Import first reports new, identical and different items and lets the user pick which side wins, remapping IDs (`blueprints/pacote.py`). It targets "prepare at home, bring to church".

**Smaller touches**
- Holyrics theme import through Holyrics' local API, with warnings for what cannot be converted.
- Animated backgrounds animate only CSS `transform` and `opacity` so a Pi or TV can composite them; star positions are seeded so preview and screen match.
- Screen ownership and stage content are saved to disk so a mid-service server restart does not reset operators.

## Tech stack

**Confirmed** (from the repository)
- Python (Dockerfile uses 3.10), Flask, Flask-SocketIO, Flask-Login, Flask-WTF, SQLAlchemy with Alembic migrations
- gunicorn `gthread`, 1 worker and 100 threads, port 8585
- Server-rendered Jinja templates with plain JavaScript, Bootstrap, jQuery, Font Awesome, VexFlow, jsPDF, html2canvas (vendored for offline use)
- LibreOffice, PyMuPDF, python-pptx, ffmpeg, yt-dlp, WeasyPrint, Pillow, pychord, zeroconf, BeautifulSoup
- Windows: pystray and PyInstaller; built by GitHub Actions
- Android team app in Kotlin with SQLite; a separate WebView screen APK
- WebRTC for screen sharing (server only relays signalling); Chrome DevTools Protocol for websites
- Multi-arch Docker image on GHCR, CasaOS compose file, pytest suite

**Inferred**
- SQLite is the server database (single-process, local-file deployment; not checked in the config).
- Single-church scale by design: much live state is in process memory and one worker is required.
- The commit pace and long explanatory comments suggest AI-assisted development; no statement confirming it was found.

## Sources

- https://github.com/brunomint/U-Control (README.md, README.en.md, KANBAN.md, docs/APP_EQUIPE.md, docs/PLANO-LITE.md, bibles/LICENSES.md, source files named above, git history)
- https://github.com/brunomint/U-Control/releases
- https://brunomint.github.io/U-Control/ and https://brunomint.github.io/U-Control/en/ (linked from the README; not separately reviewed)
- https://alternativeto.net/software/u-control/about/ (linked from the README; not reviewed)

Nothing was installed or run; behaviour described here comes from documentation and source reading.
