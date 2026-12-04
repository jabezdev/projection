# Multi-computer control and sync

Following machines, network links.

## Products
- **ProPresenter** ([propresenter.md](../propresenter.md)): Network Link: peer group sharing index-based triggers, no master. Network Link by IP/port.
- **EasyWorship** ([easyworship.md](../easyworship.md)): MIDI-based sync of several EasyWorship computers over rtpMIDI.
- **SongBeamer** ([songbeamer.md](../songbeamer.md)): Legacy SongBeamer Remote sender/receiver pair over TCP incl. videos.
- **EasiSlides** ([easislides.md](../easislides.md)): LAN multicast of live show to another Windows PC (no video/audio), passwords; controller option. LAN multicast with ports, nickname and passwords; no video or audio.
- **theopenpresenter** ([theopenpresenter.md](../theopenpresenter.md)): Studios discover each other by mDNS and connect without internet. iroh QUIC tunnel and mDNS for Studio-to-Studio.
- **OpenWorship (openworship.app)** ([openworship.md](../openworship.md)): lwShare network sharing of documents, flows, Bible lists, notes and chat; flows shared to another machine.
- **Church Presenter** ([church-presenter.md](../church-presenter.md)): Instance Link: overflow/campus instance mirrors primary with heartbeats, backoff, acknowledgements, Controller mode. Instance Link between installations.
- **Lyricue** ([lyricue.md](../lyricue.md)): Interface and display on separate machines over TCP with shared MySQL. Interface and display over line-based TCP on ports 2346/2347; Avahi discovery; status table with IP.
- **Anthem (Euthus)** ([anthem.md](../indie/anthem.md)): LAN Linked Macs/PCs mirror live verses; Sync folder. Linked Macs and PCs mirror live verses over LAN; shared Sync folder across OSes.
- **ClearStage** ([clearstage.md](../indie/clearstage.md)): Universal output: drive another PC's screens over LAN ("This PC + X"), PIN opt-in, transfers only missing media by hash, SSE status back. Universal output to another PC that opts in with optional PIN; only missing media sent by content hash; video time streamed back over SSE.
- **Datasoul** ([datasoul.md](../indie/datasoul.md)): Remote Displays mirror the master over TCP (Java serialisation, no auth). Remote display over TCP 34913 with serialized Java objects (no videos; same templates needed).
- **Diatár** ([diatar.md](../indie/diatar.md)): Sender/receiver over a documented 12-byte-header protocol; receivers lay out text for their own size; screen-size handshake.
- **Lumen Presenter (Orisabinone)** ([lumen-orisabinone.md](../indie/lumen-orisabinone.md)): Two operators on one screen: second laptop sends changed layers to projector PC (six-digit code, multicast discovery). Second laptop mirrors; media copied on first use, sends never block, failures shown red under Live.
- **Scripture Pod** ([scripture-pod.md](../indie/scripture-pod.md)): Other installs found by UDP beacon on 5530, paired by code, driven as displays. Receive off by default; pairing code changes each launch.
- **SDB2** ([sdb2.md](../indie/sdb2.md)): Presentation list and database synced across instances over MQTT with retained messages. MQTT topics rooms/v1/<room>/song, position, playlist retained; database patches merged with diff-match-patch; app swaps to patch-aware mode when broker health is online.
- **Slovo** ([slovo.md](../indie/slovo.md)): Discovery by mDNS, UDP broadcast, slovo.local and subnet scan; auto re-search. Remote follows app to new address after router or VPN changes; added after owner's complaint.
- **SmartVerses** ([smartverses.md](../indie/smartverses.md)): Network Sync in Off/Master/Slave/Peer modes on port 9877.
- **WorshipDeck** ([worship-deck.md](../indie/worship-deck.md)): Manual push/pull sync between instances with SHA-256 assets and conflict prompts; locked while presenting.
- **Worship Him** ([worship-him.md](../indie/worship-him.md)): One computer controls up to 3 others over network (Power).
- **Worship Q** ([worship-q.md](../indie/worship-q.md)): Coordinator/follower live state; another computer takes over if presenter fails.
- **WorshipStorm Projector** ([worshipstorm-projector.md](../indie/worshipstorm-projector.md)): Sessions: host and clients choosing Mirror or Confidence; Direct or Relay transports (WebRTC/Pusher). Colour-coded device roles; Retry Join, Reset Transports, protocol override (Auto, WebRTC, Pusher).
- **phyto (acts2-phyto)** ([acts2-phyto.md](../indie/acts2-phyto.md)): Sets content-hashed so reconnects resend only changes; split to fit 1 MiB messages; sequence-numbered live changes.
- **CueWorship Slides** ([cueworship-slides.md](../indie/cueworship-slides.md)): Keeps syncing over local Wi-Fi when internet drops (inferred LAN peer sync).
- **BaryMusic** ([barymusic.md](../indie/barymusic.md)): One server holds several channels, each owned by its creator, sharing a library.
- **Cloud of Worship** ([cloud-of-worship.md](../indie/cloud-of-worship.md)): Device with open projector advertises as host; phone mirrors host and blocks rather than projecting locally.
