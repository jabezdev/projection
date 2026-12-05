---
name: mockup
description: Make low-fidelity wireframe variants of a PALTO screen or feature in mockup/ so the user can compare them in the gallery and pick one. Use when asked for mockups, wireframes, "N ways to do X", layout or design options, or a next round on a picked mockup.
---

# Wireframe variants for PALTO

The user compares variants in the gallery at http://localhost:5176 (`bun run mockup` from the repo root) and picks one. Your job is to write the variants. They are not there to look good: they let the user see a choice quickly.

## Before writing

1. Read `mockup/research/operator-capabilities.md`. It is the checklist of actions and state.
2. Read `mockup/picks.json`. For each topic it holds `pick`, `notes[variantId]` and round `feedback`. Respect them.
3. Read `mockup/src/kit/index.ts`, `mockup/src/blocks/index.ts` and `mockup/src/data/operator.ts` to see the parts you can use.
4. If the topic covers a screen that already exists, read its real component under `desktop/crates/app/frontend/src`.

## Files

- Topic: `mockup/src/topics/<kebab-name>/topic.ts`. It default-exports `{ title, question, size?: [w, h], order? }`. `question` is the decision being made. The default size is 1440×810. Use a smaller size for a dialog or a panel.
- Variants: `v1-<idea>.tsx` … `v5-<idea>.tsx` (five unless the user says otherwise). For an existing screen, also write `v0-current.tsx`, a wireframe of today's UI.
- Each variant exports `title` (2–4 words), `idea` (one sentence on how it differs) and a default component wrapped in `<Screen>`.

## Rules

- Build only from `kit` and `blocks`. No colours, CSS files, images or icon libraries. Use inline `style` only for size, padding or a border.
- Call `useOperator()` so clicks work. Show tally with the kit `tally` prop: `air`, `next`, `sel` or `off`.
- Variants must differ in structure (layout, flow or interaction model), not in spacing. Each one answers the topic's question in its own way. Include at least one bold option.
- Every **Live** action in the checklist stays reachable. Say where Prep and Setup actions went, using a `<Note>` if that is unclear.
- Keep each file under ~150 lines, with no comments. Add a piece to `blocks/` only when two or more variants need it.
- Work in parallel only when the user asks for it. Then give each agent one variant file, so no two agents write the same file.

## Areas, rounds and parts

The gallery groups topics by area, then round, then part. Several sessions write mockups at the same time, so name folders so they sort themselves:

- Round 1 folder is the area id: `library`. Later rounds are `<area>-r2`, `<area>-r3`. A round split into parts is `<area>-rN-<part>`, e.g. `schedule-column-r3-inspector`. The gallery reads area, round and part from the folder name.
- If a folder breaks that pattern, set `area`, `round` and `part` in `topic.ts` (see `schedule-r3-header`).
- A new area (a screen not mocked before) gets a line in `mockup/src/gallery/areas.ts` with its title and order.
- Set `final: true` in `topic.ts` when the round is the last one before building.
- Before starting a round, list `mockup/src/topics/` and use the next free round number for that area. Another session may have made it already.

## Next round

When the user picks a variant or leaves feedback, make the next round and leave the old round as it is. Its `v0-picked.tsx` is a copy of the picked variant. The new variants apply `feedback` and the notes, and mix in parts of other variants when the notes ask for that. The gallery shows each round's source pick and feedback above it.

## Finish

1. Run `bun run --cwd mockup check`. It must pass.
2. Reply with the link `http://localhost:5176/#<topic>` and one line per variant: `N. title: idea`.
3. Once a mockup is final, build it in the real frontend, following that frontend's conventions.
