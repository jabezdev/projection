# SalmosPro

SalmosPro is a closed-source, commercial church projection system for Windows 10/11, sold from [salmospro.com.br](https://salmospro.com.br). It targets Brazilian Portuguese-speaking churches. It bundles a library of more than 20,000 worship lyrics (including Harpa Cristã and Cantor Cristão), four Bible translations, video/YouTube playback and animated announcements. The marketing pitch is "simple, fast and reliable, without distracting from worship" for volunteer operators who are not technical. The product is paid, with a 5-launch free trial. Prices are R$159.90 for a 1-year licence, R$299 for 2 years and R$999 for a lifetime licence, each for one computer. The developer is an unnamed small Brazilian vendor; the site's JSON-LD lists the organisation only as "SalmosPro", with a +55 93 (Pará) phone number and WhatsApp support. The site's structured data says version "3.0", file size "250MB", and a 4.8/320 rating. I could not verify the rating, so treat it as marketing. The installer at `/download/SalmosPro_Setup.exe` is about 195 MB and was last modified 2026-09-01 (HTTP headers). It is offline-capable after the library is downloaded once. I did not download or run the installer. No public changelog, README or source repository was found.

## Development history

No public release notes exist. The only dated evidence is below.

| When | Version | What landed |
|---|---|---|
| 2025 | n/a | Site copyright is "© 2025 SalmosPro"; the candidates list marks it active 2025–2026 |
| 2026-09-01 | "3.0" per site schema | Current installer binary last-modified date (HTTP `Last-Modified`) |
| 2026-12 | 3.0 (claimed) | Site still advertises 1y/2y/lifetime licences; the licence key is delivered via WhatsApp after payment |

## Features (current version)

- **Song library**
  - 20,000+ ready-made lyrics: modern gospel, Harpa Cristã and Cantor Cristão.
  - Users can add their own songs, "online and offline".
- **Bible**
  - 4 bundled "official" translations.
  - Search and project verses "in seconds".
- **Media**
  - YouTube integration and local video upload.
  - Fixed and animated announcements ("avisos") with customisable layout.
- **Service planning**
  - Separate setlists: "separate the day's setlist" from the library.
- **Styling**
  - Adjustable text size, colour and font. The FAQ says each church can set its own style.
  - "Total control of the projection template" for announcements.
- **Operation**
  - Optional keyboard-shortcut mode.
  - Runs on a single PC with a projector or second screen. The FAQ says it also works on older machines.
  - Fully offline once the library and Bibles are downloaded.
- **Licensing and support**
  - Trial: 5 launches with all features unlocked, no card needed.
  - Licence per machine, transferable (uninstall on the old PC first). A machine ID is sent for licence validation.
  - Email and WhatsApp support, with a stated 24 business-hour response.
  - Free migration of songs from other software if you send the files to support.
  - 7-day refund.

## Innovative ideas

SalmosPro is not technically radical. Its distinctive ideas are about content packaging and commercial positioning. Evidence comes from the marketing site only (the app was not run).

1. **Large pre-bundled local-language lyric corpus as the core product.** Instead of asking churches to import or license lyrics (as CCLI-centred tools do), it ships 20,000+ Portuguese songs plus two traditional hymnals in one library, downloaded once and then used offline. For a market where licensed song services are scarce, content is the differentiator more than the renderer. Evidence: hero copy "+20.000 hinos e canções gospel prontas para usar" and the FAQ about downloading "the library of songs and Bibles once".
2. **Offline-first as a reliability promise.** The site sells offline mode explicitly as protection against "crashes during the service" and as suited to churches "in any region" (poor connectivity). This frames local data and no cloud dependency as a feature, not a limitation.
3. **"Setlists Separados": day plan decoupled from the library.** A service's setlist is its own object, separate from the large song catalogue, so the operator picks from 20k songs but works only with a short list at runtime. This is a simple data-model split that keeps the live UI small.
4. **Animated announcements as a first-class slide type.** Announcements can be fixed or animated with templated layout, shown in the demo and a dedicated screenshot (`imgAvisos.png`). Many lyric-first tools treat announcements as plain slides.
5. **Operator-simplicity as the design constraint.** A single control screen (Bible, songs, videos, announcements together), optional shortcut keyboard, and phrasing aimed at non-technical volunteers. This is a positioning idea rather than a technique.
6. **Human-assisted onboarding as part of the product.** Free migration from competing software done by support staff, plus licence activation and support over WhatsApp. This fits the Brazilian channel, where WhatsApp is the default business channel.
7. **Simple licence model: per-PC, transferable, lifetime option.** Machine-ID-bound key with a 5-launch full-feature trial (counted in launches, not days) is a neat trial mechanic that avoids a clock.

No evidence was found of remote control from phones, multi-screen stage display, NDI, AI features, or cloud sync. Do not assume them.

## Tech stack

**Confirmed (from public pages)**
- Windows 10/11 desktop installer (`SalmosPro_Setup.exe`, ~195 MB, served as `application/x-executable` by LiteSpeed).
- Website is a React single-page app (Vite bundle `/assets/index-*.js`) with Tailwind-style classes.
- Licence validation uses a machine ID; purchase flow collects church name, contact, email and WhatsApp.
- YouTube embedding/integration is advertised for video.

**Inferred**
- .NET / WPF desktop client: taken from the candidates entry, not independently verified. A 195 MB installer would suggest a bundled song database and a self-contained runtime.
- Local embedded database (probably SQLite or similar) for lyrics and Bibles, from "download once, use offline".
- Machine-bound licence, likely online activation against the vendor.

## Sources

- https://salmospro.com.br (site content and JSON-LD; pricing, FAQ, terms and privacy come from the SPA bundle)
- https://salmospro.com.br/download/SalmosPro_Setup.exe (HTTP headers only; not downloaded)
- https://youtube.com/@salmospro
- https://www.instagram.com/salmospro
- /home/jabez/Projects/magi/projection-rust/research/indie/_candidates.md (row for SalmosPro)
