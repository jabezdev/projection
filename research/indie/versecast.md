# VerseCAST

VerseCAST is a mobile-only Bible and worship presenter. The whole workflow (preparing a service set, controlling it, and driving the displays) runs on an iOS or Android phone or tablet, with no PC or Mac. It is published by Maniacs s.r.o. (Slovakia) under the App Store developer name "Church Apps". The site credits blog posts to Marek Halmo. The target user is a small church (the FAQ says "under 100 attendees") run by volunteers, plus Bible-study rooms and youth groups. The app is free to download, and free for Bible presentation. A subscription or a perpetual licence is sold as in-app purchases to unlock the rest. The current store version is **1.85, "YouVersion fix", released 2026-10-22**. The app first appeared on the App Store on 2024-06-04. It is closed source. The website is [versecast.app](https://www.versecast.app).

## Development history

Only sparse data is public: the App Store lookup gives the first and latest dates, and no public changelog was found.

| When | Version | What landed |
|---|---|---|
| 2024-06-04 | first App Store release | Initial iOS listing: Bible slides via YouVersion, lyrics, announcements, Chromecast and web-browser displays |
| 2024-2026 | (not documented) | Added stage display, stream lower-third outputs, OnSong/SongBookPro import, animated themes up to 4K, monthly/yearly/perpetual pricing (dates unknown) |
| 2026-10-22 | 1.85 | "YouVersion fix": API updates, small tweaks, fix for forward/reverse verse navigation |

## Features (current version)

- **Bible**
  - Any YouVersion translation is free, a claimed 2,500+ versions in 1,750+ languages.
  - A verse is added by sharing it from the YouVersion app to VerseCAST.
  - Forward and reverse verse navigation.
  - An "automatic verse summary" is listed on the paid tier (the pricing page does not explain it).
- **Songs**
  - Import OnSong (`.backup`, `.onsong`), SongBook PRO (`.sbp`), generic ChordPro (`.cho`, `.chopro`, `.pro`) and VerseCAST's own `.vset` set files.
  - Opening a received file in the app adds its songs to the current set, and email attachments can be opened directly.
  - Song parts are colour-coded on import, and a built-in song/layout editor adjusts them with simple `..` and `.` markers.
- **Messages and media**
  - Announcement slides with a rich-text editor (header or paragraph size, colours, alignment) and a calendar picker.
  - Images.
  - Countdown timers and multiple timers.
- **Themes**
  - Animated and video-background templates.
  - The template engine auto-fits text size.
  - Output is rendered at the display's native resolution, up to 4K.
  - Theme packs are paid extras.
- **Outputs**
  - Main presentation.
  - Stage display / confidence monitor (scripture, lyrics, sermon notes, cues, private messages, timers).
  - Stream lower-third subtitle output, plain or chroma-key.
  - Secondary displays for lobby or café.
  - Each output has its own URL under Menu > Displays.
- **Connectivity**
  - Google Cast (Android TV, Chromecast, LG built-in).
  - Any device with a web browser: Samsung, Vizio and LG TV browsers, projectors, Fire Stick, Roku, Xiaomi.
- **Pricing (US)**
  - Free: Bible presentation, plus a demo that limits slide count and adds watermarks.
  - Monthly $3.49.
  - Yearly $24.99, includes the basic theme pack.
  - Perpetual $49.99, includes all themes and stream displays.
  - Themes are extra ($1.99-$4.99 each) and stream displays are $9.99 for non-perpetual users.
  - The site says prices vary by country and can drop to $0 for selected countries.

## Innovative ideas

1. **The phone is only a coordinator. The display renders.** The FAQ says "the device running VerseCAST does not render the outputs. It just commands what the receiving display should render". Each output (Chromecast receiver or browser page) draws its own slides, video backgrounds, clocks and countdowns. If WiFi drops or the phone takes a call, the screens keep rendering. This works around the usual phone-mirroring problems (latency, resolution, battery, interruptions). It also means 4K animated backgrounds need no heavy video stream from the phone.

2. **The phone hosts the output as a web page.** The main presentation is "a Web Page hosted on your device". Any browser on the same WiFi is a display: a TV browser, a projector, a spare tablet. Google Cast is only a convenient launcher for the same receiver. The result is one rendering path with two transports, which gives broad hardware compatibility (Samsung and Vizio TVs with no dongle) and "multiple displays, no setup needed".

3. **One URL per role.** Stage/confidence monitor, stream subtitles, stream subtitles with chroma key, secondary displays and the main output each have a copyable URL in Menu > Displays. The docs tell users to paste them into OBS or vMix as a browser source, or into Prism Live on a phone, and to give the phone a static IP so URLs stay stable. The stage display and the lower-third are therefore just more web outputs with no extra software. This is a lightweight alternative to NDI or capture cards for small churches.

4. **YouVersion share-sheet as the Bible input.** There is no built-in Bible database. The user taps Share on a verse in the YouVersion app and picks VerseCAST, and a themed slide appears. This gives 2,500+ translations at no licensing cost to the developer, and uses the mobile OS's native share mechanism as the "Bible search" UI. Version 1.85 is a "YouVersion fix", which suggests the app depends on YouVersion's API and share format (the dependency is also a stated risk).

5. **Song import from the band's own tools.** Rather than build a song database, it ingests the files that worship leaders already use (OnSong, SongBook PRO, ChordPro) and sends them as a set by email. "Open the file with VerseCAST" appends them to the current set. This avoids retyping lyrics and suits the volunteer-heavy workflow.

6. **Product framing: "the 5-minute Sunday set" for volunteers.** The UI is deliberately minimal ("even a 10 year old can prepare"). Prepare anywhere, present from any seat, with no desk-bound operator. It targets hardware cost ("saves up to $1000"; a roughly $50-60 Chromecast dongle is the only gear).

7. **Licensing model.** Free Bible tier, then subscription or perpetual licence through in-app purchase, with themes and stream displays as add-ons. This is unusual among worship software, which mostly uses desktop licences or per-seat SaaS.

Unverified: the hint and one search summary mention voice-activated verse pulling and AirPlay. Neither appears on the official site, FAQ or App Store text I read, so treat both as unconfirmed.

## Tech stack

**Confirmed**
- iOS and Android native-app distribution (App Store, Google Play).
- Google Cast receiver output.
- Web-page output served from the phone on the local network.
- YouVersion Bible content and API.
- Import formats: OnSong, SongBook PRO, ChordPro, `.vset`.
- Website on Squarespace.
- Requires WiFi with internet access (it does not work offline, per the FAQ).

**Inferred**
- A Cast web receiver that renders the HTML/CSS/canvas/video themes and takes commands from the phone over a local channel (probably WebSocket/HTTP). The phone acts as a server, since the receiver and the browser page share one output model.
- Probably a cross-platform mobile framework (React Native, Flutter or Capacitor); I did not verify this. The iOS app supports devices back to the iPhone 5s.
- Slides are probably data (text, theme, layout) rather than images, since the receiver does the auto-fit and animation.
- Closed source, so no source tree was reviewed.

## Sources

- https://www.versecast.app (home)
- https://www.versecast.app/pricing
- https://www.versecast.app/faq
- https://www.versecast.app/display
- https://www.versecast.app/stage-display
- https://www.versecast.app/streaming
- https://www.versecast.app/get-started
- https://itunes.apple.com/lookup?id=1693192622&entity=software (App Store metadata: v1.85, 2026-10-22, first release 2024-06-04, seller Maniacs s.r.o.)
- /home/jabez/Projects/magi/projection-rust/research/indie/_candidates.md (lead row)
