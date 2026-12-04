# Remote authentication

Passwords, PINs, tokens, lockouts.

## Products
- **G-Presenter** ([gpresenter.md](../gpresenter.md)): Persistent PIN; firewall detection with one-click Allow.
- **FreeShow** ([freeshow.md](../freeshow.md)): RemoteShow password; API optional bearer token; max connections default 10.
- **ProPresenter** ([propresenter.md](../propresenter.md)): Separate control and observe passwords.
- **EasyWorship** ([easyworship.md](../easyworship.md)): Pairing; lock icon grants Full Control.
- **MediaShout** ([mediashout.md](../mediashout.md)): Remote passwords. UDP discovery on port 1818 then configurable TCP port.
- **SongShow Plus** ([songshow-plus.md](../songshow-plus.md)): Machine registration to user/org sign-in or anonymous with token (Silver).
- **OpenLP** ([openlp.md](../openlp.md)): Optional auth for update actions (default openlp/password, off); SSL with external certs.
- **Quelea** ([quelea.md](../quelea.md)): IP-session password login on remote.
- **ProjectOn** ([projecton.md](../projecton.md)): No authentication; "Block Remote Inputs" toggle. No authentication on the dev server remote.
- **Arabic Church Assistant** ([arabic-church-assistant.md](../indie/arabic-church-assistant.md)): PIN plus generated HTTPS certificate.
- **Bible Song Pro (Studio)** ([bible-song-pro.md](../indie/bible-song-pro.md)): Token auth for remote.
- **CEFLYRICS** ([ceflyrics.md](../indie/ceflyrics.md)): 6-digit PIN, lockout after 5 tries, per-device revocable 256-bit tokens stored hashed. PIN rotation doesn't break paired phones; uploads/imports need per-request approval with short-lived tickets.
- **Live Church Captions (Church Cap)** ([live-church-captions.md](../indie/live-church-captions.md)): Password-protected operator page on separate port.
- **Lumen Presenter (blue-tj01)** ([lumen-presenter.md](../indie/lumen-presenter.md)): Network mode off by default; token links set per-device cookies; devices listed, disconnectable; token rotation. Each connected device shown and disconnectable; token viewable only on host.
- **LyricDisplay** ([lyricdisplay.md](../indie/lyricdisplay.md)): 6-digit join code per launch; 15-minute lockout after 5 failures; 24-hour JWT; JWT rotation. Connected-client inspector and one-click JWT secret rotation. 24 h client JWTs, 7-day admin tokens, rate limiting; secrets in OS keychain with AES-GCM fallback.
- **RAMEDIA** ([ramedia.md](../indie/ramedia.md)): 6-character master code for operators, per-role PINs. Every command has a commandId deduplicated for 10 minutes and acknowledged by main-window IPC.
- **Scripture Pod** ([scripture-pod.md](../indie/scripture-pod.md)): Per-launch token with constant-time check; laptops wait on "Waiting to be allowed" until approved.
- **Slovo** ([slovo.md](../indie/slovo.md)): Remote over TCP with PIN.
- **SoftPresenter** ([softpresenter.md](../indie/softpresenter.md)): Programs pair with 6-digit code valid 2 minutes; remembered devices; run-only unless --editing. Self-signed cert by rcgen (396 days, .local SAN); argon2id passwords; Secure HttpOnly SameSite cookies; rate limiting; mDNS announcement off by default.
- **Worship Q** ([worship-q.md](../indie/worship-q.md)): Per-workspace self-signed cert found by mDNS; device approval. Temporary remotes scan rotating QR and operator approves until revoked; admins on e-mail allowlist bound to OIDC subject.
- **EmetPro** ([emetpro.md](../indie/emetpro.md)): Media file references validated to block crafted paths.
- **GottesdienstRegie** ([gottesdienst-regie.md](../indie/gottesdienst-regie.md)): Local TLS with self-signed cert; mDNS discovery.
- **Gospel Presenter** ([gospel-presenter.md](../indie/gospel-presenter.md)): Server serves a picture only while it is on that output; LAN HTTPS with fallback.
- **AnchorCast** ([anchorcast.md](../indie/anchorcast.md)): PBKDF2-hashed remote PINs.
- **God's Assembly Songbook** ([gods-assembly-songbook.md](../indie/gods-assembly-songbook.md)): Open CORS and no login.
- **WorshipScreen** ([worshipscreen.md](../indie/worshipscreen.md)): Display URL carries broadcast_token; terms warn against sharing.
- **Worship Presentation Assistant** ([worship-presentation-assistant.md](../indie/worship-presentation-assistant.md)): Firewall diagnostics when phone can't connect.
- **LouvorJA PIANO** ([piano-louvor-ja.md](../indie/piano-louvor-ja.md)): Remote tokens.
- **Cantara** ([cantara.md](../indie/cantara.md)): Empty password shown as open; login cookie and rate limiting.
- **Lyricue** ([lyricue.md](../lyricue.md)): Display port unauthenticated; only MySQL login protects data.
- **Church Presenter** ([church-presenter.md](../church-presenter.md)): Self-signed certificates via BouncyCastle.
