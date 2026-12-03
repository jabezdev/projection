# VerseVIEW

VerseVIEW is a free Bible and song presentation program aimed first at Indian-language churches. It began around 2006 as a tool for its founder's church (Philadelphia Pentecostal Church of Dallas, IPC) to show English and Malayalam verses together, and went public in 2008. The research hint names Biju Thomas as the developer; the official pages read only say "the founder", so that name is unverified. Desktop builds cover Windows 10/11, macOS (Apple Silicon and Intel) and Linux (AppImage), with separate Songbook and Bible apps for Android and iOS. It is free with no ads or accounts, but not open source: code may not be modified unless VerseVIEW releases it in a public repository. Current version: **11.5.0, November 2026**; 10.3.0 #4 (8 July 2026) is still offered.

## Development history

| When | Version | What landed |
|---|---|---|
| ~2006 | prototype | Two-language verse projection for one church |
| Nov 2008 | 2.0 | First public release (Windows, Mac) |
| May 2009 | 3.0 | Wider public release |
| 2010–2011 | 4, 4.5, 5 | 4.5 era added Wi-Fi remote control |
| Jan 2012 | mobile | Android Mobile Bible, Malayalam Songbook, web app |
| Jun 2012 | 6.0 | Desktop 6; community lyric database with transliteration |
| Sep 2017 | songbook web | Chord progressions compiled and published |
| Dec 2018 | 7.0 | Desktop 7 (Adobe AIR) |
| 2019 | 7.x | Stage view video output |
| 2020 | 7.x | Remote lower thirds for live streams |
| May 2021 | 8.0 | Chords, automatic Malayalam transliteration |
| 2022 | 10 | Rewrite with a new UI |
| 2024–2025 | 10.0.x | Linux build, Zefania import, video/still playback, next-slide stage view (build dates unpublished) |
| Jun–Jul 2026 | 10.2–10.3 | Theme builder, AUX screen, number-system chords, chord editing, cross references |
| Aug 2026 | 11 | Media playback, scheduling and theme design overhaul |
| 1 Oct 2026 | 11.1.0 #2 | Theme builder, slide designer, AUX output (as listed in the site's notes) |
| Nov 2026 | 11.5.0 | Screen preview, Messenger, Draw, chord playback, chords by measure, PDF export |

## Features (current version)

**Scripture and songs**
- Two Bible translations on screen at once; 40+ languages as downloadable database files, including ready-made dual-language files
- Reference entry, word and phrase search, cross references, verse notes, copy to clipboard
- Large preloaded Indian-language lyric databases, mostly with English transliteration; automatic Malayalam transliteration
- Zefania XML Bible import; song add/edit

**Presentation**
- Multi-screen output, AUX screen, screen preview
- Theme builder (separate Bible and song themes, per-language fonts, drag/resize title and content boxes), slide designer
- Video and still backgrounds, media playback, timers, scheduling, portrait theme

**Chords**
- Multiple chord versions per song, transpose, number system, tempo, time signature, rhythm patterns, notes
- Piano and guitar chord charts, playback with piano and pad sounds, PDF song sheets, import/export

**Network**
- Browser remote (Bible, songs, schedule; next/previous, blank, logo, close)
- Browser stage views and lower thirds for OBS, vMix, Wirecast
- Draw (live annotation from tablet or phone) and Messenger (media team to choir)

**Companion apps**
- Songbook: lyrics in six Indian languages, transliteration, chords for 500+ songs, YouTube links, setlists
- Bible: up to three parallel translations, cross references, notes, bookmarks

## Innovative ideas

**Bilingual projection as the founding data model.** The program was built to show two languages of one verse together, and themes, lower thirds and stage views all carry a primary and secondary text. The remote's payload is literally `title, font1, font2, content1, content2`, so each language travels with its own font.

**Transliteration as a first-class second line.** Most bundled Indian-language songs ship with an English transliteration that can be projected beside the native script, for members who speak but cannot read it. VerseVIEW 8 added automatic Malayalam transliteration, and the team also produced a transliterated Malayalam Bible for the mobile app.

**Outputs are web pages served by the desktop app.** A built-in web server publishes the remote, stage views and lower thirds to any device on the LAN. A stream computer adds a URL as a browser source, with no plugin or capture card. The pages poll the app (every 200 ms, `command=9`, JSON reply) and fit the text client-side with textFit.

**User-editable theme files for network outputs.** The web root sits in the user's profile as plain HTML/CSS/JS, one folder per theme with a small `configure_*.js` for background PNG, colours and fonts. Churches edit it in a text editor; the site documents one church's custom two-line design. The files are also mirrored in a public repository so they can be changed and copied back.

