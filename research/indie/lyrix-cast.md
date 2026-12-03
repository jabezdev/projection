# LyriX Cast

LyriX Cast ("LyriX Cast - Church Lyrics Projector"; the UI calls itself "LyriX Desktop" / "LyriX Stage") is an offline-first church lyrics and Bible projector from **Faith Companion Studios**, a small publisher based in Andhra Pradesh, India. It is for **Windows 10 (14316+) x64** through the Microsoft Store, with a phone remote over local Wi-Fi. It is **free** and closed source: the licence allows personal, educational and church use, and forbids redistribution, sale and reverse engineering without written permission. The latest release notes are headed **v1.8.26**, last updated **2026-08-08**, while the Store package is numbered 1.12.0.0.

Everything below comes from the Store listing, its privacy policy and its screenshots. The app was not installed or run, and no website, repository or manual was found.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-06-26 | 1.8.14 | Version and date visible in the Store screenshots: song library, web search, Sunday Service schedule, media player, bilingual Bible, mobile remote |
| 2026-06-30 | unknown | First release on the Microsoft Store |
| 2026-08-08 | 1.8.26 (package 1.12.0.0) | Faster song search, web remote keeps phones awake, redesigned stage messages, opening saved service templates from an empty schedule |

No earlier or intermediate release notes are public.

## Features (current version)

**Songs**
- Local song library (695 songs shown in a screenshot) with numbered codes such as C1 and H12
- Category tabs (Choruses, Hindi, Marathi, Special, Hymns), with selectable visibility and a default category
- Favourites, add, edit, delete, and instant search
- Built-in web lyric search and import
- Pasted text is auto-formatted into stanzas
- Choice of lyrics preview layout, including a compact grid

**Service**
- "Sunday Service" schedule with numbered items, archive, clear and sync buttons
- Saved service templates
- Bible passage ranges (From/To) can be added to the schedule

**Bible**
- Book, chapter and verse drill-down with previous/next verse
- Search by reference or by text
- Bilingual display; the listing names KJV, Hindi and Telugu
- Optional project-on-click

**Media**
- Plays videos from a folder on the projector
- Tracks which videos are unplayed, with reset history
- System volume slider

**Output and remote**
- Separate projector window with a LIVE toggle and slide stepping
- Web remote served by the PC, joined by QR code or LAN address
- Connected-device count
- Stage messages to the band
- A companion "LyriX Mobile" app is advertised in Settings as a Play Store download (no listing found by search)

**Other**
- Themes, formatting and screen output settings
- "Admin Login" button in Settings (what it unlocks is not documented)
- No telemetry or data collection, per the privacy policy

## Innovative ideas

These are small workflow choices more than new technology. The evidence is the vendor's own material, so behaviour is unverified.

**1. The media player picks the next unplayed video.** The Media & Video screen shows one large "Play on Projector" button, preloaded with a file "automatically selected as the next unplayed video in your folder". Files carry a NEW badge and a tick control, and history can be reset. A weekly video series then needs no cueing: drop files in a folder and press one button.

**2. The media screen is aware of the occasion.** The same screenshot is labelled "Wednesday Prayer Service" and badged "Wednesday Prayer", beside a file named `Wednesday_Prayer_v2.mp4`. This suggests that the video choice or label follows the weekday or service type. The mechanism is not described anywhere, so treat it as a lead.

**3. Bilingual verses are the default reading view.** Each verse card shows English with Hindi directly beneath, and marks the one "Live on Stage". The operator previews exactly the paired text, which suits multilingual congregations. Telugu is also named as a language.

**4. Hymnal-style song codes.** Songs carry short category-prefixed numbers (C1, C2, H12) in both the library and the schedule. This mirrors how congregations with printed songbooks call songs by number.

**5. Phones stay awake as stage displays.** The 1.8.26 notes say devices on the web remote no longer sleep or dim during a service. Band alerts were redesigned as non-intrusive popups at the top of those screens, so a member's own phone doubles as a stage monitor.

**6. QR for the remote, plus a visible device count.** Settings shows the QR code, the plain `http://<LAN IP>:3001` address, a refresh button for the address, a STANDBY status and a "0/1 devices" counter. The counter implies a limit or expected number of connected devices, though which one is unclear. A second QR hands out the native mobile app.

**7. Lyric import inside the app.** "Search Web" is a top-level section next to the library. The privacy policy says the scraper runs locally and talks directly to the sites the user chooses. It removes the browser copy-paste step, though song licensing is left to the user.

**8. Passage range straight to the schedule.** A From/To box with a "+ Schedule" button sits in the Bible header. A reading can be queued without opening a separate service editor.

## Tech stack

**Confirmed**
- Appx package, x64 only, with the `runFullTrust` capability (a packaged desktop app)
- No framework dependencies declared (no .NET, VCLibs or WinAppSDK)
- About 213 MiB download and up to 602 MiB installed
- Local HTTP server on port 3001 for the web remote
- Local data storage; package language en-us
- The Store declares no generative AI

**Inferred**
- Electron: the large self-contained package, no framework dependencies, custom title bar, web-style UI, port 3001 and a "developer & system tools" toggle all point to it
- A Node web server serving the remote from the same process
- Web wake-lock API, or a similar technique, to keep remote screens on
- The in-app "Check for Updates" button may be separate from Store updates

**Unknown:** database format, rendering pipeline, Bible data sources and their licences, remote authentication (none is visible in the screenshots).

## Caveats

- Very new, with one all-time rating in Store usage data
- The privacy policy still contains a placeholder where the support email should be
- Version numbers differ between the release notes (1.8.26) and the package (1.12.0.0)

## Sources

- https://apps.microsoft.com/detail/9n4wptq6g7m6?hl=en-US&gl=US (including its eight screenshots)
- https://storeedgefd.dsx.mp.microsoft.com/v9.0/products/9n4wptq6g7m6?market=US&locale=en-us&deviceFamily=Windows.Desktop
- https://displaycatalog.mp.microsoft.com/v7.0/products/9n4wptq6g7m6?market=US&languages=en-us
- https://cdn.storeedgefd.dsx.mp.microsoft.com/wus2/privacy-policy-storage/95116520/00013979451543151275/1152921505701311286/privacy_policy_e71e14d7-3685-4839-ada0-e82efa010828.txt
