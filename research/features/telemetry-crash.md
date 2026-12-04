# Telemetry and crash reports

Usage analytics, crash reporting and how consent works.

## Products
- **FreeShow** ([freeshow.md](../freeshow.md)): Sentry crash reporting, opt-out (`autoErrorReporting`).
- **OpenLP** ([openlp.md](../openlp.md)): Bug report dialog on serious errors.
- **theopenpresenter** ([theopenpresenter.md](../theopenpresenter.md)): PostHog analytics with replay options; OpenTelemetry. OpenTelemetry and PostHog.
- **OpenWorship (openworship.app)** ([openworship.md](../openworship.md)): No analytics per privacy policy. Privacy policy: no analytics or tracking.
- **Church Presenter** ([church-presenter.md](../church-presenter.md)): Sentry crash reporting and anonymous usage reporting with opt switch; PII scrubbing. Sentry with PII scrubbing and opt-out; anonymous usage events; download beacon.
- **Arabic Church Assistant** ([arabic-church-assistant.md](../indie/arabic-church-assistant.md)): Background diagnostics upload after close. Optional audio-linked diagnostics uploaded by detached worker to the developer's server.
- **Cantara** ([cantara.md](../indie/cantara.md)): No telemetry.
- **Cloud of Worship** ([cloud-of-worship.md](../indie/cloud-of-worship.md)): PostHog analytics and flags.
- **Crater** ([crater.md](../indie/crater.md)): Opt-in anonymous usage (no IP kept); "Send logs" button; startup crash trace upload; minidumps. Send logs button; auto upload of startup trace only when launch dies; anonymous usage off by default; minidumps.
- **Datasoul** ([datasoul.md](../indie/datasoul.md)): Opt-in usage statistics and update check with grant dialog. Opt-in usage stats and update check with grant dialog.
- **Diatár** ([diatar.md](../indie/diatar.md)): Opt-in diagnostics log without content, never uploaded automatically.
- **FreeWorship** ([freeworship.md](../indie/freeworship.md)): NLog with Sentry and LogDNA sinks.
- **Gospel Presenter** ([gospel-presenter.md](../indie/gospel-presenter.md)): Privacy-aware bug reports (last 60 UI steps, no content) with reply thread.
- **Himnova Live** ([himnova-live.md](../indie/himnova-live.md)): No telemetry, accounts or ads.
- **Live Church Captions (Church Cap)** ([live-church-captions.md](../indie/live-church-captions.md)): Content-free service reports (timing, queue pressure) shareable for tuning.
- **Lumen Presenter (Orisabinone)** ([lumen-orisabinone.md](../indie/lumen-orisabinone.md)): No telemetry. No telemetry.
- **LyricDisplay** ([lyricdisplay.md](../indie/lyricdisplay.md)): Opt-in anonymous launch/update pings with consent modal. Opt-in launch/update pings via consent modal; env var disables.
- **LouvorJA PIANO** ([piano-louvor-ja.md](../indie/piano-louvor-ja.md)): Sentry telemetry and diagnostics. Sentry.
- **Praisenter** ([praisenter.md](../indie/praisenter.md)): Data Not Collected.
- **Sermon** ([sermon.md](../indie/sermon.md)): Mixpanel EU with ip=0 and install id.
- **SoftPresenter** ([softpresenter.md](../indie/softpresenter.md)): Anonymous usage reports with fixed field list (CPU/draw times, crash locations), switchable. Reports every 15 minutes, 90-day retention; off by default in EU/EEA/UK; "See what's sent" shows next report.
- **SolideoWorship** ([solideoworship.md](../indie/solideoworship.md)): Panics written to pending_crash.json; next launch banner to add a note and send or discard.
- **VisioBible** ([visiobible.md](../indie/visiobible.md)): Error reporting to developer.
- **Voxxa** ([voxxa.md](../indie/voxxa.md)): No telemetry; visible outbound-request counter.
- **WorshipPresenter (KR)** ([worship-presenter-kr.md](../indie/worship-presenter-kr.md)): Once-a-day anonymous usage ping, can be turned off.
- **Quelea** ([quelea.md](../quelea.md)): No telemetry (phonehome key unused).