**A shelf of ready stream and stage layouts.** Lower-third themes include stacked translations, side-by-side translations, a right-side panel, full screen, two-line boxes and a reference box on the left. Stage views include full-screen, next-slide, date/time footer, vertical and horizontal variants.

**Outputs that run without the main screen.** Since 10.0.0 #21, stage view and remote lower thirds can be enabled without starting the main presentation. A stream or choir feed no longer depends on a projector window.

**Lower thirds as local video, too.** Before the web lower thirds, 7.0 offered a "one third" stage view window with adjustable colour, opacity and height, captured in OBS by window capture. The repo's lower-third code also handles a green-screen mode.

**Live annotation from a phone (Draw).** An operator or preacher can circle, highlight, underline or spotlight the projected slide from a tablet or phone, with undo and clear. Telestration over live scripture is rare in worship software.

**Built-in team messaging.** Messenger carries messages between the media desk and choir members during a service, inside the tool they already have open. The remote repository README also lists a `chat/` folder as a Messenger test implementation, though that folder is not in the public tree.

**Chords as a musician's practice and rehearsal system.** One song can hold several chord versions for different styles, choir members read them on their own devices over the LAN, and 11 adds piano/pad playback and measure-based layout. Piano and guitar diagrams help learners, and users are invited to send exports back to enrich the shared database.

**Community-built regional content as the moat.** Named volunteers built the Malayalam/Hindi, Tamil and Kannada lyric databases and the chord collection. Bibles are small standalone database files downloaded per language or language pair.

**Hobbyist ecosystem around the remote page.** A third-party tool (VerseView-Detector) listens for spoken references and drives VerseVIEW by automating `control.html` with Selenium. This is not a VerseVIEW feature, but it shows the remote doubling as an unofficial automation interface.

## Tech stack

**Confirmed**
- 11.5 Linux AppImage is **Electron**: its file table contains `app.asar`, `app.asar.unpacked`, `LICENSE.electron.txt`, Chromium `.pak` files and a `verseview10` binary; `chords.db` and `songs.db` ship inside
- Windows 11 installer is NSIS 3.04
- Bible downloads are `.db` files (some zipped)
- Network UI: built-in web server; HTML/CSS/JS with jQuery, Bootstrap, textFit, textillate; AJAX polling
- Versions up to 8 were **Adobe AIR** (install guide requires it; M1 Macs needed Rosetta)
- Website: React single-page app, downloads partly on CloudFront

**Inferred**
- Windows and macOS builds of 10/11 are also Electron (electron-builder style: NSIS 3.04, arm64 and Intel DMGs, AppImage)
- The 10 line probably began on AIR or kept its layout: the web root path is `verseview10\Local Store\` and the 2024 remote JS still calls `air.trace`
- The `.db` files are SQLite
- Mobile app frameworks: unknown

**Not found:** NDI, PowerPoint import, cloud sync, built-in AI. The site's "over your local network into OBS" means web pages, not NDI as far as the sources show.

## Sources

- https://verseview.com/software and its script bundle https://verseview.com/assets/index-nKJ01gnL.js (features, downloads, release notes, history, FAQ)
- http://verseview.info/vv/history/
- http://verseview.info/vv/about/
- http://verseview.info/vv/vv10/
- http://verseview.info/vv/2024/01/15/verseview-10-release-notes/
- http://verseview.info/vv/2022/11/19/faq-on-using-verseview-with-obs/
- http://verseview.info/vv/2022/11/03/how-to-install-verseview-on-window-or-mac-pc/
- http://verseview.info/vv/2022/02/22/running-verseview-on-mac-with-m1-processor/
- http://verseview.info/vv/2022/03/07/verseview-music-chords/
- http://verseview.info/vv/2021/07/30/remote-lower-thirds-for-live-stream-at-exodus-church-cochin/
- http://verseview.info/vv/2021/06/18/setting-ip-address-to-ipv4-format/
- http://verseview.info/vv/?s=OBS
- https://github.com/verseview/remoteverseview10
- https://github.com/psyirius/VerseVIEW-t5 (unofficial; AIR 8.4 code)
- https://github.com/KevinAwesomeCoding/VerseView-Detector (third party)
- https://www.verseview.com/downloads/vv10/VV11_5.AppImage (file table only, not run)
- https://www.churchpresenter.org/blog/church-presenter-vs-verseview/ (competitor; used only to cross-check)
