import type { UiOnlyStore, UiOnlyEngineEvent, UiOnlyEngineSnapshot, UiOnlyListener, UiOnlyOutput, UiOnlyPlayback } from './types';
import type { LiveService, SessionItem } from '../api/models';
import { catalog, resolveService } from '../api/resolve';
import { UI_ONLY_STORAGE_KEY, loadUiOnlyStore, saveUiOnlyStore } from './store';
import { runDemoCommand } from './commands';
import { demoScripture } from './bible';
import type { UnlistenFn } from '../api/tauri';
import { DemoLayers } from './layers';
import { DemoMusic } from './music';
import { defaultOutputLayers, defaultOutputMask, defaultOutputsConfig, type OutputDef, type OutputKind, type OutputsConfig } from '../output/outputs';

export const UI_ONLY_DURATIONS: Record<string, number> = { '/demo/countdown.mp4': 10_000, '/demo/worship-loop.mp4': 8_000, '/demo/offering-music.mp3': 20_000 };

export const UI_ONLY_MONITORS = [
  { key: '0|demo-laptop', name: 'Built-in display', connector: 'Built-in', width: 1920, height: 1080, aspect: '16:9', operator: true },
  { key: '1|demo-projector', name: 'EPSON PJ', connector: 'HDMI', width: 1920, height: 1080, aspect: '16:9', operator: false },
  { key: '2|demo-monitor', name: 'Dell U2419H', connector: 'DisplayPort', width: 1920, height: 1200, aspect: '16:10', operator: false },
];

export class UiOnlyEngine {
  store: UiOnlyStore;
  listeners: Set<UiOnlyListener> = new Set();
  layers = new DemoLayers();
  advanceTimer: ReturnType<typeof setTimeout> | undefined;
  outputsConfig: OutputsConfig = structuredClone(defaultOutputsConfig);
  screens: Record<string, UiOnlyOutput> = {
    projection: { monitor: 1, shown: false, fullscreen: true, size: null, aspect: null, pattern: 'none' },
    confidence: { monitor: 2, shown: false, fullscreen: true, size: null, aspect: null, pattern: 'none' },
  };

  addDemoOutput(kind: OutputKind): OutputsConfig {
    let n = 3;
    while (this.outputsConfig.outputs.some(o => o.id === `output-${n}`)) n++;
    const id = `output-${n}`;
    const label = kind === 'stage' ? 'Stage' : kind === 'lowerThird' ? 'Lower third' : 'Screen';
    const count = this.outputsConfig.outputs.filter(o => o.kind === kind).length;
    const name = count === 0 ? label : `${label} ${count + 1}`;
    const def: OutputDef = {
      id, name, kind,
      look: kind === 'lowerThird' ? 'lower-third' : undefined,
      layers: kind === 'lowerThird' ? { ...defaultOutputLayers, background: false, graphics: false } : { ...defaultOutputLayers },
      maxLines: kind === 'lowerThird' ? 2 : 0,
      inset: 0, mirror: false, mask: { ...defaultOutputMask }, hideCursor: true,
    };
    this.outputsConfig = { ...this.outputsConfig, outputs: [...this.outputsConfig.outputs, def] };
    this.screens[id] = { monitor: 0, shown: false, fullscreen: false, size: [960, 540], aspect: null, pattern: 'none' };
    return structuredClone(this.outputsConfig);
  }

  addDemoFeed(kind: OutputKind): OutputsConfig {
    const next = this.addDemoOutput(kind);
    const added = this.outputsConfig.outputs.at(-1);
    if (added) {
      delete this.screens[added.id];
      const strip = kind === 'lowerThird';
      added.name = strip ? 'Lower third feed' : 'Feed';
      added.feed = { width: 1920, height: strip ? 360 : 1080, fps: 30, backdrop: 'transparent', color: '#00ff00', straightAlpha: true, record: { folder: '', alpha: false } };
    }
    return { ...next, outputs: structuredClone(this.outputsConfig.outputs) };
  }

  constructor() {
    this.store = loadUiOnlyStore();
    window.addEventListener('storage', event => {
      if (event.key === UI_ONLY_STORAGE_KEY) {
        this.store = loadUiOnlyStore();
        for (const update of this.syncEvents()) this.emit(update);
      }
    });
  }

  bumpVersion(): number {
    this.store.version += 1;
    return this.store.version;
  }

