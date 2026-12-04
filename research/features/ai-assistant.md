# In-app AI assistant

Chat assistants and AI actions.

## Products
- **FreeShow** ([freeshow.md](../freeshow.md)): Optional LLM (Ollama or BYOK OpenAI/Anthropic/Google) for contextual help in Smart Mode.
- **OpenWorship (openworship.app)** ([openworship.md](../openworship.md)): AI providers (OpenAI, Anthropic, Bedrock, local Ollama/LM Studio, free key-less); assistant presses controls; `/verse`, `/countdown` commands without model; spending guard; AI edits pptx/docx; AI chat windows to ChatGPT/Claude etc. AI help assistant with OpenAI, Anthropic and Bedrock; AI chat sites in webview.
- **Bible_Presenter (Tamil Nadu)** ([bible-presenter-tn.md](../indie/bible-presenter-tn.md)): Vision model (Gemini, OpenAI, Groq, OpenRouter) reads a pasted image/handwritten reference list into verse slides. Model supplies references only; scripture text stays local; song photo arranged into stanzas and pushed via import_new_song.
- **GottesdienstRegie** ([gottesdienst-regie.md](../indie/gottesdienst-regie.md)): On-device translation (Opus-MT), slide drafts and image generation after explicit acceptance; chat assistant removed for unreliability. Chat assistant with validated atomic actions shipped in 0.60, removed in 0.63 for unreliability.
- **OpenWorship (Jay Cho)** ([openworship-jaycho.md](../indie/openworship-jaycho.md)): AI OCR lyric import from images/PDFs via OpenAI vision (user key) with review. OpenAI parses lyrics from images/PDFs into a song for review; prompts kept as editable Markdown; bring-your-own key.
- **Pewbeam** ([pewbeam.md](../indie/pewbeam.md)): AI decks from outlines; sermon excerpts ("best lines") as branded slides; sermon notes. Local Python sidecar for embeddings and STT (inferred); hosted LLM for excerpts and slides.
- **RAMEDIA** ([ramedia.md](../indie/ramedia.md)): Downloads Qwen 0.5B GGUF but no runtime wired.
- **Reuna Presenter** ([reuna-presenter.md](../indie/reuna-presenter.md)): "Connect your AI": Claude or ChatGPT reads sermon, verifies verses in church's Bible, drops requests for approval.
- **SmartVerses** ([smartverses.md](../indie/smartverses.md)): Global chat drawer sees page, template, slides, schedule and can create playlists, set timers, proofread.
- **TajiCast** ([tajicast.md](../indie/tajicast.md)): Bring-your-own key for Deepgram, ElevenLabs, OpenAI, Groq, Gemini, Claude; local Whisper and Ollama.
- **WorshipPresenter (KR)** ([worship-presenter-kr.md](../indie/worship-presenter-kr.md)): AI tab emits seven validated commands with diff cards; uses Antigravity CLI then OpenRouter. Plans refused if the item changed since; live deck untouched; one Ctrl+Z reverts; consent before lyrics leave the PC.
- **AnchorCast** ([anchorcast.md](../indie/anchorcast.md)): LLM output rejected if truncated/ambiguous JSON; prompt says speech is data, not instructions; learning queue the operator approves.
- **Anthem (Euthus)** ([anthem.md](../indie/anthem.md)): Assistant assembles dated plans, pulls chords from Ultimate Guitar, draws 1920×1080 announcement graphics; auto-backup before AI mutations.
- **Arabic Church Assistant** ([arabic-church-assistant.md](../indie/arabic-church-assistant.md)): Fallback chain Soniox → local GPU → Google/CPU with 40 s audio buffering.
- **theopenpresenter** ([theopenpresenter.md](../theopenpresenter.md)): AI chat with layout tools; configurable provider.
