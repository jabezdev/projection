# CueWorship Slides

CueWorship Slides is the lyrics and slides half of **CueWorship**, a commercial SaaS suite for church worship teams from **CueWorship LLC** (Utah, US; founder Sam Crowell). The other half is **CueWorship Stage**, a real-time collaborative digital music stand. Slides puts lyrics, sermon slides and videos on every screen in the room, and follows the band's setlist as the leader moves through Stage. It is **not** an open-source product and **not** an iOS-only native app. The candidates row said "iOS / iPadOS native mobile presenter" with v1.0 on the App Store on 2026-11-24. The website instead describes Slides as running from a **Mac app** (Apple silicon, macOS 12+, "Now on Mac") or **from a phone**, with output to **TVs and laptops through a browser display page**. The App Store listing could not be verified from here (the search page is JS-rendered), and no source repository was found. Price is "free while in beta", then subscription tiers (Team $14/mo founding, $19 regular, up to Church $44/$59 and Campus $74/$99). **Slides is included in every plan, with no limit on screens.** Last site update seen: 2026-11-29. Version numbers are not published.

## Development history

Only website evidence exists. There is no changelog or public repo.

| When | Version | What landed |
|---|---|---|
| 2026 (undated) | Stage beta | Web app and iPhone/iPad/Android apps for live charts, markup and page-turn sync (the site JSON-LD describes a "web app" for browser on any device). |
| 2026-11-24 | v1.0 (per `_candidates.md`, unverified) | Reported App Store release. |
| By 2026-11-29 | Slides "now on Mac" | Mac app: multi-display output, Go live to YouTube, offline-tolerant. |
| Planned | n/a | Canva designs import ("coming soon"). |

## Features (current version)

- **Service building**
  - Reusable standard service template: countdown, welcome, giving, goodbye.
  - Each week the band's songs drop into place from the setlist, and you add the sermon.
  - Setlist comes from Stage or from Planning Center Services.
- **Content**
  - Lyrics pulled from Planning Center, or taken straight off a PDF chart.
  - Sermon decks as PDF. PowerPoint and Keynote are saved as PDF first.
  - Images and videos, including countdown videos.
  - Motion backgrounds assigned per song. Clearing the words leaves the background moving.
- **Output**
  - Pair any TV, smart TV, Fire TV or laptop by opening a display page and typing a code into Displays. No HDMI run is needed.
  - Mac app drives a projector and TVs from one window.
  - Go live to YouTube from the Mac app, mixing soundboard audio with the camera or slides. No OBS.
- **Control**
  - Run the whole service from a phone: tap a slide and it goes live.
  - Follow-the-band mode: Stage song changes move the lyrics.
- **Offline**
  - The Mac carries on if the internet drops and catches up afterwards.
- **Account and sync (shared with Stage)**
  - One login across the suite. Guest links need no account.
  - CCLI usage report and Planning Center import.
  - Live sessions, shared markup, transposition and Nashville numbers (Stage side).

## Innovative ideas

1. **Slides driven by the band's own stand.** The lyric screens follow the worship leader's setlist and song changes made in Stage. Typical presenters need a separate operator who advances slides. Here the music-stand app is the source of truth, and the operator follows. Evidence: site copy "When the leader moves to the next song in Stage, the lyrics move with them. Change the setlist in Stage and Slides updates."

2. **One setlist, two products, one account.** Planning happens once, in Stage or Planning Center, and Slides builds the service from it. A weekly template (countdown, welcome, giving) is fixed, and only the songs and sermon vary. This is a data-model choice: the service is a template with slots filled by the setlist, instead of a hand-assembled playlist. Evidence: the Slides page "Set up your standard service once… each week the band's songs land in place by themselves".

3. **Code-paired browser displays.** A TV opens a display page and the operator types the TV's code into a Displays screen. This replaces HDMI/NDI/extended-desktop setups, and any smart TV, Fire TV or laptop browser becomes an output. It implies a cloud relay with the display as a thin web client. Evidence: Slides page "Pair a TV with a code. No HDMI runs across the room."

4. **Phone as the full operator surface.** The phone runs the whole service (tap a slide and it is on the screens). This is a real production controller, not a thin remote with next/previous buttons. It follows from the cloud-relay model above.

5. **Built-in broadcast without OBS.** The Mac app lets you pick which inputs "move" (soundboard mix, camera, slides) and press Go live to YouTube. This collapses the separate streaming-software layer that most churches run alongside slides. Evidence: Slides page.

6. **Lyrics extracted from the PDF chart.** Lyrics come either from Planning Center or off the band's own PDF chart, so teams don't retype or maintain a separate lyric database. Evidence: Slides page "No retyping lyrics". The extraction method is unstated.

7. **Per-song motion backgrounds that survive clearing the words.** The background layer is independent of the text layer. Clearing the lyrics leaves the loop playing, rather than cutting to black or a still. Evidence: Slides page.

8. **Offline-tolerant local-first operation.** The Stage side advertises that sync continues over local Wi-Fi when the internet drops. The Mac Slides app likewise carries on and catches up. This is a sync-layer idea that matters for church buildings with poor connectivity. Evidence: JSON-LD feature list and Slides page.

9. **Pricing model.** Pricing is per team size, with screens and Slides unlimited. Congregation and guests are not seats. This is a business-model idea, not a technical one.

## Tech stack

**Confirmed (from site HTML and headers)**
- Web frontend: Vite-built ES module bundle (`/assets/index-*.js`), prerendered pages (the page comment cites `scripts/prerender.mjs`), schema.org JSON-LD, hosted behind Cloudflare.
- Separate, heavier app bundle on another origin from the marketing site (preconnect hint).
- Payments through Stripe (pricing FAQ).
- Native clients on iPhone, iPad, Android (Stage); a macOS app for Apple silicon, macOS 12+ (Slides).

**Inferred**
- A cloud real-time relay (WebSocket or similar) for live sessions and display pairing. The code-pairing UX strongly suggests it.
- Local-network sync fallback (LAN peer sync), because of the "keeps syncing over local Wi-Fi" claim.
- PDF rendering and text extraction for charts and decks.
- Probably a React-style SPA, but this is not confirmed. The native-app framework (Swift, React Native or Capacitor) is unknown.
- Planning Center API integration and CCLI reporting.

## Sources

- https://cueworship.org (home, JSON-LD)
- https://cueworship.org/slides (Slides product page)
- https://cueworship.org/pricing
- https://cueworship.org/how-it-works
- https://cueworship.org/about
- `research/indie/_candidates.md` row for CueWorship Slides (the App Store claim is unverified)

**Caveats:** no App Store page, release notes or source repository was checked. The "native iOS presenter" framing in the candidates row conflicts with the website. The site shows Slides as Mac plus a phone controller plus browser displays, with iPhone/iPad/Android apps documented for Stage.
