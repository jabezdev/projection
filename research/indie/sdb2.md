# Song Database 2 (SDB2)

SDB2 ("Song Database", artifact name `sdb2`, package `org.zephyrsoft.sdb2`) is a free, open-source Java desktop program that shows song lyrics on a projector during worship. A separate control window drives one or two full-screen presentation windows. Lyrics are shown as one continuous, animated scrolling text instead of discrete slides. It is written and maintained by Mathis Dirksen-Thedens (Codeberg user `mathisdt`, brand name "ZephyrSoft", Hannover, Germany), who developed it for Koinonia Calvary Chapel Hannover. The README says the program "has evolved since 2005"; the earliest commit in the repository is dated 2011-07-31 ("Initial import", followed the same day by "starting re-implementation of SDB as version 2"). License: GPL-3.0 (the repository's license metadata field is empty, but `LICENSE` is the GPL text, `pom.xml` names GPL v3, and the README says GPL v3). Platforms: Windows and Linux bundles with a bundled JRE; any other OS (macOS is named in the README) via a JRE-less zip plus a Java install. The project is free; there is no paid tier. Distribution is date-stamped rolling releases ("release-YYYY-MM-DD-HH-MM-<commit>"), not semantic versions. The last published release is **2026-03-22 22:22 (commit e84b58a)**. `pom.xml` on master still says `2.1.0-SNAPSHOT`. Master received automated dependency-update commits up to 2026-11-30 after that release. Researched on 2026-12-03 from the Codeberg repository (API, raw files, full commit and tag history), the zephyrsoft.org project pages and blog, the F-Droid listing of the companion viewer, and the archived GitHub repository.

## Development history

Sources for the table are the 1,498 commits and 496 tags on Codeberg, the five Codeberg releases, and the project's own pages. Per-release notes do not exist: release bodies say only "built from commit <hash>", and there is no changelog file for SDB2 (the zephyrsoft.org site has version-history pages for other projects but not for SDB2).

| When | Version | What landed |
|---|---|---|
| 2005 (claimed) | n/a | README: the program "has evolved since 2005" at Koinonia Calvary Chapel Hannover. No 2005-2010 history is public in the repository. The project site says "well more than 10 years". |
| 2011-07 to 2011-11 | pre-release | Repo starts 2011-07-31; "re-implementation of SDB as version 2". SLF4J/Logback logging, GUI laid out first in Abeille then WindowBuilder Pro, XML libraries, a first skeleton with load/save and keyboard shortcuts. |
| 2012 | pre-release | Java 7; Ant build with Java WebStart delivery (signed jars, update policy "always"). Settings tab, song parsing with a JUnit test, presentation window with scrolling, song filtering, section/line jump buttons, song UUIDs, statistics of presented songs, Ctrl+S save-all, GPL header added (2012-07-14). Logs go to `~/.songdatabase/log`. |
| 2013 | pre-release | Repository transferred from SourceForge (2013-01-18). Basic statistics export. Migration to Maven (2013-10-18), WebStart removed, Spring DI with JavaConfig, a Windows launcher (SDB-19), a notice if no JRE is found (SDB-15). |
| 2014 | pre-release | Lucene-based song filter (SDB-22; dropped in June as slower on target systems, restored 2015-05). Explicit Save button with fading notification (SDB-26). "Linked songs" removed (SDB-28). Update check (SDB-21). |
| 2015 | pre-release | Importer for EasiSlides 4.0 (2015-02-04; the importer UI is now commented out, see Import below). Contributor Jan Eberhardt adds shortcuts for "present song" and "blank screen" and a new button layout in the presentation panel. Lucene n-gram filter finds partial words; background re-indexing; filter-match highlighting behind a Togglz feature toggle (2015-12). Log4j 2. |
| 2016-10 | first tags | First tags appear (2016-10-09 to 2016-10-16, named `untagged-...`). Travis CI build, launch4j plugin for a Windows exe, update check now reads GitHub releases (2016-10-16). 7 tags in 2016. |
| 2017 | tags (33) | Screen selection survives restarts even when a display is missing (issues #3, #18). An abstraction between the chosen presentation screen and the physical display. Image slide show (#26) with options and a start button. README added. Safer saving: write a backup first, then copy over the XML file (2017-10-16). Maven enforcer rule bans unwanted logging libraries. Fix for a memory issue (#28). |
| 2018 | tags (29) | Java 9+ modules (2018-05-29), then Java 11 (2018-10-15). OWASP dependency check added to the build. XStream replaced by JAXB for XML (#37). Font chooser replaced by JFontChooser (preview, arbitrary sizes). Songs saved automatically on JVM shutdown (#22). PDF export of songs (iText) from 2018-12-06. |
| 2019 | tags (37) | PDF export includes chord sequence (April). Chords and chord sequence can be shown on presentation screens (#6, #10), plus a "show translation" option (2019-04-26). Distributions with a bundled JRE (2019-05-04) and a native Windows launcher. The songs file is watched and the user notified of outside changes (#17). Indentation in lyrics is honoured. Graceful handling of corrupt input (#43). |
| 2020 | tags (50) | Externally changed database is reloaded (#17). Fonts configurable per screen (#42). "Minimize scrolling" option (#50). Short fade in/out between songs (#46). Separate colours for screen 2 (#49). Backup files used when `songs.xml` cannot be read (#77); empty databases are never saved. **MQTT remote control v1 and remote playlist** contributed by Lenard Spiecker (2020-05-28 onward); remote-status colour icon. |
| 2021 | tags (81) | Switch from Travis CI to GitHub Actions (February). Remote-database sync work ("remote db") by Spiecker, XML-based messages, rename of "namespaces" to "rooms". License file corrected to plain GPL 3.0 (2021-04-05). javax.xml to Jakarta XML Bind. HiDPI handling (2021-09-19). JDK 17. Screens are re-detected at runtime (2021-10-09). Log4Shell dependency fixes (December). iText 5 to 7. |
| 2022 | tags (104) | Remote DB reset, position visibility (visible/blank) and active line from the remote (Spiecker, Feb-Apr). Git commit hash shown in the GUI (2022-05-29). Fade time becomes configurable (#223, 2022-11-07); window positions are verified on each new song. Highest tag count of any year (413 of the 1,498 commits are Dependabot's, so many tags are likely dependency-triggered builds). |
| 2023 | tags (102) | Command-line options for every directory (songs, songs-backup, settings, statistics, logs, logs-rollover, database) and for language/country/time zone (February-March). Buttons to clear the presentation list with or without blanking. **Calendar view** from an ICS/iCal URL (#94, 2023-03-01). **Undo (Ctrl+Z)** in the song editor (#266, 2023-04-05). Present a song starting directly at a chosen line (April). Integration test for the remote controller with a local MQTT broker. Whole-day calendar events. JUnit 5. **Monthly statistics export to XLS** (#290, 2023-07-20). JDK 21 and virtual threads (late 2023). |
| 2024 | tags (35) | **Image files in the presentation list**, rotatable, several added at once (#232, 2024-01-14 and 2024-02-26). Maven wrapper. ical4j 4.x. Windows start script enables OpenGL and disables Direct3D to remove display artifacts (2024-11-03). JDK 23, iText 9. OWASP checker removed (Dependabot covers it). |
| 2025-03 | tags (14 in 2025) | Build system moved to Earthly with mirroring to Codeberg (2025-03-29). Codeberg repository created 2025-03-29. UI sections no longer jump to the top while a song scrolls (2025-04-18). JDK 24 (August), JDK 25 (2025-09-29). |
| 2025-12-12 | release-2025-12-12-17-27-7fff161 | First release listed on Codeberg ("Migrate to Codeberg"). Assets: Linux bundle, Windows bundle, JRE-less zip. A blog post of 2025-12-27 announces that all of the author's active projects moved to Codeberg and GitHub became mirror-only. |
| 2026-01-31 | release-2026-01-31-14-06-35bf520 | Update check now uses Codeberg. New button to export the songs in the presentation list as PDF (2026-01-30). Chord sequence: `^X` renders as superscript, `_X` as subscript in the PDF. |
| 2026-02-16 | release-2026-02-16-20-07-30c29af | Option to export only title and chord sequence, aimed at musicians (2026-02-06; closes issue #1). Build now uses the Maven wrapper on a plain Eclipse Temurin JDK image. |
| 2026-02-23 | release-2026-02-22-23-27-5ac2492 | Whole-day calendar appointments are shown without "00:00". |
| 2026-03-22 | release-2026-03-22-22-22-e84b58a | Latest release. When the presentation list is synchronised over MQTT, images in the list no longer break anything on other instances. |
| 2026-03-30 | n/a | Mirroring to GitHub stopped; the GitHub repository is archived (read-only, "MIGRATED TO CODEBERG"). 15 stars and 5 forks there; 3 stars and 0 forks on Codeberg. |
| 2026-04 to 2026-11-30 | none released | Only dependency-update commits on master (Renovate; for example Spring 7.1.0, Logback 1.6.8, Lucene 10.6.0, POI 6, iText 9.8.1, ical4j 4.5.0, Mockito 5.25.0). Open issue #85 (2026-07-27) requests next/previous-section shortcuts. |

Patterns:

- **Single maintainer, very long life.** 842 of 1,498 commits are by Mathis Dirksen-Thedens; 413 by Dependabot, 189 by a GitHub Actions bot, 47 by Lenard Spiecker (the MQTT remote and database sync), 2 by Jan Eberhardt, the rest bots and a church account. The first commit is 2011; a hosting history of SourceForge, then GitHub, then Codeberg.
- **Release cadence by tag.** 496 tags between 2016-10-09 and 2026-03-22: 7 (2016), 33, 29, 37, 50, 81, 104, 102 (2023), 35, 14, 4 (2026). Each tag is a date-stamped build, many triggered by dependency updates. Since the Codeberg migration only 5 are published as releases (the Codeberg "Releases" page shows those five; older ones remain as tags).
- **No beta channel and no semantic versions.** Users compare a build timestamp (manifest `Build-Timestamp`) against the latest release's timestamp, using the Codeberg API.
- **Direction.** Steady small features driven by one church's needs: multi-screen control, chords for the band, statistics for the copyright collecting society, calendar and image slide show for announcements, PDF song sheets for musicians. The 2023-2026 work is mostly maintenance (JDK upgrades to 21 in 2023-11, 23 in 2024-11, 24 in 2025-08, 25 in 2025-09) and tooling.
- **Recurring fix themes.** Multi-screen focus and window placement, Swing threading (`invokeLater`, ArrayIndexOutOfBounds in list models), saving safety (backups, no empty save), Windows rendering artifacts, HiDPI, dependency CVEs (Jackson, Log4j, Spring).
- **Ownership and controversy.** No company changes. The author moved off GitHub in 2025-2026 for stated reasons: wanting open-source tooling, objection to GitHub using public code to train LLMs under non-GPL terms, and dislike of the AI push (blog post 2025-12-27). No pricing history exists because the software is free.
- **Roadmap signals (open issues on Codeberg, 9 open).** Display files (images, videos) as list items (#6; images already exist since 2024, video does not); separate control and display instances over the network (#7); auto-saved presentation lists (#4); a local, non-synchronised song storage (#48); CDATA in XML (#63); marking filter matches (#3); a line-aware editor (#2); next/previous-section shortcuts (#85). Closed: export for musicians (#1, 2026-02-06) and WinGet packaging (#5, closed 2026-02-05 without a visible implementation).

## Features (current version)

Everything below comes from the README, the project site and the source on master. The released 2026-03-22 build may differ slightly from master, but master has had only dependency updates since. Items are marked where only the source shows them.

### Service planning / playlist

- **Presentation list** ("Present Songs" tab): songs are added from the main database list by double-click or the Select button, reordered with up/down buttons, removed singly or all at once (the "unselect all" button, with a variant that also blanks the screen). Images can be added to the same list (several at once) and rotated by 90°, 180° or 270° from a context menu. The Delete key removes the selected entry.
- After a song is added to the list the UI always switches to the "Present Songs" tab; open issue #47 asks for a checkbox to turn that off.
- "Jump to selected song" and "Jump to presented song" buttons keep the lists in view.
- The presentation list can be synchronised across SDB2 instances through MQTT (see Remote control). It is not saved automatically between sessions (open issue #4).
- Keyboard flow in the lists: Right/Left arrows move focus between the database list and the presentation list, Enter adds or presents; Up/Down in the filter field moves the database selection.
- Presentation list entries are also what the "Export songs in presentation list" PDF button exports.

### Songs and lyrics

- **Database fields per song** (XML elements in `songs.xml`): title, lyrics (with chords and translation inline), composer (music), authorText, authorTranslation, publisher, additionalCopyrightNotes, language, songNotes (not shown in presentation), tonality, chordSequence, drumNotes, tempo, uuid, image and imageRotation (for image entries).
- **Lyrics syntax** (parsed by `SongParser`): a line with 50% or more spaces is treated as a chord line; text inside `[ ... ]` is a translation (can sit on the same line as lyrics); leading whitespace is kept as indentation (a tab counts as four spaces); blank lines separate sections. The editor is a plain text area; line-based highlighting is an open request (#2).
- **Copyright block** is generated from fields and printed under the lyrics with labels "Music:", "Text:", "Translation:", "Publisher:" plus free-text notes.
- **Search / filtering**: type in the filter field; a Lucene in-memory index with an n-gram filter (1 to 25 characters) so partial words match; order of search terms is respected; title hits are weighted double. Setting "Song list filter" chooses title only, title and lyrics, or lyrics only. The song list also shows the beginning of each song after the title. Highlighting of filter matches exists behind a feature toggle (Togglz, "highlight filter matches in song list"), not as a standard setting.
- **Editor conveniences**: Ctrl+Z undo (since 2023), new/delete song buttons, a language field, "Song Notes (not shown in presentation)" and a UUID that links songs to statistics.
- Songs are one global XML file; a "local" storage for songs not to be shared is requested (#48).

### Chords and music

- Chords are stored in the lyrics as chord lines and as an optional separate "chord sequence" field, plus tonality, tempo and drum notes fields. Chords are never shown to the congregation unless a screen is configured to show them.
- Each presentation screen has one of eight content modes: only lyrics; lyrics and chords; lyrics and chord sequence; lyrics, chords and chord sequence; and the four variants with translation. Defaults: screen A "only lyrics", screen B "lyrics, chords and chord sequence".
- A chord-sequence block is drawn at the bottom of the screen with its own font and a border above it. A helper corrects the spacing of chord lines.
- PDF export formats a chord sequence with `^X` as superscript and `_X` as subscript.
- No transposition feature exists in the source (no code mentions it).

### Bible/Scripture

- None. There is no Bible module or scripture lookup in the source or documentation.

### Slides and presentations (PowerPoint/PDF/Keynote)

- None. PowerPoint, PDF and Keynote files cannot be opened; the README argues for SDB2 as a replacement for PowerPoint. Images (PNG, JPG/JPEG, GIF, BMP) can be placed in the list or shown as a slide show.

### Media (images, video, audio, backgrounds)

- **Images in the presentation list** (since 2024-01): shown full-screen, scaled to fit inside the configured margins, with per-image rotation. Fade between items.
- **Image slide show** for announcements before or after service: a directory (setting "Directory for slide show") is cycled in file-name order; seconds per picture default to 20 and are configurable.
- **Logo**: a "Show logo" button displays a configured logo file.
- **Blank screen** button (and Ctrl+B).
- Backgrounds are a single solid colour per screen (default black background, white text). No background images or video, and no audio. Video and file display is an open request (#6).

### Live input (cameras, NDI, capture)

- None.

### Text styling and themes/templates

- Separate fonts for title, lyrics, translation, copyright and chord sequence, chosen per screen A and B through a font chooser with preview (arbitrary sizes); a "Change for both Screens" button sets both. Defaults are a serif face at size 20 (title bold, copyright and chord sequence italic).
- Text colour and background colour per screen.
- Margins: top, left, right, bottom (defaults 10, 0, 0, 20), distance between title and text, and between text and copyright (default 20 each).
- Option to show or hide the song title ("Show title in presentation").
- No themes or templates: all styling is global settings.

### Transitions and animations

- The song text is one tall document that animates (1.2-second scroll) to the selected section; an optional "minimize scrolling" setting per screen limits movement.
- Cross-fade (fade out, fade in) when the song changes; fade time configurable in milliseconds (default 300). The same song is not re-faded if text and settings are unchanged.
- Implemented with the Timing Framework (Swing).

### Audience output and multiple screens

- Control window plus one or two presentation windows, called virtual screens A and B. Each is assigned to a physical display ("Display 1 (main display)", "Display 2" and so on; unavailable displays are labelled as such). The documentation says three video outputs are needed for the full setup (control, audience, band).
- Typical use: screen A for the congregation (lyrics only), screen B for the worship team (lyrics, chords, chord sequence).
- Displays are re-detected at runtime; a missing display is remembered so the choice survives a restart; window position and size are re-verified on each new song.
- Presentation windows are undecorated Swing windows. HiDPI and manual DPI handling were added in 2021.
- Output is only a window on a display. No output to a file, NDI, alpha key or capture card.

### Stage/confidence display

- Screen B is the stage/band display: it can show lyrics, chords and a chord sequence, with its own fonts and colours. The control window itself shows the song sections and lines.

### Remote control and mobile apps

- **Remote control via MQTT** (see below): a second SDB2 instance, or any client speaking the same topics, follows the song and position in a "room". Retained messages mean a late-joining client gets the current state.
- The README states there is "also an Android app for controlling SDB2". The author's published Android app, **SDB Viewer** (package `org.zephyrsoft.sdbviewer`, GPL-3.0, on F-Droid; latest 1.9.1, build 13, 2026-02-27) is a read-only viewer that downloads the songs XML from a URL and shows lyrics, translation and chords; it is not a remote controller. A separately named Android remote-control app was not found in the author's Codeberg repository list or on the project site during this research.
- **sdb2-api**: a small Python project (Codeberg `mathisdt/sdb2-api`; files `main.py`, `config-template.ini`, `requirements.txt`) that serves an SDB2 database read-only over HTTP.
- Ctrl+R saves and reconnects to the MQTT server.

### Broadcast and streaming (NDI, alpha key, OBS, SDI)

- None.

### Timers and messages

- No countdown timer, stage message or alert feature. (The only timer is the "seconds until counted" statistics delay.)

### Integrations (Planning Center, CCLI SongSelect, MIDI, DMX, Stream Deck, etc.)

- **Calendar (ICS/iCal)**: a calendar URL and "days ahead" (default 7) setting; the "Calendar" button builds a text page of upcoming events (including recurring events and whole-day events) with the configured locale and presents it like a song. Implemented with ical4j and `java.net.http`.
- No Planning Center, CCLI SongSelect, MIDI, DMX or Stream Deck support was found.
- The statistics file is intended for reporting song use when "the collecting society" asks for it (README wording); no direct submission to any service exists.

### Cloud, sync and collaboration

- The database is a plain XML file; the README suggests syncing it with any cloud service or storing it in Git.
- The app watches `songs.xml` and reloads it when another process changes it (since 2019-2020).
- Optional **MQTT-based sync** between instances: playlist sync, and a patch-based database sync protocol (see Tech stack) with versions, reject messages and a health topic. Setup requires the user to run an MQTT broker.
- SDB Viewer and sdb2-api read the same XML over a URL (for example a Nextcloud share link).

### Import/export and backup

- **PDF export** (iText) of the selected song, all songs, or the songs in the presentation list, with checkboxes: with translation, with chords, only chord sequence (no lyrics), only songs that have chords.
- **Statistics export** to Excel (.xls via Apache POI); a monthly file named `yyyy-MM.xls` is created automatically for the previous month if missing.
- **Import**: the `Importer` interface and an EasiSlides 4.0 import existed (2015), but the importer UI in `MainWindow` is commented out and a TODO notes importers should be discovered dynamically. No other importers were found.
- **Backups**: saves write a backup file first; dated backups (`songs-<date>.xml`) go into a `backup` directory; a fallback settings file can be provided (`settings-fallback.xml`); a backup is verified to contain songs before use; empty databases are never saved. Songs are saved on JVM shutdown.

### App, settings and languages

- UI in English only. The bundled start scripts set `-Duser.language=de -Duser.country=DE`, which affects locale-dependent output such as the calendar; `--language`, `--country` and `--timezone` options override them.
- Global Settings tab with an "Unlock" button; settings re-lock on tab change or window deactivation to prevent accidental changes.
- Command-line options: `--help`, `--properties` (a `global.properties` file), `--language`, `--country`, `--timezone`, `--statistics`, `--songs`, `--songs-backup`, `--settings`, `--logs`, `--logs-rollover`, `--database`, and a positional songs-file argument. Default data directory: `~/.songdatabase/` (`%userprofile%\.songdatabase\` on Windows) with subfolders `songs`, `settings`, `statistics`, `log`, `db`.
- Shortcuts found in source: Esc (focus or clear the filter), Ctrl+S (save all), Ctrl+P (present selected list entry), Ctrl+B (blank screen), Ctrl+R (save and reconnect remote), Ctrl+Z (undo in editor), arrow keys and Enter in lists. Next/previous-section shortcuts are requested (#85).
- "Check for updates" compares the build timestamp with the latest Codeberg release and shows a notice with a link; there is no automatic installer.
- Program version and git commit hash are shown on the Import/Export/Statistics tab.
- Statistics: a song counts as presented after a configurable number of seconds on screen (default 60); counts are per day in `statistics.xml`.

### Licensing and pricing

- Free, GPL-3.0; contributions are accepted under GPL-3.0. A 2021-08-15 commit is titled "add funding possibilities" (donation links); no price, subscription or paid tier exists.

## Innovative ideas

1. **Two virtual screens with eight content modes.** Each screen can show lyrics only, lyrics with chords, lyrics with a chord sequence, and so on. The congregation and the band see different views of the same song from one machine.
2. **Scrolling lyrics instead of slides.** The text scrolls continuously, so long songs need no slide breaks.
3. **Presentation list synced over MQTT.** Several SDB2 instances, or a remote, follow the same list and position through MQTT.
4. **Chord lines detected by spacing.** A line that is 50% or more spaces is treated as a chord line, and `[ … ]` marks a translation, so plain-text lyrics carry chords and translations without markup.
5. **n-gram search.** A Lucene in-memory index with an n-gram filter matches partial words.
6. **Calendar page from an ICS URL.** Upcoming events can be shown from a calendar feed.

## Tech stack

### Confirmed

- **Language and runtime**: Java 25 (`pom.xml` property `version.java` = 25, compiler `release` 25, enforcer rule requires Java 25; the build script says Java version "has to match everywhere"). The code uses Java features such as pattern-matching `instanceof`, text blocks, unnamed `_` catch variables and virtual threads. The project is a JPMS module (`open module org.zephyrsoft.sdb2`).
- **UI**: Swing (`javax.swing`; `JTabbedPane`, `JTextPane` with `StyledDocument` for lyrics). One 3,593-line `MainWindow.java` builds the control window. Font chooser: JFontChooser 1.0.5-3. Animations: `timingframework-swing` 7.3.1 (`Animator`, `PropertySetter`). `PresenterWindow` is an undecorated `JFrame` with a translucent glass pane for fades; `SongView` renders lyrics into a `JTextPane`.
- **Rendering path**: Java2D; on Windows the start script sets `-Dsun.java2d.opengl=true -Dsun.java2d.d3d=false` to remove artifacts (commit 2024-11-03). There is no GPU/engine layer beyond Java2D.
- **Video playback**: none.
- **Data storage**: plain XML files via JAXB (`jakarta.xml.bind`, Glassfish runtime 4.0.9) and `@XmlRootElement` classes `songs`/`song`, `settings`, `statistics`; Java `.properties` XML for DB version info. Earlier versions used XStream (replaced 2018). Search index: Apache Lucene 10.6.0 (in-memory `ByteBuffersDirectory`, `NGramFilterFactory` 1-25).
- **Dependencies** (from `pom.xml`): Spring Framework 7.1.0 (`spring-context`, JavaConfig dependency injection), args4j 2.37, Apache Commons Lang 3.22 and Text 1.15, Togglz 4.6.4, iText 9.8.1 (kernel, io, layout), Apache POI 6.0.0, Guava 33.8.0-jre, Gson 2.15.0, ical4j 4.5.0, Eclipse Paho MQTT v3 client 1.2.5, `diff-match-patch` 1.2 (cowwoc), SLF4J 2.0.20 with Logback 1.6.8 and Log4j-to-SLF4J. Test: JUnit Jupiter 6.1.3, Mockito 5.25.0, Moquette broker 0.17 (embedded broker for tests; a `mosquitto.conf` also exists for local testing).
- **Networking for remote**: MQTT 3.x over Paho (`MqttClient`, `MqttConnectOptions`, optional username/password, clean session; default server URI `tcp://localhost:1883`). Payloads are XML (JAXB `Song`, `Position`, `SongsModel` as playlist, `Version`, `Patches`, `PatchRequest`, `ChangeReject`) and a plain-string health message. Topic templates in `RemoteTopic.java` (prefix and room are user settings; the default room is `default`):
  - `<prefix/>rooms/v1/<room>/song`, `/position`, `/playlist` (QoS 0, retained).
  - `<prefix/>db/v1/health` (QoS 1, retained; values "online"/"offline").
  - `<prefix/>db/v1/patches/latest/changes/<user>/<version-id>/<uuid>`, `.../latest/version` (retained), `.../latest/reject`, `.../request/<client-id>/get` and `.../patches`. The database sync is driven by `PatchController` and uses `diff-match-patch` to merge song text.
  - `Position` carries song UUID, part (0 = title), line and visibility (visible/blank).
  - When the broker's health topic reports "online", the app swaps its songs controller for the patch-aware one; when "offline" it reverts.
- **Packaging**: Maven (wrapper `mvnw`), assembled by `maven-assembly-plugin` into `sdb2-without-jre.zip`; `build-jre-distributions.sh` uses `jlink` with modules `java.desktop, jdk.localedata, java.scripting, java.xml, java.sql, java.net.http, java.management, java.naming, jdk.crypto.cryptoki, jdk.crypto.ec` to produce Linux and Windows JREs (the Windows JMODs are downloaded from Adoptium) and zips them as `sdb2-bundle-linux.zip` (~77 MB) and `sdb2-bundle-windows.zip` (~73 MB); the JRE-less zip is ~29 MB. The Windows bundle contains `sdb2.exe` (a prebuilt launch4j launcher in `src/launcher`) and `sdb2.bat`; Linux has `sdb2.sh`. There is no macOS bundle or installer, no code signing mentioned, and no auto-updater (update check only).
- **CI**: Woodpecker CI on Codeberg (`.woodpecker/build+release.yaml`): image `eclipse-temurin:25-jdk`, `xvfb-run ./mvnw clean verify`, then the JRE build; a manual step uploads the three zips with a release plugin. Renovate keeps dependencies current (`.woodpecker/renovate.yaml`). Earlier CI: Travis CI (2016-2021), GitHub Actions (2021-2025), Earthly (2025).
- **OS requirements**: Linux and Windows through bundles; elsewhere Java 25 or newer (the site says "install Java 25 or newer"; the README says to use the most recent Java and `sdb2-without-jre.zip` on macOS). At least two (control + output) and ideally three display outputs.
- **Cloud backend**: none. The app only contacts the configured MQTT broker, the optional calendar URL, and the Codeberg API for the update check.
- **Size**: the master tree has 199 entries (126 are Java, XML, YAML and similar text files that were read); 17,403 lines of Java including tests.

### Inferred

- Because Swing/Java2D draws the lyrics into a `JTextPane`, sharp scaling relies on the configured font sizes, not on GPU resolution scaling; there is no separate render thread or compositing layer. No hardware video decoding is possible, which matches the absence of any video feature.
- The patch-sync protocol and the `rooms/v1` topics look designed for a self-run broker (for example Mosquitto, as the test config suggests) with credentials per user. No public broker or hosted service is documented.
- The Android "controller app" mentioned in the README is probably a separate project by the MQTT contributor or a private build; the topic design (XML payloads, retained state) would support one, but no repository or store listing was found.
- The `2.1.0-SNAPSHOT` pom version suggests an implicit "2.x" product line, but releases carry only date stamps, so users have no version number to quote.

## Sources

- https://codeberg.org/mathisdt/sdb2
- https://codeberg.org/mathisdt/sdb2/raw/branch/master/README.md
- https://codeberg.org/mathisdt/sdb2/raw/branch/master/pom.xml
- https://codeberg.org/mathisdt/sdb2/raw/branch/master/build-jre-distributions.sh
- https://codeberg.org/mathisdt/sdb2/raw/branch/master/.woodpecker/build+release.yaml
- https://codeberg.org/mathisdt/sdb2/releases
- https://codeberg.org/mathisdt/sdb2/issues
- https://codeberg.org/api/v1/repos/mathisdt/sdb2 (repository metadata, releases, tags, commits, issues, git tree)
- https://codeberg.org/api/v1/repos/mathisdt/sdb2/commits (all 1,498 commits read)
- https://codeberg.org/api/v1/repos/mathisdt/sdb2/tags (496 tags)
- https://codeberg.org/mathisdt/sdb2/src/branch/master/src/main/java/org/zephyrsoft/sdb2 (source files read: `MainController`, `Options`, `FileAndDirectoryLocations`, `Start`, `gui/MainWindow`, `gui/KeyboardShortcut`, `model/Song`, `model/SongParser`, `model/ScreenContentsEnum`, `model/VirtualScreen`, `model/settings/SettingKey`, `presenter/PresenterWindow`, `presenter/SongView`, `remote/*`, `service/IndexerService`, `service/ExportService`, `util/calendar/ICalInterpreter`, `util/VersionTools`, `importer/Importer`, `module-info.java`)
- https://codeberg.org/mathisdt/sdb2-api and https://codeberg.org/api/v1/users/mathisdt/repos (author's repository list)
- https://zephyrsoft.org/sdb (project page)
- https://zephyrsoft.org/ (author home page)
- https://zephyrsoft.org/migration-to-codeberg/ (blog post, 2025-12-27)
- https://zephyrsoft.org/sdbviewer/ and https://zephyrsoft.org/sdbviewer/history/ (SDB Viewer page and version history)
- https://f-droid.org/en/packages/org.zephyrsoft.sdbviewer/ (SDB Viewer listing)
- https://github.com/mathisdt/sdb2 (archived mirror)
- Starting context only (verified against the sources above): research/indie-presenters.md and research/indie/_candidates.md
