# Congregation phone view

Lyrics/scripture on congregants' phones.

## Products
- **Proclaim** ([proclaim.md](../proclaim.md)): Signals push links, references, events, giving to the Logos/Faithlife app; digital bulletin with Amen/hearts.
- **Quelea** ([quelea.md](../quelea.md)): Mobile Lyrics server (port 1111) serves live lyrics, chords, translations to any browser; per-user colours; QR code.
- **phyto (acts2-phyto)** ([acts2-phyto.md](../indie/acts2-phyto.md)): Permanent link and QR per church; followers get chords, transpose, text size, theme; versioned polling (8 s active, 1 min idle). Presenter "Mobile" preview shows exactly what followers see.
- **Cantara** ([cantara.md](../indie/cantara.md)): Built-in HTTP stream (port 8420) for audience phones with optional password, SSE updates, same renderer.
- **Cloud of Worship** ([cloud-of-worship.md](../indie/cloud-of-worship.md)): Livestream viewer link. Share links expose only the shown item; server-measured ageMs keeps countdowns right.
- **Datasoul** ([datasoul.md](../indie/datasoul.md)): Public page of service text (port 8012).
- **Diatár** ([diatar.md](../indie/diatar.md)): Public per-parish MQTT broadcast followed by phones via URL or QR. Phones follow via diavetito/?mqtt=NAME or QR; registered names via self-service API; heartbeat supervisor.
- **Gospel Presenter** ([gospel-presenter.md](../indie/gospel-presenter.md)): Public `/watch` pages receive slides as data.
- **Live Church Captions (Church Cap)** ([live-church-captions.md](../indie/live-church-captions.md)): Phones join by QR without app: live feed, transcript, font size, dark mode, wake lock, language request.
- **Pewbeam** ([pewbeam.md](../indie/pewbeam.md)): Pewnote app for members.
- **SmartVerses** ([smartverses.md](../indie/smartverses.md)): LiveVerses phone companion with scripture, slides, summaries.
- **U-Control** ([u-control.md](../indie/u-control.md)): Musicians' phones show their own chord charts.
- **VerseVIEW** ([verseview.md](../indie/verseview.md)): Choir members read chords on their own devices over LAN.
- **WorshipPresenter (KR)** ([worship-presenter-kr.md](../indie/worship-presenter-kr.md)): Follow-along cue page posts song and section to team web page. Manual advance on follow page pauses auto-follow 15 s.
- **WorshipStorm Projector** ([worshipstorm-projector.md](../indie/worshipstorm-projector.md)): Viewer broadcasts words to phones by QR or 6-char code; read-ahead; "Session paused" after 90 s. Followers can pass the code from their own phone.
