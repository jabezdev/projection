# ZionCast

ZionCast is a free church presentation and live-video desktop app by GitHub user `GreatDev14` (credited in the package as "ZionCast Team"), built with Electron and plain JavaScript. It targets Windows 10/11 and Linux and pitches itself as a "modern OpenLP alternative". The licence is unclear: `package.json` says MIT, the website says GPL v3, and the repository has no LICENSE or README file. The current version is v1.7.7 (2026-12-02). The repository was created on 2026-10-26 (UTC), so the whole history spans about five weeks; at the time of research it had 0 stars, 0 forks and single-digit downloads per release asset. This profile comes from reading the source, release notes and website; the app was not run.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-10-27 | initial commit | Desktop app and product website together; disk persistence |
| 2026-10-31 to 11-04 | up to v1.1.0 | Audience dimmer with 200% boost, themes, update checker, YouTube, multi-camera, Wi-Fi phone remote |
| 2026-11-05 to 11-07 | up to v1.2.x | Stage display, countdown, dual-Bible compare, ambient pads, phone Bible lookup, private preacher notes |
| 2026-11-07 to 11-08 | v1.3.0–1.3.5 | Phone order of service, Scripture phrase search, focus-loss fixes, Nigerian worship pads |
| 2026-11-12 to 11-14 | v1.3.6–1.4.4 | Camera Studio rebuilt several times; media audio and playback fixes |
| 2026-11-17 | v1.5.0–1.7.0 | Google Meet crew comms, director cues, built-in wireless phone cameras |
| 2026-11-22 to 11-25 | v1.7.1–1.7.3 | Two-way crew mic, A/B camera crossfade, multi-phone slots, zoom, audio console, broadcast clock |
| 2026-11-28 to 11-30 | v1.7.4–1.7.6 | Watermark, stabilizer, motion backgrounds, Scripture research, camera watchdogs |
| 2026-12-02 | v1.7.7 | TV recorder, praise loops and worship mixes, zero-key online lyric search |

## Features (current version)

**Presentation**
- Three-panel layout: library, operator preview and live output, order of service. Single click previews; Go Live or double click projects.
- Songs with section tags, OpenLP/plain-text paste import, custom announcement slides, images, video and YouTube.
- Blackout, clear text and theme-only keys; live font, size, colour, outline and shadow controls.
- Alert banners with quick-fill templates, layouts and auto-dismiss; countdown timer with corner placement; sanctuary clock.

**Bible**
- Bundled offline KJV, RSV and GNT JSON, dual-version compare, reference lookup, phrase and topic search.

**Backgrounds and themes**
- Procedural canvas motion backgrounds, uploaded images and video loops, custom theme builder with scrim dimmer.

**Cameras and crew**
- USB, HDMI capture and virtual webcams; phones as wireless cameras in four slots; camera full screen or behind lyrics.
- Zoom, anti-shake, watermark/bug editor, director cues, talkback and crew mic, Google Meet launcher.

**Remote, stage and stream**
- Browser phone remote with QR code: slides, order of service, Bible, alerts.
- `/stage` confidence page and `/lower-thirds` transparent overlay for OBS/vMix.

**Audio and recording**
- Synthesised ambient pads by key; YouTube-based instrumentals, praise loops and mixes; output device selection.
- Records the audience output with a chosen mic or mixer input.

## Innovative ideas

1. **Phones as cameras with no companion app.** The phone scans a QR code, opens a web page and streams by WebRTC into the presenter, so camera and lyrics need no OBS or NDI. There are two modes: a default relay through the public vdo.ninja service (brief internet handshake), and an offline mode where the app serves `/cam` over HTTPS with a `node-forge` CA that phones can download (`remote-server.js`, v1.7.0).

2. **Camera operator page doubles as intercom.** The same phone page shows an on-air tally and flashing director cues with an acknowledge button, with preset cues such as Hold Steady, Zoom In and Focus Choir (v1.6.2, v1.7.0). Talkback to the operator's earpiece and a crew mic back to the desk were added in v1.7.1. The cues therefore need no separate comms product.

3. **Camera processing inside the presenter.** A small electronic stabilizer tracks luminance on a 96×54 analysis frame and applies a clamped CSS transform with overscan, so black edges never show (`camera-stabilizer.js`). Zoom is synced between the phone, desk preview and TV, and a draggable watermark/bug can be applied to cameras only or to slides too.

4. **Camera cutover that never flashes the theme.** The output keeps two video layers, pre-warms the standby one, crossfades, and defers clearing text or changing the scrim until the first decoded frame is visible (`display.js`, v1.7.3). Watchdogs retry an unanswered WebRTC offer after 6 s and restart frozen streams.

