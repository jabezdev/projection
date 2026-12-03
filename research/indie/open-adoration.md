# OpenAdoration

OpenAdoration is free, offline-first worship projection software for songs, Bible, media and notes, driven by one operator with a second monitor as output. It is developed by Gabri Elles (Colombia, GitHub `g0elles`), the only human committer. It runs on Windows 10 or later as a self-contained MSI or exe, is MIT licensed, and has no accounts or subscription. The UI is in English and Spanish. The latest release is **v2.1.0 (2026-08-30)**; `master` also carries unreleased work dated up to 2026-09-02. The project describes itself as a self-hostable alternative to EasyWorship. It is very small (3 stars, 0 forks, 11 downloads of the v2.1.0 MSI when checked on 2026-12-03).

## Development history

The GitHub repo was created in June 2025. The current codebase begins on 2026-05-03 with a commit that rebuilds it as WPF Clean Architecture, replacing a MAUI prototype.

| When | Version | What landed |
|---|---|---|
| 2026-05-03 | pre-1.0 | WPF rebuild replaces the MAUI prototype |
| 2026-06-01 | 1.0.0 | Songs, Bible (8 import formats), themes, schedule with live mode, media, Stage View, MSI |
| 2026-06-03 | 1.0.1 / 1.1.0 | Split-verse import fixes; video transport controls; multi-monitor placement fix |
| 2026-06-19 | 2.0.0 | Backup/restore, auto-update, en/es, Light/Dark, theme cascade, transitions, lower-thirds, FFmpeg video, ChordPro, VideoPsalm agenda migration, plugin foundation |
| 2026-06-20 | 2.0.1 | Stage View video background and i18n fixes |
| 2026-06-23 | (in 2.1.0) | Security audit fixes, Bible plugins live-tested, background-media library |
| 2026-08-30 | 2.1.0 | True crossfade, scrolling ticker lower-third, transition preview, managed backgrounds |
| 2026-08-30 to 09-02 | unreleased | Live style editor in Stage View, bold lyrics, Notes/Sermon library, `.docx` and `.vpc` song import, encrypted backups, colour picker, CI hardening |

## Features (current version)

Items marked *(unreleased)* are on `master` but not in the v2.1.0 installer.

**Songs**
- Library with typed sections, play order (verse order), title/author and lyric full-text search, copyright and CCLI fields.
- Import from OpenLyrics, OpenSong, ChordPro, plain text; `.docx` and VideoPsalm songbook *(unreleased)*.
- `**bold**` spans in lyrics with Ctrl+B *(unreleased)*.

