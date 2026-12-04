# 8. Stage display, timers and messages

## 8.1 Is there a stage display at all

| Level | Products |
|---|---|
| None | EpicWorship, PraiseBase, Praisenter, SoftProjector, Worship.net, OpenWorship-inno8, ProjectOn (only a `/stage` page), Lyricue ("simple" display), ZionWorx v4 (v5 adds one), MediaShout LE edition |
| Mirror of audience | MediaShout per-cue "Mirror Main", OpenSong (audience can show chords), ProjectOn JPEG mirror mode |
| Fixed layout | Crater (high-contrast: words fitted, notes, next label + first two lines, title/section, counter, clock, tag when audience is cleared/logo), Datasoul (template-based), Quelea (lyrics + chords + clock; deliberately omits notices/videos), VideoPsalm, EasyWorship Foldback (current, next item, clock, private alerts) |
| Preset layouts to pick | Proclaim (Default, Presenter View, Timer, Clock, Large Lyric Preview, Slide Content Only), SoftPresenter (Words and Next, Words Only, Words and Notes, Clock and Timer), G-Presenter starters (Standard, Vocalist, Band with chords, Speaker, Phone), Big Screen (4 Monitor Layouts, M switches), OpenWorship Stage 0–5 levels |
| Full layout editor | ProPresenter (linked objects, datalinks, multiviewer), FreeShow (unlimited layouts, password per layout, live mirrored output canvas, cameras, variables), Proclaim confidence template editor, SoftPresenter Edit › Stage (same editor as themes), G-Presenter (6 text parts, per-part styling, snap guides), SongBeamer (separate StageMonitor configuration tool; never shipped on Mac), Church Presenter (2–5 zones, route content types to zones), theopenpresenter (host element + derivations) |

## 8.2 What stage screens show
- **Core:** current slide, next slide (often dimmed / smaller / first lines only), clock, timer.
- **Common extras:** section label, slide counter ("3/12", "Verses 16–18 of 36"), next song title, previous line (LyricDisplay), notes, messages, chords.
- **Rich extras:** live picture of audience output (FreeShow, SoftPresenter, ProPresenter), video remaining time (FreeShow, Holyrics, Big Screen), Planning Center Live (ProPresenter), metronome visualiser (FreeShow), both Bible translations (Church Presenter), video/web/cameras (FreeShow, SoftPresenter, SongShow).
- **Stage-only content:** LyricDisplay `// text` cue notes; Proclaim stage directions with colours and flash; ProPresenter "Show slide on stage only" (Ctrl/Cmd+0); Holyrics comments + attention-call button; EasiSlides operator chat; Anthem chords only on stage.
- **Tags for audience state:** Crater shows when audience is cleared or on logo.
- **Behaviour options:** Quelea keeps stage visible when main is blacked and can decouple Clear; G-Presenter strips lyric formatting to plain bold white; Holyrics styles current vs other slides; VideoPsalm whole song option.

