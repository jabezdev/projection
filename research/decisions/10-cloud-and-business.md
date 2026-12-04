# 10. Sync, portability, backup, licensing and pricing

## 10.1 Sharing data between computers

### Option A: none (local only, copy the folder)
- **Who:** Crater (export profile/schedule), Praisenter ("build at home, export, import at church"), SoftPresenter, OpenSong (network share or `--portable`), PraiseBase, EpicWorship, Worship.net, Datasoul, OpenWorship (lwShare instead), VideoPsalm (keep files in pCloud/Dropbox/OneDrive), ZionWorx (Playlist Package).
- Folder relocation to a NAS/cloud folder: EasiSlides, ProjectOn (Move Data Folder; per-computer settings stay in `localConfig.json`), SongBeamer (paths relative to Dropbox), Worship Him (vendor tested Dropbox/Drive/OneDrive).
- **Warnings seen:** EasyWorship lists Dropbox/Drive/OneDrive/NAS as unsupported (conflict copies); ProPresenter warns against iCloud/Drive/OneDrive; Quelea says only one instance may open the DB; OpenLP 3.1 file lock.

### Option B: plain files designed for any sync tool
- **SDB2:** one XML file; watches it and reloads; Git or Nextcloud suggested; SDB Viewer reads it by URL.
- **LyricDisplay:** `Documents/LyricDisplay/Lyrics` survives reinstalls and reset.
- **SongBeamer:** song per file.
- **FreeShow:** media sync folder (excluded from cloud zips) for Syncthing/OneDrive.

### Option C: shared database on the network
- **EasyWorship:** database on a network server with per-record locking.
- **Lyricue:** shared MySQL; same image paths needed (NFS).
- **OpenLP:** external MySQL/PostgreSQL/ODBC for songs, Bibles, media.
- **MediaShout:** remote Lyrics DB with local failover.

### Option D: peer sync without a vendor
- **SDB2 MQTT:** playlist sync + patch-based DB sync with versions and reject messages (user runs broker).
- **Church Presenter Instance Link:** overflow room follows primary (heartbeats, backoff, acknowledgements, Controller mode); calendar via E2E encrypted relay.
- **ProPresenter Network Link:** peer trigger group.
- **Worship Deck:** manual sync, SHA-256 content-addressed assets, keep local / use remote / save both; refuses while presenting.

### Option E: third-party cloud as backend
- **Holyrics:** Google Drive hidden app folder; first computer uploads, others are erased and download (no merge); device permissions.
- **FreeShow legacy:** Google Drive service account.
- **MediaShout v6:** OneDrive/Google Drive.

### Option F: vendor cloud
| Product | What syncs | Limits |
|---|---|---|
| ProPresenter 22 | whole workspace, near real time; pause sync; Local Sync removed | 50 GB per org; storage tiers $49–$249/yr; Cloud Editor seats |
| Proclaim | presentations, songs, media, fonts, settings; simultaneous editing; web and mobile editing (Pro) | unlimited users/installs; 600 MB per cloud video |
| WorshipTools | services, songs, people, slides, media; works offline after login | Free 500 MB/10 users; Pro 5 GB/30; Pro Plus 50 GB/unlimited |
| FreeShow + ChurchApps | zip snapshot (`current.zip`) with item-level ledger merge, last write wins on same show; free | media excluded |
| SongShow Sync/Drive | two-way songs, programs, media | 50 MB (Bronze) / 5 GB (Silver) |
| Big Screen | everything (SaaS); org → location hierarchy; browser OPFS cache + Cache Client | 5 GB base, A$1/GB/month |
| theopenpresenter | projects, media, screens; Yjs real-time co-editing; self-host Docker/Postgres/Redis/S3 | Free 1 GB, Cloud 50 GB |
| acts2-phyto, Gospel Presenter, Cloud of Worship | local-first browser storage + cloud (Supabase, Cloudflare D1/R2, Mongo) | — |

- **Collaboration depth:** real-time co-editing (Proclaim, theopenpresenter, WorshipTools claims), workspace-level sync (ProPresenter), snapshot merge (FreeShow), overwrite (Holyrics).
- **Offline behaviour of cloud apps:** Proclaim runs synced presentations offline (new Bible refs need internet); WorshipTools must log in before going offline; Cloud of Worship needs sign-in first.