  live(id: string | null = this.store.active_service_id): LiveService | null {
    const service = id == null ? null : this.store.services[id];
    if (!service) return null;
    const live = resolveService(service, catalog(Object.values(this.store.songs), this.store.media, Object.values(this.store.versions)));
    return { ...live, items: live.items.map((item, i) => { const content = service.items[i]?.content; return content?.kind === 'scripture' ? demoScripture(item, content) : item; }) };
  }

  items(): SessionItem[] {
    return this.live()?.items ?? [];
  }

  snapshot(): UiOnlyEngineSnapshot & { playback: UiOnlyPlayback | null; playback_revision: number; music: UiOnlyPlayback | null; music_revision: number } {
    return structuredClone({
      program_state: this.store.program_state,
      version: this.store.version,
      service: this.live(),
      playback: this.playback,
      playback_revision: this.playbackRevision,
      music: this.music.playback,
      music_revision: this.music.revision,
    });
  }

  playback: UiOnlyPlayback | null = null;
  playbackRevision = 0;
  autoplay = true;
  nextSession = 1;
  music = new DemoMusic(event => this.emit(event), () => this.nextSession++);
  publishPlayback(): void {
    this.playbackRevision++;
    this.emit({ type: 'playback_changed', payload: { playback: structuredClone(this.playback), revision: this.playbackRevision } });
  }
  position(p: UiOnlyPlayback) {
    return p.paused ? p.position_ms : p.position_ms + (Date.now() - p.position_at_ms) * p.rate_percent / 100;
  }
  syncPlayback(item: SessionItem | null): void {
    const media = item && item.kind.kind === 'video' ? item : null;
    if (this.playback && media && this.playback.item_id === media.id) return;
    this.playback = null;
    if (media && (media.kind.kind === 'video' || media.kind.kind === 'audio')) {
      const options = (media.kind.data as { options?: Record<string, unknown> }).options ?? {};
      const start = Number(options.start_ms ?? 0);
      this.playback = {
        session_id: this.nextSession++, generation: 0, item_id: media.id, path: media.kind.data.path, kind: media.kind.kind,
        paused: !this.autoplay, suspended: false, phase: this.autoplay ? 'playing' : 'paused',
        position_ms: start, duration_ms: UI_ONLY_DURATIONS[media.kind.data.path] ?? 180_000, position_at_ms: Date.now(),
        volume: Number(options.volume ?? 100), muted: false, rate_percent: Number(options.rate_percent ?? 100), looping: Boolean(options.looping),
        start_ms: start, end_ms: (options.end_ms as number | null) ?? null, confidence: Boolean(options.confidence), error: null,
      };
    }
    this.publishPlayback();
  }
  mediaAction(action: { type: string; payload?: Record<string, number | boolean> }, sessionId?: number): void {
    const music = this.music.playback;
    const isMusic = music && (sessionId === undefined ? !this.playback : sessionId === music.session_id);
    const p = isMusic ? music : this.playback;
    if (!p) return;
    const now = Date.now();
    switch (action.type) {
      case 'play': p.position_ms = this.position(p); p.paused = false; p.phase = 'playing'; break;
      case 'pause': p.position_ms = this.position(p); p.paused = true; p.phase = 'paused'; break;
      case 'stop': p.position_ms = p.start_ms; p.paused = true; p.phase = 'paused'; break;
      case 'seek': p.position_ms = Number(action.payload?.position_ms ?? 0); break;
      case 'set_volume': p.volume = Number(action.payload?.volume ?? 100); break;
      case 'set_muted': p.muted = Boolean(action.payload?.muted); break;
    }
    p.position_at_ms = now;
    if (isMusic) this.music.publish(); else this.publishPlayback();
  }

  emit(event: UiOnlyEngineEvent): void {
    for (const listener of this.listeners) {
      try {
        listener({ payload: event });
      } catch {
      }
    }
  }

  syncEvents(): UiOnlyEngineEvent[] {
    const snapshot = this.snapshot();
    return [
      { type: 'service_changed', payload: { service: snapshot.service, version: snapshot.version } },
      { type: 'program_changed', payload: { program_state: snapshot.program_state, version: snapshot.version } },
    ];
  }

  persistAndBroadcast(): void {
    saveUiOnlyStore(this.store);
    for (const event of this.syncEvents()) this.emit(event);
  }

  listen(handler: UiOnlyListener): UnlistenFn {
    this.listeners.add(handler);
    for (const event of this.syncEvents()) handler({ payload: event });
    return () => this.listeners.delete(handler);
  }