## 8.3 How stage screens are delivered
| Delivery | Products |
|---|---|
| Physical output | all with stage support |
| NDI/SDI | FreeShow, SoftPresenter, EasyWorship Foldback over NDI |
| LAN browser page | OpenLP (`/stage`, `/chords`, `/main`; custom stage folders with HTML/CSS/JS), FreeShow StageShow (port 5511; URL pins layout; operator can push all devices to a layout; text-to-speech), Holyrics (HTTP text link for smart TVs), LyricDisplay `/stage`, ProjectOn `/stage` (text or JPEG mirror), Church Presenter (tablet), Big Screen remote monitors (no device limit) |
| Cloud page | WorshipTools stage.worshiptools.com (login), Cloud of Worship (6-char speakable code without confusable letters; console sends finished NOW/NEXT text only, so link can't expose the rest; server-measured `ageMs` for late joiners) |
| Native apps | WorshipTools Stage Display app (2026 beta receives video stream), Quelea Android Stage Mode, FreeShow Remote, G-Presenter wireless (PIN; each device picks layout and chord notation) |

- **Per-device choices on wireless stage:** G-Presenter (layout, chord notation, visibility), FreeShow (local transpose per device), Quelea (chords on/off).
- **Process isolation:** G-Presenter runs stage in its own process so stage video doesn't slow the projector.
- Hardware notes: Holyrics/EasyWorship advise 3 outputs or DualHead2Go; USB adapters overload CPU.

## 8.4 Timers
- **Kinds:** countdown (duration), count to time of day, count up/stopwatch, elapsed, count to calendar event (FreeShow), Planning Center Live timers (ProPresenter, FreeShow), video remaining (several), next quarter/half/hour (SongShow).
- **Over-time behaviour:** Crater amber in last 2 min then red "OVER +0:47"; LyricDisplay warning (60 s amber) and critical (30 s red) with 4 flash modes and overrun count-up; Big Screen colour states; Datasoul "backward with overdue"; WorshipTools continue past zero; SongBeamer red on expiry.
- **Display styles:** digital, progress bar, radial (FreeShow), 20 predefined analogue/digital clocks + custom designs (VideoPsalm), monospaced fonts (Proclaim, Big Screen Noto Sans Mono).
- **Text templates:** Quelea `Service begins in #`, Holyrics multi-text by remaining time, EasiSlides time tags (`[time 19:00 00:30 20:00]` = countdown that disappears and restarts next day).
- **Automation:** action at end (Holyrics), timer-start triggers (FreeShow), auto-start with service (Datasoul), scheduled weekly video countdown (EpicWorship).
- **Schedule-driven timers:** LyricDisplay `.ldsch` items with "next item starts in" transitions and on-track/behind; Proclaim target start times; Church Presenter run of show.
- **Robustness:** LyricDisplay server-side timer revisions prevent stale controller overwrites.

## 8.5 Messages and alerts
| Kind | Products |
|---|---|
| Scrolling ticker/marquee | EpicWorship (top bar ~10%, cycles), Quelea notices (top/bottom, repeat count, saved), OpenLP alerts (`<>` placeholder, repeat, timeout), Lyricue OSD, SongBeamer congregation message (repeat count), Proclaim crawl/pager, OpenWorship Marquee Top/Bottom, ZionWorx |
| Nursery/parking paging | Datasoul templates (general, nursery, parking), SongPro predefined pop-ups, Worship Him, AnchorCast, EasyWorship, SoftPresenter (fill-in fields planned) |
| Templated messages with fields | Holyrics (`{nome}`, `{local}`), ProPresenter messages with tokens, OpenLP `<>` |
| Stage-only messages | ProPresenter, WorshipTools (F9), LyricDisplay (50 saved, 220 chars), G-Presenter (quick messages, auto-clear when emptied), SongBeamer via OSC, Proclaim stage directions |
| Persistent overlay that survives Clear | Crater Messages (countdown/clock/message stays through Clear and Logo; not on stage), ProPresenter Props, SoftPresenter Props (optional self-clear time), FreeShow locked overlays, MediaShout Key Objects |
| Live typed text to phones | Quelea Live Text (Ctrl+Shift+L) pushes words to Mobile Lyrics only (live translation/hearing assistance) |
| Remote submission | Datasoul web form on LAN, OpenLP web remote, Holyrics via Telegram bot |

## 8.6 Audience interaction (beyond messages)
- **Polls/quizzes:** FreeShow Audience Interactions (Firebase, 5-digit session), Holyrics (Telegram questions/polls/draw lots, multiple choice scoreboard), Proclaim (surveys, Bible Trivia with leaderboard), theopenpresenter (Slido), Church Presenter (Q&A via public tunnel), ClearStage classroom games.
- **Signals to phones:** Proclaim Signals (links, references, giving, events into the Faithlife app), digital bulletin with Amen/hearts.

## Decision summary

| Decision | Options | Market leaning |
|---|---|---|
| Stage existence | none · mirror · fixed · presets · editor | Presets + editor; stage is a paid-tier feature in WorshipTools, SongShow Ultra, MediaShout (not LE) |
| Delivery | HDMI · NDI · LAN browser · cloud page · native app | LAN browser page is the cheapest high-value option |
| Per-device stage | one layout · per-device layout/chords | Per-device chord/transpose valued by bands |
| Timers | countdown only · several kinds with over-time states · schedule-driven | Over-time colour states and schedule tracking |
| Messages | none · ticker · stage-only · persistent overlays | Stage-only + persistent overlay that survives Clear |