## 10.2 Profiles and multi-user on one machine
- FreeShow Profiles (role permissions, password admin, `--profile=` CLI, kiosk recovery files).
- Crater Profiles (separate songs/themes/media/schedules per church or operator; hardware settings global).
- Praisenter workspaces (choose at launch).
- EasyWorship profiles (`.ewprofile` transfer tool).
- Lyricue profiles per host; Holyrics runtime environments decide which PC runs triggers.

## 10.3 Import from other software (migration paths)
| Breadth | Products |
|---|---|
| Very wide | OpenLP (~30 importers: DreamBeam, EasySlides, EasyWorship .ews/.ewsx, Foilpresenter, LiveWorship, LyriX, MediaShout, PowerPraise, PowerSong, PresentationManager, ProPresenter 4–6, SongBeamer, SongPro, SongShow, SoF, SundayPlus, VideoPsalm, Words of Worship, WorshipCenter Pro, ZionWorx…), Quelea (25 sources), FreeShow (20+: ProPresenter 4–7 protobuf, EasyWorship 6/7, MediaShout `.mdb`, VideoPsalm, OpenLP, Quelea, SoftProjector, SongBeamer, Lessons.church…), VideoPsalm (EasyWorship, MediaShout, OpenLP, OpenSong, ZionWorx, Worship Him…), Church Presenter converter, ZionWorx (16), Proclaim |
| Targeted at one competitor | Crater and LyricDisplay (EasyWorship 6/7 + 2009 Paradox), Cloud of Worship (EasyWorship zip decoded locally: Paradox + RTF reader in Rust), WorshipTools (EasyWorship, OpenLP, ProPresenter 6/7, SongBeamer, SongShow) |
| Own lineage only | MediaShout (v3–v6), EasyWorship (2007/2009 DB), ProPresenter (5/6), SongPro (v3/v4) |
| Text only | OpenWorship-inno8, Worship.net, SoftProjector (`.sps`) |
- **Common interchange formats:** OpenLyrics XML, ChordPro, CCLI `.usr`/SongSelect text, OpenSong XML, plain text with markers.
- **Import hygiene:** duplicate checks (Quelea, EpicWorship), charset detection (Quelea juniversalchardet, SoftPresenter old code pages), title repair and NFC normalisation (SoftPresenter), all-or-nothing (Crater), "Find songs on this computer" scan (SoftPresenter).
- **Export:** OpenLyrics (OpenLP, Quelea, ProjectOn, Praisenter), OpenSong (theopenpresenter), ChordPro (Praisenter, G-Presenter TXT), PDF lyrics/lead sheets (Quelea, SDB2, OpenSong, FreeShow), CSV song lists, MP4 lyric videos (LyricDisplay), images (Holyrics, Proclaim).

## 10.4 Backup and resilience
- **Automatic:** FreeShow weekly auto-backup (default on), Himnova daily verified backups, SongPro incremental, Worship Him automatic, SDB2 dated backups (never saves an empty DB), Crater pre-migration DB backups + atomic settings, Praisenter copy-before-write, ProjectOn pre-migration backup, LyricDisplay `.bak` per setlist.
- **Manual archive:** OpenWorship `.owadata.tar` with optional password, VideoPsalm backup to USB including the program (portable), Holyrics `.hbac`, ProjectOn zip, Proclaim `.prs`.
- **Reset without losing songs:** LyricDisplay reset leaves lyric folders untouched; uninstalling VideoPsalm keeps data.
- **Cancellation:** Proclaim presentations become read-only; Big Screen data may be deleted two years after suspension; ProPresenter+ legacy keeps last version.

## 10.5 Licence models