  recomputeNextItem(): void {
    const items = this.items();
    const activeId = this.store.program_state.active_item_id;
    const idx = activeId == null ? -1 : items.findIndex((it) => it.id === activeId);
    const next = idx >= 0 ? items.slice(idx + 1).find(it => it.kind.kind !== 'section') ?? null : null;
    this.store.program_state.next_item_id = next ? next.id : null;
  }

  setActiveItem(itemId: string | null, step = 0): void {
    const listed = this.items();
    let index = itemId == null ? -1 : listed.findIndex(it => it.id === itemId);
    while (index >= 0 && index < listed.length && listed[index].kind.kind === 'section') index++;
    if (index >= listed.length) index = -1;
    if (index >= 0) itemId = listed[index].id;
    const before = { id: this.store.program_state.active_item_id, step: this.store.program_state.active_step_index };
    this.store.program_state.active_item_id = itemId;
    this.store.program_state.active_caption = '';
    this.store.program_state.active_parallel = '';
    this.syncPlayback(index >= 0 ? listed[index] : null);
    this.recomputeNextItem();

    const item = itemId != null ? listed.find((it) => it.id === itemId) || null : null;

    if (item?.kind.kind === 'text') {
      if (item.background) this.store.program_state.background = { kind: /\.(mp4|mov|webm|mkv)$/i.test(item.background) ? 'video' : 'image', path: item.background };
      const steps = item.kind.data.steps || [];
      const idx = steps.length > 0 ? (Number.isInteger(step) && step >= 0 && step < steps.length ? step : 0) : null;
      this.store.program_state.active_step_index = idx;
      this.store.program_state.active_text = idx != null ? steps[idx] || '' : '';
      this.store.program_state.active_caption = idx != null ? item.kind.data.captions?.[idx] ?? '' : '';
      this.store.program_state.active_parallel = idx != null ? item.kind.data.parallel?.[idx] ?? '' : '';
    } else {
      if (item?.kind.kind === 'image' || item?.kind.kind === 'video') this.store.program_state.background = { kind: item.kind.kind, path: item.kind.data.path };
      this.store.program_state.active_step_index = null;
      if (item?.kind.kind === 'presentation') {
        const paths = item.kind.data.slides ?? [];
        const index = Number.isInteger(step) && step >= 0 && step < paths.length ? step : 0;
        this.store.program_state.background = { kind: 'image', path: paths[index] || item.kind.data.path };
        this.store.program_state.active_step_index = paths.length ? index : null;
      }
      if (item?.kind.kind === 'capture' && item.kind.data.inputs?.length) {
        const count = item.kind.data.inputs.length;
        this.store.program_state.active_step_index = Number.isInteger(step) && step >= 0 && step < count ? step : 0;
      }
      this.store.program_state.active_text = '';
    }
    if (before.id !== itemId) this.scheduleAdvance(item);
    this.layers.navigated(this.store.program_state, before.id !== itemId, before.step !== this.store.program_state.active_step_index);
  }

  scheduleAdvance(item: SessionItem | null) {
    clearTimeout(this.advanceTimer);
    const ms = item?.kind.kind === 'image' ? item.kind.data.options?.advance_ms : undefined;
    this.store.program_state.advance_at_ms = ms ? Date.now() + ms : undefined;
    if (!ms || !item) return;
    this.advanceTimer = setTimeout(() => {
      if (this.store.program_state.active_item_id !== item.id) return;
      const items = this.items();
      const next = items.slice(items.findIndex(i => i.id === item.id) + 1).find(i => !['section', 'audio'].includes(i.kind.kind));
      if (!next) return;
      this.setActiveItem(next.id);
      this.bumpVersion();
      this.persistAndBroadcast();
    }, ms);
  }

  displays() {
    return { monitors: UI_ONLY_MONITORS, shown: Object.values(this.screens).some(screen => screen.shown), outputs: structuredClone(this.screens) };
  }
  invoke<T = unknown>(command: string, args?: Record<string, unknown>): Promise<T> {
    return runDemoCommand<T>(this, command, args);
  }
}

export let uiOnlyEngineSingleton: UiOnlyEngine | null = null;

export function uiOnlyEngine(): UiOnlyEngine {
  if (!uiOnlyEngineSingleton) uiOnlyEngineSingleton = new UiOnlyEngine();
  return uiOnlyEngineSingleton;
}
