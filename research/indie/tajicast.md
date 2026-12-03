# TajiCast

TajiCast is a Windows-only desktop app that listens to a preacher through a microphone, transcribes the speech live, detects the Bible verses being quoted, read or paraphrased, and puts them on screen automatically. Output goes to a projector or second screen, or to a livestream as NDI lower-thirds for OBS and vMix. The developer is Stefan Wallach (GitHub `stefanwallach`), with a strong Kenyan and African church focus (M-Pesa billing, Kiswahili support, Ghana and Kenya testimonials). It is closed-source and distributed as an unsigned installer through the public releases-only repo `stefanwallach/TajiCast-releases`. Requirements are Windows 10 or 11 (64-bit) and about 2 GB of disk, since the Bible database and detection model are bundled. Licensing is freemium: Free ($0, local features, offline), Pro ($5 per month), Premier ($12 per month, up to 4 screens). The current version is **v3.3.0, released 2026-11-28**. It started as a scripture-only tool and grew into a full service runner (songs, slides, overlays, stage display) in about four months.

## Development history

| When | Version | What landed |
|---|---|---|
| 2026-07-25 | 1.0.0 | First public release: live verse detection, smart search (reference or phrase), full-screen output, NDI lower-thirds, themes, cloud and offline speech recognition |
| 2026-07-30 | 1.0.1 | Reliable AI sermon notes with PDF/Markdown export, Content Studio export, rebindable shortcuts, long-verse paging, runs on pre-2013 CPUs |
| 2026-08-12 | 1.0.2 | Fix: wrong book navigated on "Mark chapter 12". Announcing a chapter opens it off-air. Fix for "verse" misheard as "vase" |
| 2026-08-29 | 1.0.8 | Preview then Send To Live, per-phrase highlighting, six new looks (1.0.3 to 1.0.7 landed 08-12 to 08-27) |
| 2026-09-03 | 2.0.0 | Phone/tablet remote over wifi (QR pairing, multiple phones), voice commands ("next verse") follow the screen |
| 2026-10-18 | 3.0.0 | "Runs the whole service": Lyrics workspace, ProPresenter/EasyWorship/FreeShow import, Today's set, Presentations slide designer, cameras, plans (Free/Pro/Premier) |
| 2026-10-24 | 3.1.0 | Sermon notes at end of service or live, song details (CCLI etc.), lines per slide, 14 new designs |
| 2026-11-13 | 3.2.0 | Multi-language transcription (incl. Kiswahili), two translations side by side, Greek/Hebrew Lexicon, 50+ looks, online photo search |
| 2026-11-28 | 3.3.0 | Overlays (timer, clock, name, ticker, logo, QR), live captions as own NDI source, stage display, NDI as independent output, Screens 3 and 4, M-Pesa |

## Features (current version)

- **Detection and transcription**
  - Live verse detection by spoken reference ("turn to John 3:16") or by quoted or paraphrased words.
  - Auto mode (hands-free) or Manual (approve, pin, search and push).
  - Cloud STT: Deepgram, ElevenLabs, OpenAI, Groq, Gemini, Claude (bring your own key). Local: Whisper and Ollama.
  - Languages: English, French, Spanish and Portuguese in the cloud; Kiswahili and many more offline. Auto language follow, and interpreted-sermon mode that follows the preacher.
- **Scripture**
  - Search by reference or by idea ("Jesus walks on water").
  - Preview then Send To Live. Phrase highlighting. Verse splitter and long-verse paging.
  - Second translation beside or under the first (Pro). Import extra Bibles. Cross-references and reading mode.
  - Greek/Hebrew Lexicon tab with word cards (Pro).
- **Songs and service**
  - Lyrics library with verse/chorus order. Imports from ProPresenter, EasyWorship and FreeShow. Web lyric fetch. Song metadata.
  - "Today's set" ordered run list of songs, readings, slides and videos.
  - Presentations designer (Pro): 14 designs, deck themes, verse-on-slide, PPTX/PDF import.
  - Media (pictures, video, audio), moving backgrounds, cameras on screen (Pro).
- **Output**
  - Screen 1 and 2 (Screens 3 and 4 on Premier), NDI as its own output on all plans, and a separate captions NDI source.
  - Stage display (Pro): now/next, clock, timer and message, with a layout the user designs.
  - Overlays (Pro): timer, clock, name, message, ticker, logo, QR. Tile grid with Alt+1..9. Per-overlay audience routing.
  - Slides can be sent to the livestream only, the screens only, or both, as lower thirds or a separate NDI source.
  - 50+ themes (lower thirds, animated, photo, worship).
