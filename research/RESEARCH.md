# Competitor research

A snapshot of each worship presentation product, one file per product in this folder. Each file describes that product only: no comparisons, rankings or PALTO notes.

## How each file is made

- The brief every agent follows is [_brief.txt](_brief.txt). Run it with `{NAME}`, `{SLUG}` and `{HINT}` filled in. It writes `research/{SLUG}.md`.
- File layout: intro, Development history (timeline table + Patterns), Features (current version), Tech stack (Confirmed / Inferred), Sources.
- [gpresenter.md](gpresenter.md) was written by hand first and is the model for the timeline section.

## How to run the agents

- One agent at a time, not a parallel fan-out.
- Quota order: Antigravity's Claude models (shared "Claude & GPT" 5-hour quota) first, then the main Claude account. Use Sonnet (`claude-sonnet-5-5`, effort high).
- On 2026-12-02 both Antigravity quotas (Gemini and Claude & GPT) ran out around 20:45 and reset about 5 hours later.
- Don't trust an agent's "done". Check the file exists and has all four `##` sections (history, features, tech stack, sources) and a real source list before starting the next one:
  `for f in *.md; do echo "$f $(wc -l <$f) lines $(grep -c '^## ' $f) h2 $(grep -c http $f) urls"; done`

Prompt template:

> Read /home/jabez/Projects/magi/projection-rust/research/_brief.txt and follow it exactly, substituting: {NAME} = …; {SLUG} = …; {HINT} = ….

## Status (2026-12-02)

| Product | Slug | Hint | Status |
|---|---|---|---|
| G-Presenter | gpresenter | gpresenter.com, github.com/mel0620/g-presenter-releases | Done (by hand) |
| FreeShow | freeshow | ChurchApps / vassbo, freeshow.app, github.com/ChurchApps/FreeShow, Electron + Svelte | Done (295 lines, 62 URLs) |
| Quelea | quelea | quelea.org, github.com/quelea-projection/Quelea, Java/JavaFX | Done (289 lines, 49 URLs) |
| ProPresenter | propresenter | Renewed Vision (USA), renewedvision.com, versions 1-7 and current ProPresenter (no number), macOS/Windows, subscription vs perpetual change | Done (298 lines, 89 URLs; Sonnet 5.5) |
| EasyWorship | easyworship | Softouch Development (USA), easyworship.com, EasyWorship 2009/6/7 and later, Windows | Done (288 lines, 54 URLs; Sonnet 5.5) |
| Proclaim | proclaim | Faithlife / Logos (USA), proclaim.logos.com, cloud-based, Windows/macOS, Proclaim Remote apps | Done (347 lines, 72 URLs; Sonnet 5.5) |
| MediaShout | mediashout | MediaShout (USA), mediashout.com, MediaShout 6/7 and later, Windows and Mac | Done (311 lines, 61 URLs; Sonnet 5.5) |
| WorshipTools Presenter | worshiptools-presenter | WorshipTools (formerly Worship Extreme), worshiptools.com, free, Windows/macOS, cloud | Done (323 lines, 75 URLs; Sonnet 5.5) |
| SongShow Plus | songshow-plus | R-Technics (USA), songshowplus.com, Windows | Done (234 lines, 42 URLs; Sonnet 5.5) |
| Holyrics | holyrics | Brazil, holyrics.com.br, Java-based, free with paid plans; sources often in Portuguese | Done (315 lines, 36 URLs; Sonnet 5.5) |
| VideoPsalm | videopsalm | Free Windows worship software by a solo developer; find the current official site | Done (260 lines, 37 URLs; Sonnet 5.5) |
| SongBeamer | songbeamer | Germany, songbeamer.de (sources mostly German), Windows | Done (221 lines, 21 URLs; Sonnet 5.5) |
| ZionWorx | zionworx | UK freeware, Windows; find the official site | Done (263 lines, 39 URLs; Sonnet 5.5) |
| EasiSlides | easislides | Free Windows worship software, easislides.com | Done (219 lines, 37 URLs; Sonnet 5.5) |
| OpenLP | openlp | Open source, openlp.org, Python + Qt, gitlab.com/openlp, Windows/macOS/Linux | Done (224 lines, 27 URLs; Sonnet 5.5) |
| OpenSong | opensong | Open source, opensong.org, SourceForge, lyrics/chords manager and presenter | Done (263 lines, 33 URLs; Sonnet 5.5) |
| TheOpenPresenter | theopenpresenter | Open source AGPL, theopenpresenter.com, github.com/TheOpenPresenter, browser-based | Done (299 lines, 63 URLs; Sonnet 5.5) |
| Open Worship (inno8) | openworship-inno8 | Open source, inno8.github.io/openworship, NDI lyrics output for OBS/vMix | Done (216 lines, 47 URLs; Sonnet 5.5) |
| OpenWorship | openworship | The cross-platform open source OpenWorship project (Windows/macOS/Linux), distinct from inno8; identify the main project with this name | Done (178 lines, 15 URLs; Sonnet 5.5) |
| Church Presenter | church-presenter | Open source GPLv3 on SourceForge (church-presenter), Windows | Done (268 lines, 24 URLs; Sonnet 5.5) |
| ProjectOn | projecton | Open source on SourceForge (projecton), multimedia projection for churches | Done (282 lines, 55 URLs; Sonnet 5.5) |
| Worship.NET | worship-net | Open source on SourceForge (worship-net) | Done (255 lines, 16 URLs; Gemini Carbon) |
| Lyricue | lyricue | Open source Linux lyrics projection, lyricue.org | Done (245 lines, 31 URLs; Sonnet 5.5) |
| Indie and solo-developer presenters | indie-presenters | Survey apps not covered above (see below) | Done (934 lines, 31 apps, 98 URLs; Sonnet 5.5) |

