# Group 27: Business

Status: done. Branch `group-27-business`, base `main`.

## Goal

PALTO stays free. This group is a design doc: for licensing, trials and watermarks, regional pricing, support and community, and the beta channel, the options, the recommended choice and why. The only code is the beta update channel: the operator can opt into beta updates from Settings, using the existing Tauri updater and release flow, with stable unchanged and the default.

## Features covered

| Feature | Research | Status |
|---|---|---|
| Paid licensing and pricing | [paid-licensing](research/features/paid-licensing.md) | Decided in this doc: not offered, PALTO is free. Nothing to build. |
| Trial and watermark | [trial-watermark](research/features/trial-watermark.md) | Decided in this doc: no trial, no watermark. Nothing to build. |
| Regional pricing | [regional-pricing](research/features/regional-pricing.md) | Decided in this doc: one price, zero everywhere. Nothing to build. |
| Support and community | [support-community](research/features/support-community.md) | Decided in this doc. Channels and a follow-up list; nothing built. |
| Beta channel | [beta-channel](research/features/beta-channel.md) | Built. |

## What was built

Beta update channel (Windows only, like all updates).

- Settings, System, Updates: a checkbox "Also offer beta updates" with a short warning, in `frontend/src/screens/settings/system/UpdateSettings.tsx`. Ticking it saves the choice and checks for updates at once. Off by default.
- `desktop/crates/app/src/system/channel.rs` (new): the two manifest URLs, semver ordering of versions, and the commands `get_beta_updates` and `set_beta_updates`.
- `system/updates.rs`: the check reads the manifest for the chosen channel. Saved installers and the "earlier version" list now sort and compare with semver, so `0.6.0-beta.2` sits below `0.6.0` and above `0.5.0`. Turning beta off while a downloaded beta waits to be installed drops that pending beta.
- `settings.rs`: `AppConfig.beta_updates` (default false, so old config files load unchanged).
- Release flow: `desktop/tools/bump-version.sh beta` (0.5.0 gives 0.6.0-beta.1, then beta.2 and so on) and `release` (0.6.0-beta.2 gives 0.6.0); `build` and `minor` refuse to run on a beta. `build-windows.sh --beta` bumps with `beta`. In `.github/workflows/ci.yml` the Windows installer job marks a tag containing `-` as a GitHub pre-release (never "latest") and then copies its `latest.json` to a rolling release tagged `beta`.
- Tests: manifest URLs, beta and stable ordering, and the saved-installer pruning with a beta in the list.

## Decisions and assumptions

Each design block lists the options, the recommendation (taken) and why.

### 1. Licensing and pricing

Options:
- A. Free and open source, optional donations (FreeShow, OpenLP, Quelea, LyricDisplay).
- B. Free but closed (VideoPsalm, Holyrics).
- C. Freemium: free tier plus paid Pro (WorshipTools, G-Presenter with a hardware-bound key).
- D. One-time or site licence (MediaShout, SongBeamer).
- E. Subscription (ProPresenter, EasyWorship 8, Proclaim).

Recommended: A. All features in one build, no account, no key, no hardware ID, no licence server.

Why:
- The user's rule is that PALTO stays free, and the target is a volunteer operator on a weak PC at a small church. Every paid model in the research needs a key, an account or a check, and each is a new way to fail on a Sunday morning.
- The research shows the market moving to subscriptions that cost US$150 to $400 a year; free and open source is the clear gap and the main reason a small church picks PALTO.
- Licensed Bibles already stay on the computer that imported them (ARCHITECTURE 11), so no licensing is needed on our side.
- Funding, when it is wanted: GitHub Sponsors plus one local method for the Philippines (GCash, Maya or InstaPay, as G-Presenter does), linked from the site and the About page. If hosted sync (Convex) ever costs real money, the only acceptable paid thing is an optional hosted service, never the app and never anything on an output.
- Source licence: GPL-3.0 is the usual choice in this market and works with the LGPL FFmpeg DLLs we ship. The name and logo stay reserved (LyricDisplay and SoftPresenter do this). There is no LICENSE file in the repo yet; adding one is a legal choice for the owner, so it is left as a follow-up.

Not taken: C, D and E (keys, accounts, expiry, read-only after cancelling), and B (closed source gives a volunteer developer nothing here).

### 2. Trials and watermarks

