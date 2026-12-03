# iSingWorship

iSingWorship is a UK "virtual band" app for churches, small groups and schools: it plays licensed, section-aware backing recordings and shows the matching lyrics on a second screen. The App Store seller is Movation Productions Ltd; the privacy policy names iSingWorship Ltd (Cheadle, England), and the FAQ calls it a small not-for-profit. It runs on iOS/iPadOS, Windows, macOS and Android (direct APK; the Play Store URL tried returned 404). The app is free with preview songs; Plus is £12.99/US$16.99 a month, Essential £9.99/US$12.99, and songs can also be bought singly. The latest iOS version is 3.6.1 (2025-06-02).

**The service is closing.** The homepage says it is "planned to close at the end of February 2027", after which it will not work, even for subscribers or buyers of songs. It points users to Worship Player (The Worship Zone, footer "© Movation") and AppForWorship.

## Development history

The website lists versions and builds without dates; dates below are from the App Store.

| When | Version | What landed |
|---|---|---|
| undated | 1.6.50 | First Android build |
| undated | 1.7.110 | User pictures, auto smooth lyrics, larger default lyrics |
| 2019-06-06 | iOS | Release date of the current App Store listing |
| undated | 2.1.131 | Subscriptions |
| undated | 2.3 | Keyboard shortcuts, lyrics split by section |
| undated | 2.4.0 | Stripe, SCA, UK direct debit, 7-day grace period |
| undated | 2.4.9 | Apple Silicon, better external screen for Zoom |
| undated | 2.5.0 / 2.5.2 | Song search / lyrics in a window |
| 2022-02-14 | 3.0.0 | Talk, Soft and Full buttons; more motion backgrounds |
| undated | 3.1.0 | Genre and full-lyric search, swipe between sections |
| 2023-05-11 | 3.2.0 | Rewritten cloud sync, "Refresh all data" |
| 2023-09 | 3.3.0 / 3.4.0 | Better pitch/tempo audio / in-app song previews |
| 2025 (early) | 3.5.x | Redesign, auto-download songs, sync and audio fixes |
| 2025-06-02 | 3.6.1 | Lyric colour, fonts, backgrounds, alignment, margins |

## Features (current version)

**Playback**
- Song sections listed on the playing screen; queue, repeat, loop or skip them live.
- Toggle the main backing track and acoustic guitar with fades; lower or remove vocals.
- Transpose up to ±3 semitones, capo 0–9, tempo ±10%; "quality" or "fast" audio engine.

**Planning**
- Playlists with songs, arrangements, pauses and picture slides.
- Custom arrangements: reorder sections, edit section lyrics, mute vocal per section, save key, capo and background.
- Search by title, author, key, lyrics and genre.

**Display**
- External lyric screen over cable or AirPlay, or in a window for Zoom.
- Next-line preview, chords on operator and/or external screen, CCLI number on the display.
- Still and motion backgrounds, brightness, fonts, colours, alignment, margins.

**Account and admin**
- Cloud sync of playlists and arrangements (Plus).
- Device limits: 3, or 5 on Plus.
- Plays report to help with CCLI recording returns.

**Tier limits**
- Essential songs play the fixed default arrangement on a blue gradient, like a video.
- Arrangements, SATT, key/tempo changes, motion backgrounds and sync are Plus features. The public comparison table and FAQ do not agree on every detail.

## Innovative ideas

**1. The recording is the show timeline.** Songs are a proprietary format carrying audio stems plus lyrics, chords and section-change data. The operator drives the music, and lyrics follow with no separate slide advancing. The cost is lock-in: the files work only in this app and songs cannot be imported (FAQ).

**2. Live, non-linear section control over recorded audio.** Clicking a section queues it, clicking the current one repeats it, and clicking again loops it until another is chosen. SATT (Smooth Audio Transition Technology) is advertised as making the jumps sound natural. Sections that would transition badly are greyed out, so the UI prevents musical mistakes.

**3. Intent buttons for the moment in the service.** Talk, Soft and Full (3.0.0), and the guide's "Soft Break Down", let a leader drop the band under a prayer or reading and bring it back. They express what the leader wants, not mixer settings. The exact audio behaviour of each button is not documented on the pages read.

**4. Live musicians can replace parts of the band.** Muting the recorded acoustic guitar or vocal lets a player or singer fill that role, so one library serves churches with no musicians and churches with a few.

**5. Arrangements change audio and text together.** One saved object holds section order, key, capo, background, edited lyrics (for example a translation) and per-section vocal mute. Turning the vocal off where words differ avoids a clash between recording and screen.

**6. Chords double as a rehearsal view.** Chords can show only to the operator or also on the external screen, and follow the capo setting.

**7. Licensing built into the workflow.** The library's recordings are cleared for streaming under CCLI Streaming Plus, the CCLI number is set for projection, and a plays report supports recording-usage returns.

**8. Built to coexist with other software.** Official instructions cover running it beside PowerPoint on an extended display, with "Show screen: Always", and windowed lyrics for Zoom. It acts as a song layer, not a whole-service presenter.

**Not found:** phone or tablet remote, NDI or stream overlays, AI features, Bible display, or multi-user collaboration.

**Lesson:** server-dependent, app-locked content means purchased songs stop working when the service closes.

## Tech stack

**Confirmed**
- Native-installed apps: MSI (Windows, with a 64-bit build), PKG (macOS, Apple Silicon support), APK (Android), App Store (iOS 9+, about 8.5 MB, bundle `com.isingworship.app03`).
- Proprietary SATT audio format; selectable pitch/tempo engines; "advanced buffering" option.
- A local database, and server accounts with session limits and playlist/arrangement sync.
- Stripe payments; Google Analytics and Flurry (privacy policy); AirPlay mirroring.

**Inferred**
- One shared cross-platform codebase, from matching version numbers and features across platforms. The framework is not identified.
- Stems are mixed in real time on the device, from the part toggles and local downloads.

**Caution:** the GitHub repository `jack201819/isingworship-releases` shows no link to the publisher, resolves to a page about another product ("Lamplight") and ships unsigned Windows installers. Treat it as unofficial; it was not used here.

## Sources

- https://www.isingworship.com/
- https://www.isingworship.com/download
- https://www.isingworship.com/update
- https://www.isingworship.com/features
- https://www.isingworship.com/faq
- https://www.isingworship.com/support
- https://www.isingworship.com/userGuide
- https://www.isingworship.com/using
- https://www.isingworship.com/usingPC
- https://www.isingworship.com/streaming
- https://www.isingworship.com/youTube
- https://www.isingworship.com/ccliReporting
- https://www.isingworship.com/appPrivacyPolicy.htm
- https://apps.apple.com/gb/app/isingworship/id1433953615
- https://itunes.apple.com/search?term=isingworship&entity=software&country=gb
- https://theworshipzone.com/isingworship

Web pages were read through a summarising fetch tool, so quoted wording should be checked before reuse. The bare `isingworship.com` address failed with an expired certificate; `www.isingworship.com` loaded.