Order: the commercial products first (top of the To do list), then the open source ones, then the indie survey.

Indie survey prompt (replaces the normal substitution):

> Read /home/jabez/Projects/magi/projection-rust/research/_brief.txt and follow it, substituting: {NAME} = Indie and solo-developer worship presenters; {SLUG} = indie-presenters; {HINT} = Survey small developer-led worship presentation apps NOT covered elsewhere (exclude every product in research/RESEARCH.md). Search GitHub topics (worship, church-presentation, lyrics-projection, church-software), Product Hunt, Reddit (r/churchtech, r/ChurchMedia), Facebook announcements, regional apps (Philippines, Africa, Latin America, Korea, Indonesia, Eastern Europe), web apps and mobile-first presenters. Instead of the single-product structure, write one ## section per app (aim for 15+ apps) containing an intro, a short release timeline table, features, tech stack (confirmed/inferred) and sources.

## Leads for later

Unverified names to check before adding rows: SongPro, Lumen, Visual Worship, WorshipHim. Planning Center Services is planning only, not a presenter.

## Phase 2: indie apps in depth (started 2026-12-03)

- Step 1: a discovery agent wrote `indie/_candidates.md` (new apps plus the 31 already surveyed in indie-presenters.md, with slugs).
- Step 2: one agent per app, one at a time, with the normal brief but writing to `research/indie/{SLUG}.md`:
  > Read /home/jabez/Projects/magi/projection-rust/research/_brief.txt and follow it exactly, substituting: {NAME} = …; {SLUG} = …; {HINT} = …. Write the file to research/indie/{SLUG}.md instead of research/{SLUG}.md.
- Progress is tracked in the Status column of `indie/_candidates.md`.
- 2026-12-03: Phase 2 complete. All 92 indie apps have files in `indie/` (first 14 full brief, the rest the lite brief with an "Innovative ideas" section).

## Phase 3: comparisons (2026-12-03)

- [decisions/](decisions/README.md): design decisions by area, from tech stack to remotes, with the options each product takes and how it builds them.
- [features/](features/README.md): one file per feature (257) listing every product that has it and how, built from all 115 product files. Progress was tracked in `features/_tracker.md`.

## Phase 4: grouping (2026-12-18)

The features PALTO does not have yet are grouped in `../ROADMAP.md`, foundations first, then related features together.
