# WorshipStorm Projector (Plus & Classic)

WorshipStorm Projector is a commercial, closed-source presenter from kadosh3, llc (USA) that works only with Planning Center Services: it reads the church's plans, songs, arrangements and media instead of keeping its own library. **Classic** (formerly "WorshipStorm Projector", on the App Store since 2019-03-24) runs on iPhone, iPad and Mac, and also lists on visionOS. **Plus** (2026) is a rebuilt engine for iPhone, iPad, Android and any browser. A third app, **Viewer**, is a free web page that shows lyrics on congregants' phones.

Price: $6.99/month or $71.99/year, one subscription per Planning Center organization. Plus has a permanent free presenting tier; Classic needs a subscription after a 30-day trial. Current versions: Plus 2026.1.2 (2026-12-02, an iOS-only fix; Android and web stay on 2026.1.1) and Classic 2026.0.2 (2026-08-27). The UI language listed on the App Store is English.

## Development history

| When | Version | What landed |
|---|---|---|
| 2019-03-24 | (original) | First App Store release of WorshipStorm Projector. |
| 2023-05 | Classic 2023.0.0 | ALL CAPS layout option, tap-to-show-immediately option, layout edits update every slide using them. |
| 2024-02 | Classic 2024.0.0 | Listed on visionOS; Mac and iPad fixes. |
| 2024-10 | Classic 2024.1.0 | Automatic service countdown from the plan's service time. |
| 2025-04 | Classic 2025.0.0 | Price $4.99 to $6.99/month plus annual; any Planning Center user may subscribe; 28-day grace period. |
| 2026-07 | Classic 2026.0.0 | Renamed "Projector Classic" to make room for Plus and Viewer. |
| 2026-08-10 | Plus 2026.0.0 | Browser app, free tier, Sessions, Viewer broadcast, web-managed subscriptions. |
| 2026-08-26 | Plus 2026.0.1 | iPhone/iPad and Android apps. |
| 2026-10-23 | Plus 2026.1.0 | Universal vs Device fonts, text-fitting fixes, Sessions connection fixes. |
| 2026-11-03 | Plus 2026.1.1 | Sequence editing fixes, "Session paused" for dead broadcasts, org-wide logo fixes. |
| 2026-12-02 | Plus 2026.1.2 | Restores separate AirPlay/HDMI output on iOS 27 (it had fallen back to mirroring). |

Classic is still maintained, but the vendor says new work happens in Plus.

## Features (current version, Plus unless noted)

**Planning Center**
- Sign in, open a plan, and slides are built from song lyrics in the arrangement's sequence, plus one for each item with media.
- Edit lyrics and chords (written back to Planning Center), slide breaks (drag markers) and sequences (this item, or also the arrangement).
- Quick Song adds any library song as the next item mid-service, prefixed `{QS}`.
- A warning icon marks arrangements that have no lyrics.

**Operating**
- Slide grid; a tap goes live at once. Green border marks the live slide, blue the next. The preview is a monitor of the output, not a staging area. (Classic by default queues a tapped slide as "Next Up".)
- Logo and Black buttons, keyboard, Bluetooth pedals, swipe on touch devices.
- Service countdown; text or number alerts (for example paging a parent) in any of nine positions with none, black or white backing.
- Per-item slide looping with a timed advance. Classic can also play an Apple Music/iTunes playlist over looping slides.

**Slides and media**
- 5 built-in layouts; unlimited custom layouts per service type with a "Preferred Layout" default (font, color, shadow, spacing, lines per slide, text box).
- Image and video backgrounds, audio, PDF or ZIP slideshows, direct download links, YouTube and other streaming links.
- Custom slides for scripture, announcements and video; 16:9 or 4:3.
- PowerPoint/Keynote are not imported directly: export to PDF or zipped images.

**Outputs and devices**
- HDMI or AirPlay external display with controls kept on the device; Android over cable; browser output in a separate window.
- Confidence view: current lyrics plus the first line of the next stanza (browser window, or a second device over Sessions).
- Sessions: one host, several clients, each choosing Mirror or Confidence.
- Viewer broadcast to congregants' phones by QR or six-character code.

**Free vs Premium**
- Free: browsing, presenting, built-in layouts, already-attached media, external output, offline use.
- Premium: all editing, custom layouts, attaching media, Quick Song, looping, Sessions, Viewer, in-app support.

## Innovative ideas

**The plan is the library.** There is no song database, import step or playlist builder; the Planning Center plan is the show file, and edits go back to it. Layout choice, background and sequence live on the plan item or service type, so every device sees them. The cost is hard lock-in: the projector apps cannot be used without a Planning Center account.

**Permission-aware editing with a local-only fallback.** Planning Center roles decide what can be saved. A user without edit rights can still change a sequence, slide breaks, layout or background; the app applies it on that device only and says it will be lost on reload. This lets a volunteer fix this Sunday's screen without touching the shared plan. Org-wide actions such as the logo are gated by role "on our servers as well as in the app".

**Free tier cut along "look vs change".** Screens for sequences, slide breaks and custom slides open read-only, and locked controls stay visible. A planner prepares in Planning Center and a volunteer runs the whole service free, offline included. This is a clear split between the preparing and operating roles.

**Sessions with two transports and per-client display mode.** The host picks Direct (same network) or Relay (premium, cross-network or cellular, capped per organization); clients follow the host's choice automatically. Each client picks Mirror or Confidence itself, so any spare phone, tablet or browser becomes a stage monitor. A color code (green, orange, red, blue) shows each device's role, and the panel has Retry Join, Reset Transports, transport-health diagnostics and a protocol override (Auto, WebRTC, Pusher).

