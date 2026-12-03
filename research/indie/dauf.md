# Dauf

Dauf is an open-source, web-based Scripture presenter for showing Bible text on a church big screen. It is not a full worship suite: it covers Bible display, multi-version switching and full-text search, and it also exposes the scraped Bible data through a public GraphQL API. The developer is Daniel B. Landes (GitLab group `dauf-l`; `package.json` author "Longbowou"). The project sits in a group of repos. This one, `dauf-app`, is the NestJS backend and API. A separate `dauf-platform` repo wraps it with the Vue frontend as submodules and a docker-compose setup. There is no desktop installer and no native output window: it runs as Docker containers plus a browser frontend. It costs nothing and is licensed MIT (LICENSE, "Copyright (c) 2024 Daniel Blandes"; `package.json` says `UNLICENSED`, which contradicts it). Version is `0.0.1`, never bumped and untagged. The last commit is 2025-06-14 ("Upgrade node Version"), and the repo has 45 commits at shallow depth (not independently verified as the full history). A demo frontend is hosted at `dauf.danielblandes.com` and the GraphQL endpoint at `app.dauf.danielblandes.com/graphiql`. I did not check whether those are still online.

## Development history

Dates come from git history (`git log`). There are no release tags.

| When | Version | What landed |
|---|---|---|
| 2022-09-10 | none (`0.0.1`) | First commit. Nest backend, auth store, scrolling forward and backward through chapters (2022-09-12/13). |
| 2022-09-14 | none | Dockerfile iterations, resolvers, scraping refactor. |
| 2022-09-15/17 | none | Bible dumps committed, scraping update. |
| 2022-09-18 | none | Global full-text search. |
| 2022-11-26 | none | "Live design for CJSA TOGO" (a church-specific look for the live screen). |
| 2023-02-26 | none | App and frontend update. |
| 2023-06-19 | none | Dependencies and Docker config update. |
| 2024-02-13 | none | README rewrite, MIT LICENSE added, repo merged and refactored. |
| 2024-05-04 | none | Scraping strategy updated for APM. |
| 2024-05-12 | none | Frontend dependencies updated. Two scriptures can be shown, one up and one down. |
| 2025-06-14 | none | Node version upgrade. This is the last activity. |

## Features (current version)

- **Scripture display**
  - Big-screen frontend for projecting Bible text from many versions.
  - Switch version with a few clicks.
  - Two passages can be shown at once, one above the other (2024-05 commit).
- **Search**
  - Full-text ("deep") search across a whole Bible version, from a MongoDB text index on verse `content`.
  - Navigation by bible, book, chapter and verse via slug filters.
- **Data and API**
  - Public GraphQL API (Mercurius with GraphiQL) with queries for bibles, languages, books, chapters and verses. Verse queries take filters such as `bibleSlug`, `bookSlug`, `chapterSlug`, `content`, `beforeChapterSlug`, `afterChapterSlug`, `skip` and `limit`.
  - Languages are modelled as entities, so versions group by language. Bible import files are in `src/scrapping/bible/`: s21, pdv, ost, nsb, niv, mar, lsg, kjv, darby, bfc, bds, amp, al. That mix is mostly French and English.
- **Ingestion**
  - A CLI (`pnpm cli`, using nestjs-console) scrapes whole Bible versions from `my.bible.com/bible` with Puppeteer, with options for reset, start book, single book, start chapter and single chapter.
  - Docker-compose has one service per Bible version, for example `docker compose up kjv`.
- **Deployment**
  - Docker only. Dockerfile is `node:18` with Google Chrome for Puppeteer. The README requires only Docker.
  - Responsive Vue and Bootstrap 5 frontend (README claim; frontend source is not in this repo).

Not present: songs and lyrics, slide editing, service plans or schedules, media, a separate output or stage display, remote-control apps, and any AI.

## Innovative ideas

1. **A Bible as a hosted GraphQL service, not an app-local database.** Most presenters embed Bible modules in a local file format. Dauf has a deliberately thin client: the presentation UI queries a GraphQL API that anyone can use for their own site or tool (README "Online GraphQL API", GraphiQL left on in `app.module.ts`). One Bible store then serves the projector UI, third-party tools and the demo. Verse queries are filterable by slug, which also gives stable, human-readable URLs and identifiers.

2. **Self-built translation library by scraping.** Instead of licensing or hand-importing modules, Dauf crawls a public Bible site chapter by chapter into MongoDB, using headless Chrome (`puppeteer-extra` with the stealth plugin and random user agents). The CLI is resumable by book or chapter, and one compose service per version (`kjv`, and others) makes adding a version a single command. This gives broad translation coverage quickly. It carries clear copyright and terms-of-service risk, which the README does not address.

3. **Denormalised verse documents tuned for search and sequential scrolling.** Each verse stores its own `bibleSlug`, `bookSlug`, `chapterSlug`, `bookIndex`, `chapterIndex` and `group`, all indexed, plus a text index on `content` (`verse.ts`). A query can fetch "the chapter before/after this one" via `beforeChapterSlug`/`afterChapterSlug`. That supports the early "scrolling forward and backward" commit and instant cross-version search without a join. It is a data-model choice aimed at a live screen, where the operator moves through text without waiting.

4. **Two scriptures stacked on screen.** The 2024-05-12 commit adds showing two passages at once, one up and one down. This allows comparison of two translations or a bilingual service (for example French and English, as the bundled versions suggest) in one display, without multiple output windows. The commit message is the only evidence, so the exact layout is unverified.

5. **Zero-install, browser-delivered operation.** The whole presenter is reachable from a URL and the stack is containerised, so a church can run it on a laptop or a cheap server and use any browser as the display. Output is a web page, so no screen-capture setup is needed beyond fullscreening a browser. This is an inference from the architecture; the repo has no explicit multi-screen or remote documentation.

## Tech stack

**Confirmed** (from `package.json`, Dockerfile, README and source):
- TypeScript on Node 18, NestJS 9 with the Fastify adapter.
- GraphQL via `@nestjs/graphql` and `@nestjs/mercurius` (code-first decorators), with GraphiQL.
- MongoDB through Mongoose 6, with a text index on verse content.
- Puppeteer 17 with puppeteer-extra, the stealth plugin and random-useragent for scraping `my.bible.com`.
- nestjs-console for the CLI, Jest for tests, pnpm, Docker and docker-compose.
- Frontend: Vue 2 (README links the Vue 2 docs), Bootstrap 5, a client-side store for saved scriptures. The source is in a separate repo that I did not inspect.

**Inferred:**
- The frontend talks to the backend only over GraphQL, and the live display is a route in the Vue SPA.
- Sync between control and display is probably local (same browser or store) rather than server push, because the backend has no WebSocket or subscription code. I found no such code in a scan of `src/`, but I did not read all 7.6k lines. Most of those are the committed JSON files.

## Sources

- https://gitlab.com/dauf-l/dauf-app (README, `package.json`, `Dockerfile`, `LICENSE`, `src/`, git log at commit 5b6c486, cloned 2026-12-03)
- https://gitlab.com/dauf-l/dauf-platform (referenced from README, not read)
- https://dauf.danielblandes.com (demo frontend, not checked)
- https://app.dauf.danielblandes.com/graphiql (demo API, not checked)
- Local: `research/indie/_candidates.md` row for Dauf (featured on `christian_foss`).
