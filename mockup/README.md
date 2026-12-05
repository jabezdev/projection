# Mockups

Wireframes of the PALTO operator UI: black lines on white, no colours or styling. Use them to try layouts quickly before building anything in `desktop/crates/app/frontend`. Same stack (React 19, Vite, TypeScript), no Tauri.

```bash
bun install --cwd mockup     # once
bun run mockup               # from the repo root → http://localhost:5176
```

- `research/operator-capabilities.md`: everything the app can do. Each mockup has to make room for these actions.
- `src/topics/<topic>/topic.ts` sets the title, the question being answered and the frame size.
- `src/topics/<topic>/vN-name.tsx` is one variant. It exports `title`, `idea` and a default component. New files show up in the gallery without a restart.
- `src/kit` holds the wireframe parts: Box, Row, Col, Grid, Btn, Field, Img, Output, Tabs, Pop, Modal, Note…
- `src/blocks` holds ready-made pieces of the real app (schedule, slide stream, previews, keys, transport, timer). Rearrange them or replace them.
- `src/data` holds the demo service and `useOperator()`, a fake engine. With it, clicks change what is on air, next, cleared and frozen.

The sidebar groups topics by area (a screen or column), then round, then part. Folders are `<area>`, `<area>-rN` or `<area>-rN-<part>`. Area titles live in `src/gallery/areas.ts`. Above each round, the gallery shows the pick and feedback it came from, with links to the previous and next rounds. The gallery has Grid, Focus, Compare and Alone views. Keys: ←/→, 0–9, G, F, C, O, P (pick), Esc. Picks, per-variant notes and round feedback are saved to `picks.json`, where agents read them.

Tally without colour: black fill = on air, dashed = next, thick inset = selected or waiting, struck = off.

Asking an agent: "/mockup five ways to do the rundown". The `mockup` skill (`.claude/skills/mockup`) has the recipe.