Options:
- A. Time-limited trial, 14 to 30 days (ProPresenter, Proclaim, EasyWorship, ZionWorx).
- B. Launch-count trial (SalmosPro).
- C. Watermarked demo or free tier (EasyWorship demo, Pewbeam, VerseCAST).
- D. Watermark only on On Air after the trial (Proclaim).
- E. None, because nothing is sold.

Recommended: E. Written down as ARCHITECTURE 17: nothing on an output depends on a licence, a clock or the network.

Why: a watermark or an expired trial on the projector during a service is the worst possible failure, and it lands on a volunteer who did nothing wrong. Time limits also break on PCs with a wrong clock, which is common on church machines. With no sale there is nothing to protect.

If an optional hosted service is ever sold, a trial applies to that service only (sign-in and sync), and the app keeps working offline without it.

### 3. Regional pricing

Options:
- A. Flat global price (most products).
- B. Purchasing-power bands, with free for developing and persecuted-church countries (ZionWorx; VerseCAST has $0 countries).
- C. Price by attendance, with a free tier for small churches (theopenpresenter under 50 attendance, EasyWorship tiers).
- D. Local-currency billing (Pewbeam: Naira and USD).
- E. Free everywhere.

Recommended: E now. Donation amounts are suggestions shown in local currency on the site, with no price lookup. If a hosted service is ever sold, use C (self-declared weekly attendance, free below a threshold) instead of B.

Why: the price is zero in every country, so the regional-pricing problem does not exist. Country bands need IP or billing-country detection, which is wrong for a church in a rich country serving a poor community (and the reverse), makes the app know where the user is, and needs a web service. Attendance is something the church can honestly state. No geo-blocking and no location lookup anywhere.

### 4. Support and community

Options:
- A. Paid phone or chat support, Sunday emergency line (Proclaim, MediaShout Plus).
- B. Forum (EasyWorship, SongBeamer, EasiSlides) or Facebook group (G-Presenter, VideoPsalm).
- C. GitHub Issues and Discussions.
- D. Email or WhatsApp or Telegram support (SalmosPro, Sermon).
- E. In-app problem report with a redacted log the user can preview (Voxxa, SoftPresenter, Gospel Presenter).
- F. Guides and tutorial videos (every commercial product).

Recommended: C and F first, E next, one Facebook group for operators later if people ask. No paid support and no promised response time.

Why:
- GitHub already holds the code, the releases and the update feed. Issues take bug reports and Discussions take questions and ideas at no cost and no extra service to keep alive. It is also where the people who can fix a problem already are.
- The operators are volunteers who often live in Facebook and Messenger, so a single Facebook group is a cheap way to reach them, but it holds questions, never the only copy of an answer. Answers go into the guide (`site/guide.html`), which works without an account.
- A real support person on Sundays is impossible for a free project; saying so plainly in the guide is better than a promise that fails. The built-in answer is the System check, automatic backups, the earlier-version rollback in Updates, and the logs folder button.
- E is the one thing that makes bug reports useful from non-technical operators: a "Report a problem" button that builds a zip of the cleaned log, version, system check result and the last 60 UI steps without typed text, shows what is in it, and only then opens a prefilled GitHub issue or saves the zip. Never sends automatically (no telemetry, matching the none-by-default stance of Praisenter and OpenWorship).

Not taken: A (cost and promise), D (private channels that are not searchable and put one person in the middle).

### 5. Beta channel

Options:
- A. Stable only; betas go out by hand to whoever asks.
- B. In-app opt-in channel in Settings (ProPresenter, G-Presenter, Church Presenter, SmartVerses).
- C. Beta installed side by side as a separate app (MediaShout).
- D. Nightly build of every push (Scripture Pod, theopenpresenter).
- E. Forum-only betas posted as files (SongBeamer, VideoPsalm, EasiSlides).

Recommended and built: B, with stable the default.

Why: it is the same mechanism the Tauri updater already has, so the cost is one setting and one extra manifest. It is a choice per computer, so the machine on the Sunday desk stays on stable while a tech-minded volunteer tests on another. D produces too many builds for volunteers, C doubles the install size and the data folder question, and A and E mean copying installers by hand.

