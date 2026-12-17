# Magi Projection

**PALTO** (`desktop/`, Rust + Tauri + wgpu + FFmpeg 9 + React) runs the service offline. The team library (`web/`, React + Convex + Convex Auth) is where the team prepares it, and PALTO syncs with it. The OBS plugin (`obs/`, Rust) shows PALTO's lyrics and song credits on the livestream. Windows installer: [Releases](https://github.com/jabezdev/projection/releases/latest).

## Desktop

Needs Rust, Bun, FFmpeg 9 and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```bash
# First-time setup, from the repository root:
bun install --cwd desktop/crates/app
bun install --cwd desktop/crates/app/frontend

# Start desktop development, from the repository root:
bun run dev
```

- Operator UI development with the real backend: use the desktop `bun run dev` command above. Vite hot-reloads React/CSS edits in the running desktop window; frontend edits do not require rebuilding Rust.
- Stop development with Ctrl+C; the launcher stops Tauri, Vite and Cargo together so port 5174 is released. The same launcher runs from the root and from `desktop/crates/app`.
- Browser UI sandbox: `bun run dev:ui` from the repository root (port 5175, separate from desktop development on 5174). This loads the same React UI with seeded demo data and a separate, localStorage-backed TypeScript simulation. It does not connect to the running desktop app or share its library/settings. Native GPU output/style previews are unavailable (the monitor areas stay blank), and media import, capture, system settings, Bible data, and cloud sync have limited or no simulation. Use desktop dev mode when checking output appearance or backend behavior.
- Checks: `bun run check` from the root (types, lints with warnings as errors, builds, UI and web tests). Rust tests: `bun run test:rust`.
- Protocol fixtures: `UPDATE_PROTOCOL_FIXTURES=1 cargo test -p protocol --test typescript`
- Windows installer: `tools/build-windows.sh`, then `tools/release.sh`. Updates are signed with `~/.tauri/palto-updater.key`.
- Data: `%APPDATA%\com.magi.projection\`, a folder chosen in Settings, System, `PALTO_DATA_DIR`, or `PALTO-data` beside the program in the portable zip (`desktop/tools/build-portable.sh`).

## Bundled demo service

A fresh desktop installation includes **Demo Sunday Service**, opened at its silent welcome slide with the outputs hidden. The schedule follows the Sunday template at the next Sunday, 10 AM, and includes both optional sections. It is seeded once: existing installations are left alone, and deleting the demo does not recreate it automatically. On an existing installation, open the service selector and click **Demo service** to add it. Repeating that action reuses the existing demo; after deleting it, the same action creates a fresh copy. Adding it does not change the loaded service or the outputs.

| Section | Included example |
| --- | --- |
| Welcoming | Welcome image and three editable announcement slides |
| Countdown | Silent 10-second countdown video, also sent to confidence |
| Praise & Worship | Two original demo songs with repeated verse/chorus arrangements, a video background, and a built-in shader |
| Tithes and Offering | 2 Corinthians 9:6–8, giving image, and looping instrumental audio |
| Special Number (optional) | Title image and a short instrumental example |
| Message | Psalm 23:1–6 in KJV with ADB1905 parallel text and four sermon slides |
| Special Program (optional) | Community outreach image and two prayer slides |
| Closing | Original response song, Numbers 6:24–26, and closing image |

Everything needed for the demo works offline. The embedded pack is approximately 1 MB: ten 1920×1080 PNGs, a 10-second H.264/AAC countdown, an 8-second H.264 worship loop, and a 20-second MP3 instrumental. The library also contains a demo church logo. Media is copied into the normal app media folder, with hashes and installation-specific record IDs, so it behaves like imported content and can be edited, duplicated, synced, or deleted normally. The original Sunday template stays empty for real service planning.

For a real service, replace the samples with your church logo, real announcements, giving details or a QR image, the preacher’s slide deck, your normal countdown and worship background video, offering music, and any special-number recording or outreach/testimony video. No external files are required to try the bundled demo. Screen/window capture needs a source selected on the local computer and is not preconfigured in the schedule.

The editable bundle definition is `desktop/fixtures/demo-sunday.json`. Rebuild its PNGs and copy the existing browser media with `python desktop/tools/generate-demo-assets.py` (requires `rsvg-convert`). The binary embeds the assets from `desktop/crates/app/assets/demo`, so installer resources and network downloads are not needed.

## Web

In `web/`: `bun install && bun run dev:backend` (choose "Start without an account" to run Convex locally), copy the printed URL into `app/.env.local` as `VITE_CONVEX_URL`, then `bun run dev:app`. The first account becomes the admin.

- Tests: `bun run test`. Sync against a running backend: `PALTO_SYNC_URL=… PALTO_SYNC_CODE=… cargo test -p app e2e -- --ignored`
- Production: create a Convex project and a Cloudflare Pages project `palto-library`, add `CONVEX_DEPLOY_KEY`, `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` as repository secrets, then run the "Deploy web library" workflow (or `bun run deploy` with those set).
- Pairing: on the web, Team → Projection computers gives the team address and a code; in PALTO, Settings → Cloud sync.

## Site

`site/` is the public page and setup guide: static HTML, no build. The download buttons read the latest release from the GitHub API. Deploy: a Cloudflare Pages project `palto-site` and the "Deploy PALTO site" workflow (also on pushes to `site/` once the repository variable `SITE_ENABLED` is `true`).

MIT. Lucide icons: ISC. Bundled Bibles (KJV, Ang Dating Biblia 1905) are public domain, from [open-bibles](https://github.com/seven1m/open-bibles); `desktop/crates/bible/data/*.tsv.gz` is made from their OSIS files with the crate's own importer.
