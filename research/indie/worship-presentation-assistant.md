# Worship Presentation Assistant

Worship Presentation Assistant (WPA) is free, open-source worship presentation software by GitHub user `semiromest` (package author and licence holder "IPCA"; country not stated, but the docs are written in Turkish and the UI lists Türkçe first). It is an Electron desktop app with a separate browser build. Licence: MIT. Price: free. Installers are published for Windows (NSIS `.exe`, unsigned) and macOS (DMG and ZIP, x64 and arm64). Linux has no installer: the README says the release workflow does not produce one, so the repo's "Linux" platform tag only means the source has some Linux support. A web app and project website are on GitHub Pages. The repository was created 2026-06-23; the first release is v1.0.0 (2026-06-24); the current version is v1.4.39 (2026-11-24), about 29 releases and about 106 commits, with 3 stars at last check. It is essentially a one-person project that moves very fast and ships heavy extras (captions, OCR, NDI, YouTube music, Canva) alongside the basics.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-06-24 | 1.0.0 | First release (no notes). |
| 2026-08-13 to 08-20 | 1.3.3 to 1.3.20 | Burst of patch releases (changelog links only). |
| 2026-08-20 | 1.4.0 | Start of the 1.4 line; 1.4.x runs to the present. |
| 2026-09 to 10 | 1.4.2 to 1.4.25 | About one patch release a week (changelog links only). |
| 2026-11-12 | 1.4.33 | Compact slide editor, full-width countdown, Canva and Google Slides import (the only release with written notes, from pull request #1 by the owner). |
| 2026-11-24 | 1.4.39 | Latest at time of research. |

GitHub release notes are almost always only "Full Changelog" compare links, so the history above is reconstructed from tags and dates. Features that the README documents but no release names (preparation check, generated backgrounds, guided practice, music, Arabic locale) arrived inside the 1.4.x patch stream.

## Features (current version)

- **Slides and editing**: slide workspace with live preview and broadcast controls; canvas editor with layers, rotate/resize, snap guides, undo/redo; sections and slide grouping; `Alt+Enter` splits a slide into parts; multi-select, duplicate, reorder; per-slide transitions (fade, slide, zoom, blur, flip; 150-800 ms).
- **Content**: Bible from an online API or imported Zefania XML; hymns imported as folders of XML lyric files and auto-split into parts; media library of images and video with loop slides; countdown slides; live window/screen capture slide; QR-code slide; optional church-logo watermark on hymn and scripture slides.
- **Music**: search by song name or paste a YouTube link, add as a music slide or attach to a slide, autoplay on going live, download tracks for offline use (not embedded in project files).
- **Backgrounds**: generated gradients with palettes and optional Flow, Aurora, Waves and Fog animation, saved to a named library and applied to selected text slides.
- **Output**: fullscreen projection window; multiple outputs, each follow-live, manual, or stage/confidence monitor, with per-output blackout; `B` black, `M` mute, `Esc` close; NDI program output with audio mix (in source; not in the README feature list).
- **Remote and sharing**: phone remote over LAN via QR (next/previous, jump, black, live preview); read-only phone view of the live slide or live captions; optional Cloudflare Tunnel for access outside the LAN.
- **Live captions**: Soniox speech-to-text from a microphone with multi-language translation, shown on a slide or shared to phones; spoken words can drive slide following.
- **Files and cloud**: `.gpres` project files; PowerPoint import (`.pptx`, `.pptm`) and `.pptx` export; Google Drive open/save; Canva design search and import; calendar of services; auto-save with retention (1 day to forever); in-app updater from GitHub Releases.
- **Support**: five documented UI languages (Türkçe, English, Español, Deutsch, 한국어) plus an Arabic locale folder in source; searchable settings; shortcut cheatsheet (`?`); guided practice mode.
- **Web app**: shares the renderer; live output in separate browser windows, `.gpres` open/save, offline after first visit (PWA). Desktop-only: PowerPoint import, captions, YouTube music, phone remote/sharing, updates.

## Innovative ideas

- **Speech-driven slide following (`slideMatcher.ts`)**. While the speaker talks, a Soniox transcript is matched against the deck's text so the live slide can follow what is being said, with no operator. The matcher is a purpose-built engine: a 14-word rolling context with exponential recency decay, a "hot window" for the newest words, a prefix fast-path that switches slides on the opening phrase of a line, an inverted index to prune candidates, and O(k) top-2 selection, with Turkish character folding. Evidence: the source header, `test:matcher` and `test:stt` scripts. Hymns and scripture are exactly the content a sermon or song reader quotes, so this is a real fit.
- **Live translated captions as a slide**. The same STT session can translate into several target languages and be dropped onto a slide or sent to phones by QR. Most worship software leaves translation to a separate tool or human; here it is a first-class slide and a share channel. It depends on a paid third-party API (Soniox key stored locally).
- **Translate text inside images**. `imageTranslate.ts` runs OCR (Tesseract.js) over a library image, translates the paragraphs (anylang, Google free endpoints), inpaints the original text away with OpenCV (Telea), redraws the translation into the same boxes, and stores the result as a new content-addressed file with an undo step. This lets a team localise a slide or poster that was only supplied as a picture. It is unusual for any presenter app.
- **Preparation check**. Before the service, the app scans for missing or unreachable media, unavailable fonts, measured text overflow, empty slides, online resources and adjacent duplicate slides, shows slide badges and a report, and never blocks going live. It is a pre-flight list built into the editor rather than left to a rehearsal.
- **Guided practice in an isolated profile**. A ten-section interactive tutorial runs in a separate window and a separate profile with sample content and real editing actions; live output, captions and sharing are disabled and the normal library cannot be touched (docs on practice isolation, `practiceWorkspace.ts`, packaged E2E "practice gate" test). Volunteers can learn the tool without risking a real service file.
- **Content-addressed media with a ZIP project format**. Media is stored by hash and referenced from presentations, so undo history and autosaves do not duplicate bytes; `.gpres` is a ZIP of presentation JSON plus embedded local media, with atomic writes and legacy-JSON fallback. The reliability suite covers atomic files and preview caches.
- **Phone remote with a persistent token**. The LAN remote embeds a long random token in the QR URL and sets an HttpOnly, SameSite=Strict cookie lasting about 400 days, persisted so a home-screen bookmark survives restarts and no one else on the Wi-Fi can drive the show. A firewall-diagnostics module helps when the phone cannot connect. This is a more careful remote than typical.
- **One renderer for desktop and PWA**. The browser build reuses the presentation renderer, supports multiple output windows and offline caching, so a church with only a laptop and a browser still gets a working version.
- **Canva and Google Slides as inputs**. A Cloudflare Worker broker does the Canva OAuth exchange (no database), letting the app search a user's designs and import them; Google Drive stores `.gpres` files. This leans on where design-minded volunteers already work.
- **Process split for responsiveness**. PPTX import, gradient rendering and thumbnails run in separate utility/worker processes (`heavyWorker`, `gradientWorker`, `pptxImportWorker`), with a performance monitor and benchmarks, and an output NDI sender worker that restarts at most three times a minute. This favours a smooth operator window despite heavy features.
- **Process discipline for a solo project**. A single release gate (locales, fonts, typecheck, unit tests, Electron E2E), a locale checker that validates key families and variable contracts across languages, a glossary table in `docs/localization.md`, and pinned dead-code analysis (Fallow) are all part of the repo, which is uncommon for an app this young and small.

## Tech stack

**Confirmed** (README, `package.json`, source tree):
- Electron 43, React 18, TypeScript, Vite 5 with `vite-plugin-electron`, Tailwind CSS 3, Zustand, i18next, `lucide-react`, `motion`.
- Packaging with `electron-builder` 26 and `electron-updater` from GitHub Releases; Node 22 in CI; GitHub Actions release workflow; Git LFS for large assets; `patch-package`.
- Phone remote and sharing: Node HTTP server plus `ws` WebSocket; `qrcode`; optional Cloudflare Tunnel (`cloudflared` binary) and a localtunnel service.
- Files and media: `adm-zip` (`.gpres`), `pptx-glimpse` and `pptxgenjs` (PowerPoint), `pdfjs-dist`, `sharp`, `@napi-rs/canvas`, `mediabunny`; vendored fonts (about 40 families) checked by script.
- Captions and AI-ish: `@soniox/node`; `tesseract.js`, `@techstark/opencv-js`, `anylang`.
- Music: `youtubei.js`, `googlevideo`, `bgutils-js`.
- Output: `grandi` (NDI) in an NDI worker thread with audio mixer and alpha handling.
- Cloud: `@googleapis/drive`, Canva OAuth worker on Cloudflare Workers.
- Tests: Playwright, `tsx --test`, many focused suites; `react-joyride` for the tour.

**Inferred**: no database; state is JSON files in `userData`; the web build lives in `web/` and is deployed to GitHub Pages; `uisfx` provides interface sound effects; the YouTube path uses unofficial APIs and so may be fragile.

## Sources

- https://github.com/semiromest/Worship-Presentation-Assistant
- https://github.com/semiromest/Worship-Presentation-Assistant/releases
- https://api.github.com/repos/semiromest/Worship-Presentation-Assistant (created date, licence)
- https://api.github.com/repos/semiromest/Worship-Presentation-Assistant/releases (tag dates)
- https://raw.githubusercontent.com/semiromest/Worship-Presentation-Assistant/master/package.json
- https://github.com/semiromest/Worship-Presentation-Assistant/blob/master/src/renderer/stt/slideMatcher.ts
- https://github.com/semiromest/Worship-Presentation-Assistant/blob/master/src/main/imageTranslate.ts
- https://github.com/semiromest/Worship-Presentation-Assistant/blob/master/src/main/remoteAuth.ts
- https://github.com/semiromest/Worship-Presentation-Assistant/blob/master/integrations/canva/README.md
- https://semiromest.github.io/Worship-Presentation-Assistant/ (website, listed in README; not fetched)