5. **Recording the projector output itself.** The recorder asks Chromium for the audience window's compositor source (`getMediaSourceId`, tab capture), so it captures lyrics, cameras, banners and clock without desktop capture, cursor or overlapping windows. Chunks are written to disk every second so long services survive a crash and do not accumulate in RAM (v1.7.7).

6. **Offline Scripture "research" without AI services.** `bible-search-engine.js` combines a stemmer for modern and KJV endings, hand-built synonym groups, curated topical verse clusters, proximity scoring and highlighting. Topic chips such as Faith or Healing return ranked verses fully offline, indexed lazily in memory.

7. **Brightness above 100%.** One toolbar slider runs 0–200%: below 100 it is a dimmer overlay, above 100 it applies brightness, contrast and saturation filters to rescue dark cameras or footage on a weak TV. Hardware video overlay is left untouched until boost exceeds 115%.

8. **Blurred side-fill for flyers.** Images that are not 16:9, such as portrait church flyers, are shown sharp and centred over a stretched, softly blurred copy of themselves (v1.7.5). The countdown timer can likewise be tucked into a corner so it does not cover a flyer.

9. **Built-in musician's backing.** A WebAudio synth plays sustained pads per key with selectable textures and octave, alongside a console of curated instrumental, praise-loop and worship-mix tracks aimed at Nigerian churches. The curated tracks are YouTube IDs played through a local embed page, so they need internet; the track entries also carry chord data for synthesised playback.

10. **Private messages to the stage only.** From the phone remote or desk, presets like "5 Mins Left" or "Wrap Up" appear on the `/stage` page and never on the audience output (v1.2.0).

11. **Network trouble handled as a feature.** The app detects changed Wi-Fi/hotspot addresses, refreshes the QR code and certificate SANs, and offers a one-click Windows Firewall repair that runs `netsh` rules for ports 3000–3020 and 3443–3453 (v1.4.3, v1.7.2).

12. **Zero-key online lyric import.** Song search queries the open LRCLIB API, strips timestamps, keeps section headers if present and otherwise chunks long stanzas into four-line slides, with Preview, add to library, or add and go live (v1.7.7). An optional Brave Search key is stored encrypted with Electron `safeStorage`. Fetched songs carry an empty CCLI field, so licensing is left to the user.

**Weak points seen in the source**
- The remote server listens on `0.0.0.0` with `Access-Control-Allow-Origin: *`, accepts actions even by GET, and no PIN or token check turned up in a keyword search.
- The website's Google "Sign In" is a mock that saves a hard-coded user to `localStorage`.
- Very large single files (`renderer.js` about 468 KB, `remote-server.js` about 209 KB with phone pages inline) and no tests or CI seen.

## Tech stack

**Confirmed**
- Electron ^33.4.11 and electron-builder ^25.1.8; vanilla JavaScript, HTML, CSS; `contextIsolation` on and `nodeIntegration` off.
- Runtime dependencies: only `node-forge` and `qrcode`.
- Node `http`/`https` server with Server-Sent Events for remote status and camera signalling; WebRTC for cameras (empty ICE server list in offline mode).
- Electron IPC between desk and audience window, `BroadcastChannel` fallback and camera relay.
- Canvas 2D motion backgrounds; WebAudio synth; MediaRecorder-style chunked recording.
- Persistence in a single `zioncast_database.json` in userData, mirrored to `localStorage`.
- External services: vdo.ninja, YouTube, LRCLIB, Brave Search (optional), Google Meet, GitHub releases for updates.
- Packaging: NSIS and portable Windows builds, AppImage/deb targets (recent releases attach Windows assets only; v1.7.7 only the installer). Website on Vercel.

**Inferred**
- The pace (34 version tags in about five weeks) and the code style suggest heavy AI-assisted development.
- Primary audience is likely Nigerian churches, given the instrumentals, loops and release naming.
- Primarily developed and tested on Windows (firewall, `netstat` and Win32 focus workarounds).

## Sources

- https://github.com/GreatDev14/ZionCast (source, commit history, tags; v1.7.7)
- https://github.com/GreatDev14/ZionCast/releases
- https://github.com/GreatDev14/ZionCast/releases/tag/v1.7.7
- https://github.com/GreatDev14/ZionCast/releases/tag/v1.7.3
- https://github.com/GreatDev14/ZionCast/releases/tag/v1.7.0
- https://github.com/GreatDev14/ZionCast/releases/tag/v1.2.0
- https://zioncast.vercel.app
