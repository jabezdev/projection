# Group 16: Planning outside PALTO

Branch `group-16-planning`, base `main`. Status: done (Planning Center untested against the live service).

## Goal

Get a service into PALTO from where churches already plan it, plan repeating services ahead, see them on a calendar, schedule the team, and prepare sermon and liturgy content. Nothing here may block a live service or touch the network unless the operator clicks.

## Features covered

- Planning Center import ([planning-center.md](research/features/planning-center.md)): built. Read-only, personal access token, plan list, items with songs, arrangement lyrics, key, CCLI. Not done: PCO Live timers, upload back, attachments, OAuth.
- Other planners ([other-planning.md](research/features/other-planning.md)): partial. Built: pasted run sheet (free text), JSON plan, JSON from a web address with an optional bearer token. Skipped: Elvanto, ChurchSuite, ChurchApps, TimelyChurch and the other vendor APIs; a church whose planner can output JSON or text works through the two generic sources.
- Recurring services ([recurring-services.md](research/features/recurring-services.md)): built. Templates have a repeat rule; Plan ahead creates the coming services. Skipped: extra service times that inherit items (use a second template).
- Calendar ([calendar.md](research/features/calendar.md)): partial. Built on the web: month grid and an `.ics` file of every service. Skipped: calendar events that trigger playlists, `.ics` import, a calendar inside the desktop app (Plan ahead lists the coming dates there).
- Team roles ([team-scheduling.md](research/features/team-scheduling.md)): built on the web. Roster per service, accept or decline, "You're serving", copy last team, copy as a message. Skipped: email or SMS invitations, volunteer apps, per-volunteer operating permissions, showing the roster on the desktop.
- Sermon tools ([sermon-tools.md](research/features/sermon-tools.md)): partial. Built: sermon outline from pasted notes (points become text items, bare references become Bible passages). Skipped: recording, transcription, AI notes, publishing, post-service report.
- Liturgy ([liturgy-content.md](research/features/liturgy-content.md)): partial. Built: a Western church-year engine (Easter, Advent, seasons, Sunday names, colour, year A/B/C and weekday cycle I/II) shown as an opt-in hint with "Use as name". Skipped: lectionary readings, Liturgy of the Hours, Orthodox and Coptic calendars.

## What was built

- Desktop Rust, `desktop/crates/app/src/planning/`: `pco.rs` (JSON:API into the shared `Plan`), `fetch.rs` (HTTPS GET with 15 s timeout, 2 MB cap, HTTPS or localhost only), `credentials.rs` (`planning.json` in the data folder), `references.rs` (checks a line against the Bible book list), `mod.rs` (Tauri commands: `planning_status`, `connect_planning_center`, `disconnect_planning_center`, `pco_plans`, `pco_plan`, `fetch_plan_url`, `check_references`), `tests.rs`.
- Desktop frontend, `service/plan/`: run-sheet parser, JSON reader, song matching (CCLI, exact title, title inside the line; never archived songs), `build.ts` (plan into service items, new songs from lyrics, placeholders for songs without lyrics), `commit.ts`. Dialogs in `modals/plan/` (Import a plan: source tabs then a review list with a checkbox per row), `modals/templates/PlanAheadDialog.tsx`, `modals/templates/LiturgyHint.tsx`, `modals/sermon/SermonOutlineDialog.tsx`. Logic: `service/recurrence.ts`, `service/liturgy.ts`, `service/sermon.ts`, all with node tests.
- Model: `ServiceTemplate.repeat` (`everyWeeks`, `monthlyNth`, `fromMs`), optional, in `protocol::model`, the frontend model, the web shared type and the Convex `templates` table.
- Web: `pages/ServiceCalendar.tsx`, `pages/Serving.tsx`, `pages/service/TeamPanel.tsx`, Templates "Repeats" select; `web/shared/src` gets `ics.ts`, `calendarGrid.ts`, `roles.ts`, `recurrence.ts`; Convex gets the `roster` table and `roster.ts` (list, mine, assign, remove, respond, copy, previous) with tests.

## Decisions and assumptions

- Planners are read-only and never background tasks (ARCHITECTURE 17). Alternative: poll and sync plans; rejected because a live service must never wait on or be changed by the network.
- One shared `Plan` shape for every source, with a review step before anything is created. Alternative: import straight into a service; rejected because name matching is a guess and the operator should see it.
- Planning Center uses a personal access token pasted by the church, stored as plain text in `planning.json` next to the existing `sync.json`. Alternative: OAuth; rejected because it needs a registered app and a redirect, and Church Presenter and others already work with the church's own token.
- A song is matched by CCLI, then exact title, then a title inside the line. A song not in the library is added with its lyrics when the planner supplies them, otherwise a text placeholder (never an empty song that could go on air blank).
- Recurrence is computed in the frontend in local time (DST safe), not in Rust, because only the webview knows the local time zone without a tz database. Services are only created by Plan ahead, never automatically. A service counts as already planned when a service has the same name on the same day.
- Repeat rule is one optional object on the template, flat optional fields, so old clients ignore it. Alternative: a separate schedules table; rejected as more to sync for no gain.
- The roster lives only in the web (its own Convex table, not synced to desktops). It does not touch the service record, so no desktop or wire change. Alternative: put a team list on `Service`; deferred until the desktop needs to show it.
- Church year is Western only and opt-in (a checkbox in New service and Service details, remembered per computer) so churches that do not use it never see it.
- The Convex `_generated/api.d.ts` was edited by hand to list the `roster` module (no deployment was available to regenerate it).

## Not done and follow-ups

- Run Planning Center once against a real account; the response shapes were written from the public API documentation and tested with fixtures only.
- Lectionary readings for the church year, then "add this Sunday's readings".
- Show the roster on the desktop (needs a synced optional field) and a stage note for who is on the team.
- Calendar: `.ics` import, a subscribable feed, an in-app month view on the desktop.
- Extra service times per template; PCO arrangements as song arrangements; PCO Live timers.

## How to test by hand on the church PC

1. Service menu, Import a plan, paste an order of service (one item per line, a few songs from the library, a "John 3:16" line). Check the review list, untick a row, create the service.
2. Settings are not needed: Import a plan, Planning Center tab, paste the token from api.planningcenteronline.com/personal_access_tokens, pick a plan, check songs without lyrics become placeholders. Disconnect.
3. Web address tab with a small JSON file hosted anywhere over HTTPS.
4. Templates: set Sunday to every week, then Plan ahead: eight weeks of Sundays appear, already planned ones are greyed.
5. New service: tick Show the church year, change the date, see the day name, press Use as name.
6. Insert an item, Sermon outline, paste notes with `# Heading` lines and a reference line.
7. Web: Services, Calendar view and Calendar file (open it in a phone calendar). Open a service, Team tab, add people, accept as a signed-in volunteer.

## Merge notes

Base `main`. Likely conflicts with other groups: `modals/templates/useTemplateFlows.tsx`, `modals/templates/NewServiceDialog.tsx`, `modals/templates/TemplatesDialog.tsx`, `columns/rundown/service-menu/ServiceMenu.tsx` and `ServicePopover.tsx`, `columns/rundown/insert/MiniLibrary.tsx` (one more button), `app/dialogs/Dialogs.tsx` and `useDialogs.ts`, `protocol/src/model/template.rs` and its construction sites, `web/backend/convex/schema.ts` and `_generated/api.d.ts` (a new module line), `web/shared/src/index.ts`, `web/app/src/pages/Services.tsx` and `ServicePage.tsx`, `desktop/crates/app/frontend/package.json` (test list).