**Bible**
- Imports Zefania, OSIS, USFX, thiagobodruk JSON, own JSON, and BibleSuperSearch JSON/ZIP/SQLite.
- One search box handling reference jump, keyword and exact phrase (SQLite FTS5); multi-verse selection; verses-per-slide setting.
- Optional plugins fetch from helloao (no key) or API.Bible (church's own key).

**Service schedule**
- Songs, scripture, media and notes *(unreleased)*; drag reorder; per-item theme, auto-advance and song verse-order override; on-the-fly additions.

**Themes and output**
- Colour, image or looping video backgrounds; header/body/footer zones with 12 tokens.
- Cut, Fade, Slide, Zoom transitions; announcement banner; static or scrolling lower-third; blank key.
- Video playback with restart, ±10 s, play/pause and progress.

**Operator**
- Stage View (a page in the operator window, not a separate performer output) with current slide, up next and a clickable list of all slides.
- Keyboard control, including keys 1–9 for slide jumps.

**Maintenance**
- Backup/restore to `.oabak` (password encryption *(unreleased)*), opt-in update check, English/Spanish, Light/Dark.

**Not present** (from the roadmap and source tree): NDI or clean livestream output, remote control, cloud sync, PDF/PowerPoint decks, EasyWorship/ProPresenter import, AI features.

## Innovative ideas

Most of the app is a conventional feature set. These are the parts that stand out.

**1. Live style editing with a chosen scope and copy-on-write themes** *(unreleased)*. While an item is on screen, the operator changes font size, text colour and background and picks "Song" or "This occurrence" (this service only). The first edit clones the effective theme so a shared or default theme is never altered for other content, and the result persists across restarts. Evidence: `ShouldCloneBeforeEdit` in `StageViewModel.cs`, ARCHITECTURE §12, CHANGELOG "F7".

**2. Style-only changes do not disturb the output.** The projector compares everything except the theme id to tell a new slide from a restyle of the same slide. A restyle skips the transition, and an unchanged background video is not reopened, avoiding a black flash. Evidence: `IsSameContent` and `ApplyTheme` as described in ARCHITECTURE §12.

**3. A browse list works as a temporary setlist.** Without building a service, projecting a song hands the whole displayed list to the projection engine. Next/Previous then cross item boundaries in both directions, going back lands on the previous item's last slide, and up next is filled in. Evidence: `SetStandaloneQueue` / `TryMoveStandaloneQueue` in `ProjectionService.cs`; the e2e test docstring records that user feedback drove the change from a one-hop design.

**4. Migration that reconstructs a service, not just songs.** A VideoPsalm `.vpagd` agenda imports in order with songs, media, schedule and rebuilt themes mapped onto content-level theme assignments, without overwriting defaults the operator already set. Songs are deduplicated by source GUID and media by content hash; a failed import deletes the half-built service so a retry is not falsely skipped. Evidence: `VideoPsalmServiceImporter.cs`.

**5. Licensing-aware migration.** Scripture from an agenda is stored as references only and resolves at projection time against whatever Bible the church has installed. AES-encrypted VideoPsalm Bible files are detected from the ZIP header and refused with an explanation, never decrypted. Evidence: `VideoPsalmServiceImporter.cs`, `VideoPsalmBibleDetector.cs`.

**6. Licensed Bibles kept outside the core app.** Bible sources are separate `.oaplugin` packages in their own repo, with a deliberately narrow host interface (settings and logger only; no database or app services). API keys are the church's own and encrypted with DPAPI at rest. Plugins still run in-process with full trust, so the narrow interface is not a sandbox. Evidence: `IPluginHost.cs`, `IPlugin.cs`, the connectors README, CHANGELOG 2.1.0.

**7. Backgrounds as an exclusive, managed asset class.** Choosing a theme background copies it into the app's store, deduplicated by content, and lists it under Media → Backgrounds, separate from slide media. A background still used by a theme cannot be deleted, and the message says how many themes use it. Evidence: CHANGELOG 2.1.0.

**8. One theme cascade for all content.** Service-item override, then the content's own theme, then a per-content-type default, then the app default, resolved by one small function used everywhere. A song keeps its look whether projected alone or in any service. Evidence: `ThemeCascade.cs`.

**9. Defensive habits for live use.** Each projection event subscriber is invoked separately so one exception cannot stop the others. The database is snapshotted before a schema migration and restored if it fails. Neither is novel in general, but both are explicit design choices here. Evidence: `ProjectionService.cs`, `InfrastructureServiceExtensions.cs`.

Smaller touches: header/footer zones hide themselves when resolved tokens leave no letters or digits (ARCHITECTURE §12); tokens use VideoPsalm's `[Token]` bracket convention (`TokenResolver.cs`); Bible import warns when a book ends up with no matching verses (CHANGELOG 1.0.1).

## Tech stack

**Confirmed** (project files, README, source)
- C# on .NET 10; WPF desktop UI; CommunityToolkit.Mvvm 8.4; Extended.Wpf.Toolkit (colour picker).
- Four layers (Domain, Application, Infrastructure, WPF), enforced by NetArchTest.
- SQLite via EF Core 10 with FTS5; settings in `settings.json`; Serilog logging.
- Video through FFME.Windows (FFmpeg); DocumentFormat.OpenXml for `.docx`.
- Rendering is WPF: a `Viewbox` body zone in a projection window on the secondary monitor; screens enumerated with `System.Windows.Forms.Screen`.
- Slides are generated at runtime from domain entities and never stored; the projection engine is a UI-thread singleton.
- WiX v5 MSI; GitHub Actions CI, release and CodeQL; Dependabot; xUnit tests; pytest + pywinauto GUI tests.

**Inferred**
- AI coding assistance: `.gitignore` excludes `CLAUDE.md` and `.claude/`, and the docs refer to them. The extent of use is unknown.
- Hardware needs on low-end PCs are not stated or measured anywhere found.
- Developed against one real church's needs, based on roadmap remarks about "church priorities" and operator QA feedback.

Nothing was built or run for this research; behaviour claims come from the source and the project's own docs.

## Sources

- https://github.com/g0elles/OpenAdoration (README, source tree, git log)
- https://github.com/g0elles/OpenAdoration/blob/master/CHANGELOG.md
- https://github.com/g0elles/OpenAdoration/blob/master/ROADMAP.md
- https://github.com/g0elles/OpenAdoration/blob/master/ARCHITECTURE.md
- https://github.com/g0elles/OpenAdoration/blob/master/docs/CONTEXT_MAP.md
- https://github.com/g0elles/OpenAdoration/releases
- https://github.com/g0elles/OpenAdoration-plugin-connectors