- **Control and content**
  - Phone remote (verses, songs, overlays). OSC and HTTP remote control. Voice commands. Custom keyboard shortcuts.
  - Every service saved as a transcript. AI sermon notes (live or after) in Content Studio, exported as Markdown, text or PDF.
  - In-app auto-update (signed `.sig`) and web-based account management.

## Innovative ideas

1. **Speech-to-screen scripture as the primary trigger.** The operator is not the data source: the sermon audio is. A real-time STT stream feeds a detector that recognises both explicit references and unreferenced quotes or paraphrases. This is the product's raison d'être (README, v1.0.0 notes). Typical worship software has no listening input at all. Hands-free **Auto** and approve-first **Manual** modes put a human-in-the-loop dial on top.
2. **Safe-by-design automation.** Announcing a chapter ("Mark chapter 12") opens it in the Bible panel but never sends it to the projector or NDI until a verse is picked (v1.0.2). The detector is also tuned for room-audio errors ("vase", "vs") and corrects them only when a number follows, to avoid false positives. If the preacher names a translation, the screen switches in Auto and asks first in Manual (v3.2). The design takes seriously that wrong text on a congregation screen is the worst failure.
3. **Interpreted-sermon and multilingual awareness.** The operator picks the preacher's language so TajiCast follows the preacher, not the interpreter. Auto language follow handles mixed-language services, and offline models cover Kiswahili. This targets African and multilingual churches, which mainstream presenters rarely handle (v3.2.0 notes).
4. **Spoken words become a first-class data stream.** Transcripts and notes are reused beyond detection. Live captions go out as their own NDI source so the switcher decides placement. "Greek word *agapē*" spoken aloud queues a Lexicon word card. Whole services become searchable transcripts, and AI notes are constrained to "only what was actually said, no invented references or quotes". One input, many outputs.
5. **NDI as a peer output with independent routing.** NDI is a separate output beside the physical screens (v3.3). Slides can target "livestream alone / screens alone" and have lower-third variants. Presentations and captions are separate NDI sources. Each overlay chooses congregation, stage, or both. The model is a routing matrix of content, audience and output, rather than one screen with one layer.
6. **Bring-your-own-AI with offline-first default.** Bible DB and detection model are bundled, so the core works with no internet. STT and notes are pluggable across six cloud providers plus local Whisper/Ollama, with per-model usage and balance shown in Settings. Pro adds "Cloud" convenience. This gives privacy and cost control without locking to one vendor.
7. **Phone as a full second operator surface.** QR pairing, several phones at once, each individually disconnectable. Phones can open and close the output, step songs, run overlays and see suggestions (v2.0, v3.x). This lets "a service be run from the front with nobody at the desk".
8. **Overlay "Run" board.** Overlays are tiles in service order, toggled by click or Alt+1..9, with live-state shown in red. This is a broadcast-switcher-style cue UI inside a church tool, not a slide-per-cue model.
9. **Verse embedded in slides by reference.** A slide verse stores book/chapter/verse, not text. Changing the translation later updates words and reference together (v3.0). It is a small data-model choice that keeps content translation-independent.
10. **Pragmatic migration and onboarding.** Direct import from ProPresenter, EasyWorship and FreeShow libraries, including song metadata, lowers switching cost. A "ten minutes to run, not technical" onboarding is a stated positioning (testimonials on the website).

## Tech stack

**Confirmed**
- Windows 10/11 x64 NSIS-style `*_x64-setup.exe` installer (also a plain `TajiCast-Setup.exe`). Unsigned, so SmartScreen warns.
- Updater artefacts `*_x64-update.exe` plus `.sig` (signed in-app updates, "Check for updates").
- NDI output (NDI SDK), OSC and HTTP control, phone companion over local wifi.
- STT providers: Deepgram, ElevenLabs, OpenAI, Groq, Gemini, Claude, local Whisper, Ollama. Bundled offline detection model and Bible database.
- Website is built with Next.js (the page source has `/_next/static` chunks, Cloudflare in front). Payments and account on the web, with M-Pesa in Kenya.

**Inferred**
- The `_x64-setup.exe` and `_x64-update.exe` plus `.sig` naming is the Tauri 2 bundler/updater convention, so the app is likely Tauri (Rust core, web UI). This is not confirmed in the repo, which holds only releases and a README.
- The "pre-2013 CPU crash" fix suggests a native ML runtime (ONNX/Whisper-class, AVX-dependent) bundled in-process.
- Source is closed, with no public source tree to inspect.

## Sources

- https://tajicast.com (and /pricing)
- https://github.com/stefanwallach/TajiCast-releases (README)
- https://github.com/stefanwallach/TajiCast-releases/releases (v1.0.0 to v3.3.0 notes, via the GitHub API)
- Row in [_candidates.md](/home/jabez/Projects/magi/projection-rust/research/indie/_candidates.md)
