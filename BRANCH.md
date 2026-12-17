# Group 11: Copyright and reporting

Status: done. Branch `group-11-copyright`, base `main`.

## Goal

Show a song's copyright credits under its lyrics, keep a log of which songs were sung, and turn that log into something the church can send to CCLI.

## Features covered

- [Copyright display](research/features/copyright-display.md): built. First, last or every slide; authors, copyright, CCLI song and church license numbers; position, size, opacity.
- [Song usage](research/features/song-usage.md): built. Local log, report by period, rehearsal switch.
- [CCLI reporting](research/features/ccli-reporting.md): partial. Assisted reporting only: CSV file and copyable list. No automatic submission (see decisions).

## What was built

- Settings (`protocol/src/output_config/credit.rs`): `CreditConfig` is flattened into `OutputConfig` with flat camelCase names (`creditShow`, `creditTitle`, `creditAuthors`, `creditCcli`, `creditLicense`, `creditSize`, `creditOpacity`, `creditTop`, `churchLicense`, `logSongUsage`). It also builds the line from a song's `Credits` and decides which steps show it.
- Scene (`app/src/output/scene/credit.rs`): `credit_line` gives `MainScene.credit` for the active song step. The settings preview gets a sample line.
- Renderer (`render_engine/src/main_scene/credit.rs`, `fit.rs`, `renderer.rs`): `SlideText.credit` fades with the lyrics, is laid out separately and drawn at the top or bottom screen edge with a soft shadow. Same credit on the outgoing and incoming slide is drawn once.
- Usage log: `persistence/src/repo/usage.rs` (table `song_usage`, created on first use, no schema bump), `app/src/usage/` (`tracker.rs` decides when a song counts, `recorder.rs` polls the snapshot once a second, `csv.rs`, `commands.rs`: `song_usage_report`, `clear_song_usage`, `export_song_usage`).
- UI: Settings gets two tabs, Copyright (`screens/settings/copyright/`) and Song usage (`screens/settings/usage/`). No other screen changed.

## Decisions and assumptions

- The line is a separate scene field, not the Bible caption. Why: the caption sits inside the lyrics box and feeds the OBS feed's `reference`; a credit there would change slide fitting and the released feed. Not taken: reusing `active_caption`.
- Toggles for parts, not a free template. Why: a volunteer cannot break it, missing parts leave no gaps ("Authors. Copyright. CCLI Song #n. CCLI License #n."). Not taken: placeholder templates (OpenLP, Cantara).
- Copyright text is shown as typed; if it has no (c), copyright sign or "public domain" a "(c)" sign is put in front. Public-domain songs still show their line; blank the copyright field to hide it.
- The church license number is shown only on songs that have a CCLI song number. Why: a public-domain hymn needs no license line.
- Default is the first slide, with authors, copyright and CCLI numbers, size 1.7% of screen width, 85% opacity, bottom. Existing songs with credits will show a line after upgrading; "Never" turns it off.
- The line is not part of looks or per-song looks. One church-wide setting keeps it simple.
- A song counts when it has been live (projection mode Live, words not cleared) for 15 seconds, once per song per service. Why: accidental clicks do not count (SDB2 does the same with a delay); once per service matches how CCLI counts. Not taken: count on click (ProPresenter), or a configurable delay.
- Usage is read from the engine snapshot by the app, polled once a second (light, nothing per frame). The engine and the wire formats are untouched.
- The log stores the title and CCLI number at the time, so later edits to a song do not rewrite old reports. It never syncs and is included in backups (same database).
- Reports cover a period (last month, this month, last 6 months, this year, all time, or custom dates in local time). CSV columns: `CCLI Song #,Title,Times used,Last used`. "Only songs with a CCLI number" is on by default for the file and the copied (tab separated) list.
- No automatic CCLI submission. Why: CCLI's reporting API is for partners, needs a login, and must never block a service. The report is made to be typed into or uploaded to CCLI's own page.
- The rehearsal switch is a setting (`logSongUsage`), not detected. Hidden outputs still count a song that is live, so turn the log off for rehearsals.

## Not done and follow-ups

- Bible translation copyright notices (NIV and others need a line). The same scene field can carry it.
- A "no CCLI number" warning on songs in the song editor or the pre-service check, and a reminder when the license renewal is near.
- "Public domain" hiding and per-song override of the credit line, credit on a separate slide, credit on the confidence screen or OBS overlay (the OBS feed already carries credits).
- Marking a period as reported instead of clearing it.
- Rendering on a Windows machine was not tried. Checked with a headless capture on Linux only (`capture proj-credit 1920 1080 out.png`).

## How to test by hand on the church PC

1. Settings, Copyright: enter the church CCLI license number. Watch the preview line under the sample lyrics change as you switch parts, position and size.
2. Open a song with authors, copyright and a CCLI number (Credits button in the song editor). Click its first slide live: the line appears at the bottom, fades with the slide, and is gone on the second slide. Try "Every slide" and "Last slide".
3. Put a dark or bright video behind it and check the line reads on the projector. Raise the lyrics' bottom safe margin if it crowds the words.
4. Leave a song live for over 15 seconds, then open Settings, Song usage: it appears with count 1. Go live again in the same service: still 1. Load another service and sing it again: 2.
5. Save as CSV and open it in a spreadsheet. Copy the list and paste it. Clear a period and confirm it empties.
6. Turn "Log songs as they are sung" off and repeat step 4: nothing new is logged.

## Merge notes

Base `main`. Likely conflicts with other groups:

- `protocol/src/output_config/mod.rs`, `frontend/src/output/outputState.ts` (new settings fields), and `frontend/src/api/protocol.fixtures.ts` (regenerate with `UPDATE_PROTOCOL_FIXTURES=1 cargo test -p protocol --test typescript`).
- `render_engine/src/main_scene/` (`SlideText` and `Fitted` gained a field, `LyricGeometry` gained `credit`; any branch building a `SlideText` literal needs `credit`), `render_engine/src/scene/` (`MainScene.credit`, `LyricStyle` credit fields).
- `app/src/output/scene/projection.rs`, `app/src/library/fit.rs`.
- `app/src/main.rs`, `app/src/commands/mod.rs` (handler list), `app/src/startup/mod.rs` (recorder start).
- `frontend/src/screens/settings/SettingsScreen.tsx` (tab list), `frontend/src/styles/index.css`, `frontend/package.json` (test script).
- `persistence/src/repo/mod.rs` and `persistence/src/lib.rs` (usage exports).