| Model | Products and prices |
|---|---|
| Free open source | FreeShow (GPL-3), OpenLP (GPL-3), Quelea (GPL-3), OpenSong (GPL-2; Xojo licence needed to build), Crater (GPL-3 + attribution term), Church Presenter (GPL-3), SoftPresenter (GPL-3 + NDI exception; name reserved), LyricDisplay (GPL-3; trademark file), Praisenter (BSD-3), PraiseBase, SDB2, SoftProjector, Lyricue, Datasoul, ProjectOn, Worship.net (CC BY 3.0) |
| Free closed | VideoPsalm ("mission-ware": pray for missionaries; can't be bundled commercially), EasiSlides (ads on site, unsigned), Holyrics (desktop free; terms forbid use against Christian values) |
| Freemium | WorshipTools (Free with 15 items per service; Pro $195/yr; Pro Plus $295/yr), G-Presenter (Free vs Pro one-time per device, hardware-bound key, paid via GCash/Maya), Holyrics Plan ($2/$3/$7 per month for online features), theopenpresenter (Free 3 displays; Cloud £190/yr; Lifetime £990; self-host AGPL; free Cloud for churches under 50 attendance) |
| Subscription | ProPresenter ($289/yr first seat, $189 seats 2–4, $149 seats 5–10; subscription only since July 2024), EasyWorship 8 (by attendance tier; Basic from $210/yr, Premium $330/yr), Proclaim ($269.99 / $399.99 / $999.99 per year; unlimited users and installs), ZionWorx (£114/yr; **country bands: 50% off Tier 2, free in developing economies and persecuted-church countries**), Big Screen (A$162/yr), SongPro (£120–£270/yr by number of PCs) |
| Perpetual + optional plan | MediaShout ($599 site licence; Plus $199/yr support/media), SongShow Plus (Ultra $249 + Bronze/Silver/Platinum subscriptions for services), SongBeamer (€124 single / €195 five PCs / €289 unlimited; updates 1 year then €44–79/yr; CCLI features need active updates), Worship Him ($199.95 Lite / $299.95 Power) |

- **Unit of licensing:** per seat (ProPresenter), per campus/site (EasyWorship subscription, MediaShout Site, Worship Him), per church group with unlimited installs (Proclaim, WorshipTools), per PC (SongPro, SongShow projection licence; workstation free with watermark), per attendance band (EasyWorship).
- **Watermark strategy:** ProPresenter (Local/Cloud Editor seats watermarked), Proclaim (On Air watermark after trial; unlicensed media watermarked), EasyWorship (demo), SongShow (workstation), MediaShout trial without watermark.
- **Trials:** 14 days (ProPresenter, Proclaim, MediaShout), 15 (G-Presenter), 30 (EasyWorship, ZionWorx, Big Screen, SongShow, Worship Him).
- **Add-on revenue:** paid Bibles ($10–$39), stock media stores, storage tiers, extra seats, support plans (MediaShout Plus), hardware bundles (MediaShout PCs $1,799–$3,199; SongShow GoFishMedia), sermon transcription credits (Proclaim ~$1), ProPresenter adjacent products (ProDisplay, ProScoreboard $2,500, ProVideoPlayer $999).
- **Funding of free projects:** donations (PayPal, GitHub Sponsors, Paystack in Naira), nonprofit parent (FreeShow under Live Church Solutions; Azure signing as publisher), sponsor services (Quelea free signing via SignPath, JetBrains), "stars and feedback" (Crater).
- **Account requirement:** WorshipTools, Proclaim, Big Screen, Cloud of Worship, theopenpresenter cloud need sign-in; ProPresenter seats tied to account; most indie apps none.

## 10.6 Telemetry and privacy
- Opt-out crash reporting: FreeShow (Sentry), Church Presenter (Sentry + PII scrubbing).
- Opt-in usage: Crater (off by default; launch and go-live counts; no IP kept), LyricDisplay (consent modal), SoftPresenter (on by default except EU/EEA/UK; "See what's sent" shows the next report; 90-day retention).
- None: Praisenter ("Data Not Collected"), OpenWorship, Cantara.
- Privacy-aware bug reports: Gospel Presenter (last 60 UI steps, never typed text, previewable).

## Decision summary

| Decision | Options | Market leaning |
|---|---|---|
| Sync | none · files for any sync tool · shared DB · peer · vendor cloud | Commercial = vendor cloud with seats/storage; indie = local files + optional free sync |
| Collaboration | single operator · snapshot merge · real-time co-edit | Real-time co-edit only in cloud-native apps |
| Migration | none · targeted EasyWorship/ProPresenter import · broad importers | EasyWorship import is the most requested migration path |
| Licence | open source · free closed · freemium · subscription · perpetual | Subscription dominant commercially; perpetual still sold by MediaShout, SongBeamer, SongShow |
| Pricing unit | seat · site · church group · attendance · PC | Unlimited installs per church is a selling point vs per-seat |
| Regional pricing | flat · purchasing-power bands | Only ZionWorx does PPP bands (free for developing and persecuted regions) |