How it works:
- Stable users are untouched: their endpoint is still `releases/latest/download/latest.json`, and GitHub's "latest" never points at a pre-release.
- Beta users read `releases/download/beta/latest.json`. This is a rolling release named `beta` whose only asset is a `latest.json`. CI replaces it on every release, stable or beta. So a beta user gets the next beta, and also the next stable (0.6.0 outranks 0.6.0-beta.9 in semver). They do not have to switch back by hand.
- Versions: beta tags are `vX.Y.Z-beta.N`. The NSIS installer and the update URL already use the tag (`PALTO_0.6.0-beta.1_x64-setup.exe`, `releases/download/v0.6.0-beta.1/...`), so the existing signing, rollback installers (last three kept) and `latest.json` building work unchanged. MSI is not built for betas (the script only builds NSIS, and MSI rejects pre-release versions).
- Downloaded betas follow every existing safety rule: never installed while outputs are shown, signed with the same key, and the earlier-version list still offers the last stable to go back to.
- Opting out does not downgrade. A beta stays installed until the next stable passes it, and the UI says so. This avoids silently replacing a version the user may have saved data with.

Alternative not taken for the manifest: asking the GitHub releases API for the newest pre-release. It would need JSON parsing of a large list, hits API rate limits for many churches behind one IP, and the updater wants a manifest URL anyway.

Release procedure:
1. Beta: `desktop/tools/bump-version.sh beta` (or `build-windows.sh --beta` for a local build), commit, tag `v0.6.0-beta.1` with notes in the tag message, push the tag.
2. More betas: the same command again gives beta.2, beta.3.
3. Stable: `desktop/tools/bump-version.sh release` gives 0.6.0, commit, tag `v0.6.0`, push. Both channels now see it.

### Other decisions

- Betas are only cut for risky features (outputs, media, sync); small fixes go straight to a stable build. This keeps testers from facing a build every week as FreeShow's does.
- Settings stay `beta_updates: bool` in `app-config.json`, not a channel name, since there are exactly two channels. A third (nightly) is deliberately not offered.
- The Settings text is written for a volunteer ("Leave this off on the PC that runs Sunday service").
- Layout: no new space. The checkbox sits in the existing Updates group of Settings, in the existing `setting-check` style used by Playback.

## Not done and follow-ups

- No beta tag has been pushed, so the CI changes (pre-release flag, rolling `beta` release) are untested in production. First real beta is the test (see below).
- Choose and add a source `LICENSE` (recommended GPL-3.0 with the name and logo reserved), and a short "PALTO is free, here is how to help" section with Sponsors and a local payment link on the site and in About.
- Enable GitHub Discussions on `jabezdev/projection` and add Issues and Discussions links and the "no Sunday support, here is what to do" text to `site/guide.html` and About.
- "Report a problem" button (design in section 4): a redacted support zip with preview, built on the existing logs and System check; needs its own group.
- A beta may migrate the library database forward and an older version might not read it. Before the first beta that changes the database, take an automatic backup first (weekly backups exist already) and say so in the beta notes.
- Windows only: Linux has no update path in the app, as before, so the checkbox is hidden there (state `unsupported`).

## How to test by hand on the church PC

1. Install the current stable build. Open Settings, System, Updates: the box "Also offer beta updates" is off. Nothing else about the screen changed.
2. Maintainer: run `desktop/tools/bump-version.sh beta`, commit, tag `v0.6.0-beta.1` (annotated, with notes) and push the tag. Wait for the Windows installer job. Check on GitHub that `v0.6.0-beta.1` is marked Pre-release (not Latest) and that a pre-release named "Beta channel manifest" holds `latest.json`.
3. On the PC: press "Check for updates". It must say up to date (stable users see nothing).
4. Tick the box. The check runs at once and downloads 0.6.0-beta.1; Install and restart is offered when the outputs are hidden. Install it; Updates shows "Installed: PALTO 0.6.0-beta.1" and the earlier-version list offers 0.5.0.
5. Untick the box and check: it stays on the beta and finds nothing.
6. Maintainer: run `bump-version.sh release`, tag `v0.6.0`, push. On the beta PC (box ticked) it must offer 0.6.0 as a normal update. A PC with the box off must also offer 0.6.0 through the stable manifest.
7. Tick the box, download a beta, then untick before installing: the pending beta disappears and the screen returns to the idle line.

## Merge notes

- Base: `main`. Adds the `semver` dependency to the app crate (already in `Cargo.lock`).
- Likely to conflict: `desktop/crates/app/src/system/updates.rs` and `UpdateSettings.tsx` (any other group touching updates or the System settings), `settings.rs` (`AppConfig`, every group adding a field), `commands/mod.rs` (handler list), `.github/workflows/ci.yml` (Windows installer job), `desktop/tools/bump-version.sh` and `build-windows.sh`, and `ARCHITECTURE.md` lines 17 and 18 (renumber if another group adds lines first) and the group 27 line in `ROADMAP.md`.
