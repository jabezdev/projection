# Design decisions across worship presenters

Market research drawn from every file in `research/` (24 major products plus `indie-presenters.md` and 92 files in `indie/`). Each file below takes one area, lists the decisions a presenter has to make there, the options, which products take each option, and how they build it.

Written in order of how early the decision has to be made.

| # | File | Area |
|---|---|---|
| 1 | [01-tech-stack.md](01-tech-stack.md) | Language, UI toolkit, renderer, video engine, storage, packaging |
| 2 | [02-output-rendering.md](02-output-rendering.md) | Audience outputs, screens, layers, alpha/keying, broadcast |
| 3 | [03-content-model.md](03-content-model.md) | Songs, arrangements, slides, services/playlists |
| 4 | [04-operator-ui.md](04-operator-ui.md) | Operator window layout, editing, workflow |
| 5 | [05-scripture.md](05-scripture.md) | Bible module |
| 6 | [06-media-and-presentations.md](06-media-and-presentations.md) | Media, backgrounds, PowerPoint/PDF, live inputs |
| 7 | [07-styling-and-lower-thirds.md](07-styling-and-lower-thirds.md) | Themes, templates, lower thirds, transitions |
| 8 | [08-stage-display.md](08-stage-display.md) | Confidence/stage screens, timers, messages |
| 9 | [09-remote-and-network.md](09-remote-and-network.md) | Remotes, APIs, integrations, control protocols |
| 10 | [10-cloud-and-business.md](10-cloud-and-business.md) | Sync, accounts, import/export, licensing, pricing |
| 11 | [11-ideas.md](11-ideas.md) | Unusual ideas worth knowing |

Product names are file slugs; indie apps live in `indie/<slug>.md`.

## Critical decisions, in the order they lock each other in

1. **Runtime and renderer** (01): web view vs own GPU renderer decides output quality, NDI/SDI cost, footprint and which OSes you reach.
2. **Output model** (02): fixed roles vs unlimited outputs with per-output looks; layers and clear keys; whether every output shares one render path.
3. **Song model** (03): text files vs database vs slide documents; whether slides are generated from lyrics so each output can reflow differently.
4. **Service model** (03): flat list vs cues vs timeline; copy vs reference of library items; self-contained service packages.
5. **Live model** (04): click = live vs preview → live vs line-up with tally.
6. **Network model** (08, 09): LAN web pages vs native apps vs cloud relay for remotes and stage screens.
7. **Data ownership** (10): local files vs vendor cloud; licence and pricing unit.

## Coverage notes

- Files 01–10 come from every topic section (features, tech stack) of the 24 major products and of the indie files that use the same headings (about 30).
- About 90 indie files have a single "Features" list instead of topic sections. Those lists were only partly used here; [../features/](../features/README.md) covers every bullet of every file, feature by feature.
- File 11 is built from the headlines of the "Innovative ideas" sections in the 92 indie files. Open each file for the detail.
- Development-history tables were not used beyond the tech-stack patterns.
- No screenshots were looked at.