**Classic's ad-hoc sync and handoff.** Classic Sessions work over Wi-Fi or Bluetooth within about 30 feet, with no router needed, and the master can let a client take control. Plus's documentation describes follow-only clients.

**Congregant Viewer with read-ahead.** Phones show words only (no video or backgrounds), with no app or account. A reader can browse every lyric section of the whole service ("Section 12 / 30") without affecting anyone; "Return to live" gets a dot when the service has moved on, and the phone snaps back only when the song changes or words are edited. Followers can pass the code to their neighbor from their own phone.

**Broadcast lifecycle designed for failure.** Codes are new every broadcast, avoid the characters O, I, 0 and 1, and die on stop. After about 90 seconds without the presenter, phones show "Session paused" rather than a frozen slide as if live; reopening the app ends a broadcast left running.

**Universal vs Device fonts as an explicit choice.** 18 bundled font families (including Arabic and Hebrew) render and break lines identically on every platform; device fonts are the alternative. When a layout's font is missing, the plan item is marked, the app names the font, and substitutes without rewriting the layout. Legacy Apple-font layouts map to the closest bundled font. This treats cross-device line-break drift as a visible, first-class problem.

**Browser as a real multi-monitor presenter.** The web build opens separate output and confidence windows, can request the installed-font list in Chrome/Edge, installs as a PWA and reopens offline on a cached plan. The confidence window shows a still instead of playing video or YouTube, so a second copy of the audio is never heard.

**Org-scoped logo and subscription.** The logo is set app-wide or per service type (service type wins) and syncs to every device. The new billing ties the subscription to a Planning Center user rather than an Apple ID, after what the vendor calls its most common support confusion in seven years; legacy App Store subscriptions are honored in Plus.

**Text-authored custom slides (Classic, experimental).** Keywords such as `>>CUSTOM-SLIDES` typed into a plan item's Details on the Planning Center website are turned into custom slides when the plan first loads. It moves slide authoring to the planner's web page without any API for custom slides. It is off by default, per device.

**Honest offline behavior.** A small Offline badge, a message naming the exact action that needed the network, download progress per plan, item and background, and resumption on reconnect. The Viewer refuses to start offline rather than show a code that cannot work.

**Not found:** no AI features, Bible database or lookup, CCLI reporting, NDI or lower-third output, or preview/staging step in Plus was found in the pages read. Android casting only mirrors, with a full-screen preview as a workaround.

## Tech stack

**Confirmed** (from the shipped web bundle at projectorplus.worshipstorm.com, vendor docs and store listings)
- Plus: Expo / React Native with react-native-web and Expo Router; one codebase's web build is served as a PWA with a service worker.
- Firebase: Auth (custom tokens), Firestore, Realtime Database. Viewer broadcasts are written as revisioned documents under `viewer-sessions/{id}/snapshots` with expiry times.
- Sessions: WebRTC (Google STUN servers, optional TURN, Realtime Database handle in the adapter) and a Pusher 8.5.0 adapter using presence channels per organization and session.
- A "token broker" service on Google Cloud Run handles Planning Center OAuth exchange and refresh and Pusher channel authorization.
- Planning Center API; OAuth scopes `people` and `services`.
- PDF rendering on the web via pdf.js 3.11.174 loaded from cdnjs.
- Web output windows communicate over BroadcastChannel; the Window Management API (`getScreenDetails`) is used.
- Bundled fonts via `@expo-google-fonts` packages (Inter, Lato, Arimo, Tinos, Cinzel, Noto Sans Arabic/Hebrew and others).
- Billing: Stripe through Link as merchant of record; RevenueCat configuration for legacy App Store subscriptions.
- Minimums: iOS/iPadOS 15.1 and Android 7.0 (Plus); iOS 15.6 on the current Classic listing. Marketing site is built with Astro.

**Inferred**
- The Pusher transport is what the UI calls "Relay", and WebRTC is mainly "Direct"; the docs do not state the mapping.
- Plus "Direct" probably still needs internet for signalling, given the Firebase dependency and that Sessions are listed as needing a connection.
- Classic is a native Apple app; its Wi-Fi/Bluetooth sync suggests Apple's MultipeerConnectivity. Its source and binary were not examined.
- No public source repository was found.

## Sources

- https://apps.apple.com/us/app/worshipstorm-projector-plus/id6761730242
- https://apps.apple.com/us/app/worshipstorm-projector-classic/id1447650366
- https://itunes.apple.com/lookup?id=6761730242 and https://itunes.apple.com/lookup?id=1447650366
- https://play.google.com/store/apps/details?id=com.worshipstorm.projectorplus
- https://worshipstorm.com/ , /projector-plus/ , /projector-classic/ , /viewer/ , /about/ , /faq/ , /changelog/
- https://worshipstorm.com/help/projector-plus/ (Sessions, confidence screen, fonts, layouts, slide breaks, sequences, external display, offline, free vs premium, Viewer, logo, browser, 2026.1.0 notes)
- https://worshipstorm.com/help/projector-classic/ (Sessions, Custom Slide Auto-Create, visionOS, 2024.0.0 notes)
- https://worshipstorm.com/help/viewer/ (reading ahead, privacy policy)
- https://projectorplus.worshipstorm.com (web app bundle, inspected 2026-12-03)
