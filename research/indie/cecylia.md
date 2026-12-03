# Cecylia (cheruMedia)

Cecylia is a Polish program that projects hymns, liturgical texts and media in Catholic parishes. It is sold by cheruMedia, the sole proprietorship of Wojciech Staniszewski in Kraków. It runs on Windows 7, 8, 8.1, 10 and 11 (32-bit and 64-bit installers), limited to builds Microsoft still supported on the day the licence was sold. It is proprietary and priced per device: Mini 800 zł, Standard 1050 zł, PRO 1450 zł, MAX 1800 zł (VAT treatment not stated), with a downloadable demo. No current version number or release date is published; the only version named is "2012 MAX" (site read 2026-12-03).

The vendor says Cecylia runs in several hundred parishes. It now presents it as the previous generation, suited to a laptop with a wired installation or a low budget, and recommends its tablet-based Serafin system for new installs. Serafin and the Wirtualny Organista (virtual organist) are separate products, and their features should not be credited to Cecylia.

## Development history

The vendor publishes no changelog. The dates below come from the homepage's company timeline, mostly read through an automated summary rather than verbatim, so treat them as approximate. Only the 2010 introduction was confirmed word for word.

| When | Version | What landed |
|---|---|---|
| 2010 | Cecylia | First release. Vendor claims it was first in Poland with a built-in lectionary and tablet control |
| 2012 | "2012" / "2012 MAX" | New version. Smartphone control, with an Android 2.2 remote app for MAX |
| Later, undated | n/a | Android app withdrawn as too limited and incompatible with newer Android |
| 2014–2016 | Serafin | Successor concept (2014) and first wireless version (2016) |
| 2019 | n/a | Printed book of song proposals for Mass |
| 2020, 2025 | Wirtualny Organista | Recorded organ and voice product launched, later expanded |
| Undated | Current | Windows 10 and 11 listed as supported |

## Features (current version)

Tiers are cumulative: Mini, Standard, PRO, MAX.

**Songs and sets (all tiers)**
- Built-in hymnbook divided by liturgical period (the homepage table says "1700 x 2" songs).
- Add, edit and delete songs; quick search by title.
- Choose individual slides of a song.
- Create, save, load and merge sets.
- Import of an OpenSong song database.

**Slide appearance (all tiers)**
- Text and background colours, font, size, centring, outline and shadow.
- Graphic backgrounds, images, animated transitions.
- Line-wrapping modes and word-processor-style formatting.

**Scripture and liturgy**
- Bible (Fr. S. Kowalski translation named) from Standard up.
- Biblia Tysiąclecia, 4th edition, advertised as licensed; which lower tiers include it is unclear from the table.
- Built-in lectionary in PRO and MAX: years A, B, C, cycles I and II, feasts and solemnities, with reading, psalm, refrain, acclamation and Gospel.

**Media**
- Standard and up: timed automatic slide advance, audio playback, video files.
- PRO and MAX: PowerPoint and PDF.
- MAX only: DVD, live camera, MP3 recording, MS Office documents, projector control.

**Control and hardware**
- Designed for touch monitors; also works from a laptop with mouse and keyboard.
- USB numeric keypad control and wireless presenter remote (all tiers).
- Sold also as part of the vendor's installed Cherubin system, which can be tied into the church sound system.
- No current phone remote.

## Innovative ideas

Most of these are domain-fit and packaging choices more than rendering or software novelty. Evidence is the vendor's own pages; the program itself was not run.

**1. The Liturgy of the Word as ready content.** The lectionary is built in and organised the way the Church calendar is (Sunday years A/B/C, weekday cycles I/II, feasts), alongside the Bible. The vendor says adding a specific text takes "only three clicks". The operator picks a liturgical occasion and does not assemble readings from verse references.

**2. Hymnbook organised by liturgical time.** Songs are grouped by liturgical period, not only alphabetically or by tag. Individual slides can be picked so the sung verses match the day's readings or feast. This treats verse selection as a normal per-service step.

**3. Two operators with different hardware.** The organist drives it from a touch screen or a cheap USB numeric keypad on the console, while the priest can use a handheld remote. The keypad is a notable choice: large physical keys, usable by someone whose hands and eyes are mostly on the instrument. The key mapping is not published.

**4. Parish-specific installation as part of the product.** The software is offered inside an installed system (Cherubin) with screens, cabling and a link to the church sound system. A server module once let additional computers drive Cecylia in larger installations. The vendor also publishes guidance matching TV diagonal to the distance to the back of the church (for example 49–55" for 10–20 m).

**5. Projector control from the presentation program.** In MAX the projector is operated from inside Cecylia, so the volunteer does not need its separate remote. The protocol and supported projectors are not stated.

**6. Recording and camera in the same console.** MAX combines song projection with a live camera picture, DVD playback and MP3 audio recording. The vendor lists DVD and recording as things Cecylia does and Serafin does not.

**7. Feature tiers sold per device.** One program is split into four price levels along parish needs: songs only, then Bible and media, then liturgy and documents, then AV control. It lets a small parish buy only song projection.

**Related ideas from sibling products (not Cecylia)**
- Serafin: wireless tablet or phone control with SSL and per-device authorisation, several people operating during one service, and sets prepared at the rectory that reach the church screen in a claimed under 3 seconds (about 5 minutes for Cecylia). It also has a daily calendar of suggested songs.
- Wirtualny Organista: over 1850 recordings of organ and voice with verse-by-verse text, verses selectable in advance, separate organ and singing volumes, and 780 ready sets for days of the liturgical year.
- Song proposals: about 780 Mass song sets published as a book, with an electronic edition built into Serafin.

## Tech stack

**Confirmed**
- Windows desktop application with separate 32-bit and 64-bit installers; licence accepted during installation.
- The download section asks users to install Java if it is missing.
- PRO and MAX require helper installs: VLC (1.1.9 for 32-bit, 2.2.4 for 64-bit) and OpenOffice 4.
- OpenSong database import; MP3 recording; PowerPoint, PDF and DVD playback.
- Closed source; no public repository was found.

**Inferred**
- The application is written in Java (from the Java prerequisite).
- VLC provides video, DVD and probably camera playback.
- OpenOffice renders or converts Office documents and presentations.
- The old pinned helper versions suggest little recent development, though Windows compatibility statements have been updated.

**Unknown**
- UI framework, song storage format, activation method, update mechanism, network protocol of the former server module, and current version number.
- The installation guide and installers are linked from Google Drive and were not downloaded. The quick-start PDF URL found by search now returns a web page.

## Sources

- https://cherumedia.com
- https://cherumedia.com/program-do-wyswietlania-piesni-w-kosciele
- https://www.cherumedia.com/serafin
- https://cherumedia.com/system-multimedialny-do-kosciola-cena
- https://cherumedia.com/wirtualny-organista-automatyczny-organista-elektroniczny-cena
- https://cherumedia.com/propozycje-spiewow-piesni-na-msze
- https://cherumedia.com/telewizor-ekran-wyswietlacz-tekstu-piesni
- https://cherumedia.com/sala-multimedialna
- https://cherumedia.com/multimedialna-obsluga-rekolekcji
- https://cherumedia.com/kontakt
- http://cherumedia.com/files/Cecylia-szybki-start.pdf (serves a web page, not the guide)
