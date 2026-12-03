# Show Slid

Show Slid is a small, free Windows program for projecting song lyrics and Bible verses in church. Its SourceForge summary (in Portuguese) calls it "Programa para Projeção de Letras de músicas e Versículos Bíblicos". It is published by a single SourceForge user, danielqualhato. The SourceForge pages do not state a country. The project is in Brazilian Portuguese, so Brazil is likely but not confirmed. The license is GNU GPL v3.0. The only platform is Windows (Win32 interface). The project was registered on SourceForge on 2017-09-28, which is also the date of its only public release. The current and only listed version is 3.5.0.0, from the single file `ShowSlid.exe` (9.1 MB). The project's last update is 2017-10-04. Researched on 2026-12-03 from the SourceForge project pages only. No other public source about the program was found. SourceForge blocks plain `curl` requests (HTTP 403), so the pages were read through a fetch tool.

## Development history

| When | Version | What landed |
|---|---|---|
| 2017-09-28 | 3.5.0.0 | Project registered on SourceForge. `ShowSlid.exe` (9.1 MB) uploaded. It is the only file in the Files tab, with no README, changelog or version folders. SourceForge's activity feed has one entry: "ShowSlid released /ShowSlid.exe". |
| 2017-10-04 | 3.5.0.0 | "Last Update" date shown on the project summary and reviews pages. No new file or version is attached to it. |

Patterns:

- The version number 3.5.0.0 suggests earlier versions existed before the SourceForge page. No earlier releases, other hosting, changelog or release notes were found.
- There has been no development activity since October 2017, and no later release or file change.
- No tickets, wiki, discussion or reviews are visible. The sidebar tools are only Summary, Files, Reviews and Support.
- The "Browse Code" menu links to Git and SVN pages. Those pages render only the project summary, with no repository URL, commit list or file tree. No source code was found, even though the license is GPL-3.0.
- The project page links a website, `https://showslid.sourceforge` (a bare host with no top-level domain), and a Facebook link to a personal profile. Neither was used. The `showslid.sourceforge.net` and `showslid.sourceforge.io` addresses both redirect to the SourceForge project page.
- Downloads: the file row shows 393 all-time downloads, with 0 this week.
- There are no pricing changes, subscriptions, ownership changes or controversies on record.

## Features (current version)

All feature statements below come from the SourceForge project description. The description is short and no manual, screenshots text or release notes explain more.

### Songs and lyrics

- Projects hymn lyrics for the church ("Projeta letras de hinos para sua igreja").
- Downloads lyrics directly from the internet ("Baixa letra direto da internet"). The description says users can "capturar letras de músicas facilmente na internet". The source site or sites are not named.
- Ships with the Harpa Cristã hymnal ("Já vem com harpa cristã"). Harpa Cristã is a widely used Brazilian Pentecostal hymnal.

### Bible/Scripture

- Projects Bible verses in three versions ("Projeta a bíblia em três versões"). The version names are not stated.

### Text styling and themes/templates

- Selectable themes ("Selecione seus temas favoritos"). The description also says users can use "seus próprios temas favoritos" (their own favorite themes), so custom themes appear to be supported. The theme format and editor are not documented.

### Screens (from screenshot titles only)

SourceForge lists four screenshots with only titles: "Show Slid", "show slid - Projecao", "Show Slid - Lista" and "ShowSlid Show-Slid". The file names are "Captura de Tela (26)" to "(29)", which are Windows Portuguese screenshot names. The titles suggest a projection view and a list view. This is an inference, and the images' contents were not inspected.

### Not documented

The sources say nothing about: service planning or playlists, chords, PowerPoint or PDF import, media or video backgrounds, live input, transitions, multiple monitor handling, stage display, remote control, timers, NDI or streaming, integrations, cloud sync, import/export, languages beyond Portuguese, or settings.

### Licensing and pricing

- Free of charge, under GNU GPL v3.0. No paid tier is mentioned.
- Intended audience on SourceForge: "Developers" and "End Users/Desktop". Language: Brazilian Portuguese only.
- SourceForge category: Multimedia > Graphics > Capture > Screen Capture. This looks like a loose category choice, since the program is a presenter.

## Innovative ideas

Little is documented, so these are the only points that stand out:

1. **Hymnal bundled in the app.** It ships with the Harpa Cristã, the Brazilian Pentecostal hymnal, so a church can project its standard hymns with no setup.
2. **Lyrics downloaded from the internet.** The description says lyrics are fetched straight from the web. The source isn't public, so how it works isn't known.
3. **Single 9 MB executable.** No installer, which suits shared or locked-down church PCs.

## Tech stack

### Confirmed

- Programming language and toolkit: "Lazarus" (the Free Pascal IDE and LCL), listed under "Programming Language" and named in the description ("programa desenvolvido em Lazarus"). Source: SourceForge project page.
- Database: SQLite, listed under "Database Environment". Source: SourceForge project page.
- User interface: Win32 (MS Windows), listed under "User Interface".
- Operating system: Windows only.
- Packaging: a single executable `ShowSlid.exe` of 9.1 MB, with no installer, updater or separate files listed in the Files tab.

### Inferred

- A 9.1 MB single executable is consistent with a statically linked Free Pascal/Lazarus program. The song and Bible data are probably in SQLite files, but where they live (inside the executable or next to it) is not known.
- Output rendering is probably done with Lazarus LCL forms on a second screen. This is reasoning from the toolkit, with no evidence in the sources.
- Lyric download needs HTTP access, probably through a Free Pascal networking library such as Synapse or Indy. No evidence found.
- There is no sign of a remote-control, network or cloud component. Nothing in the sources mentions one.
- Source code was not found (the Git and SVN pages are empty), so none of the above could be checked against code.
- OS requirements are not stated beyond "Windows".

## Sources

- https://sourceforge.net/p/showslid/
- https://sourceforge.net/projects/showslid/
- https://sourceforge.net/projects/showslid/files/
- https://sourceforge.net/projects/showslid/reviews/
- https://sourceforge.net/p/showslid/activity/
- https://sourceforge.net/p/showslid/git
- https://sourceforge.net/p/showslid/svn
- https://sourceforge.net/p/showslid/tickets/
- https://sourceforge.net/p/showslid/wiki/Home/
- https://sourceforge.net/projects/showslid/files/ShowSlid.exe/download (HTTP 302 only; not followed)
- https://showslid.sourceforge.net/ and https://showslid.sourceforge.io/ (redirects to the project page)
- Web searches for "Show Slid" and "ShowSlid" (Portuguese and English): returned only the SourceForge pages above and unrelated products.
