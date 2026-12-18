import type { AnnouncementControl, AudienceMessageRequest, OverlaysConfig } from '../output/overlays';
import { emitUiOnly } from './events';
import type { UiOnlyEngine } from './engine';
import type { Handled } from './records';

export function runOverlayCommand(engine: UiOnlyEngine, command: string, args: Record<string, unknown> | undefined, now: number): Handled {
  const program = engine.store.program_state;
  switch (command) {
    case 'get_overlays_config':
      return { done: true, value: structuredClone(engine.overlaysConfig) };
    case 'save_overlays_config': {
      engine.overlaysConfig = structuredClone(args?.config as OverlaysConfig);
      const next = structuredClone(engine.overlaysConfig);
      emitUiOnly('overlays:changed', next);
      return { done: true, value: next };
    }
    case 'send_audience_message': {
      const msg = args?.message as AudienceMessageRequest;
      const immediate = Boolean(args?.immediate);
      const text = msg.text.trim();
      if (!text) throw new Error('Enter a message to show');
      const entry = {
        text,
        templateId: (args?.templateId as string | null) ?? undefined,
        style: msg.style,
        position: msg.position,
        severity: msg.severity,
        durationSecs: Math.floor(msg.duration_ms / 1000),
        tickerPasses: msg.ticker_passes,
        tickerSpeed: msg.ticker_speed,
        targets: msg.targets,
        sentAtMs: now,
      };
      engine.overlaysConfig = {
        ...engine.overlaysConfig,
        history: [entry, ...engine.overlaysConfig.history.filter(h => h.text !== text)].slice(0, 15),
      };
      if (immediate || !program.audience_message) {
        program.audience_message = {
          id: msg.id || `msg-${now}`,
          text,
          style: msg.style,
          position: msg.position,
          severity: msg.severity,
          started_at_ms: now,
          expires_at_ms: msg.duration_ms > 0 ? now + msg.duration_ms : undefined,
          ticker_passes: msg.ticker_passes,
          ticker_speed: msg.ticker_speed,
          targets: msg.targets,
        };
      } else {
        program.audience_queue = [...(program.audience_queue ?? []), { ...msg, text }];
      }
      engine.bumpVersion();
      engine.persistAndBroadcast();
      const next = structuredClone(engine.overlaysConfig);
      emitUiOnly('overlays:changed', next);
      return { done: true, value: next };
    }
    case 'dismiss_audience_message': {
      const queue = [...(program.audience_queue ?? [])];
      const nextMsg = queue.shift();
      program.audience_queue = queue;
      program.audience_message = nextMsg ? {
        id: nextMsg.id || `msg-${now}`,
        text: nextMsg.text,
        style: nextMsg.style,
        position: nextMsg.position,
        severity: nextMsg.severity,
        started_at_ms: now,
        expires_at_ms: nextMsg.duration_ms > 0 ? now + nextMsg.duration_ms : undefined,
        ticker_passes: nextMsg.ticker_passes,
        ticker_speed: nextMsg.ticker_speed,
        targets: nextMsg.targets,
      } : null;
      engine.bumpVersion();
      engine.persistAndBroadcast();
      return { done: true, value: undefined };
    }
    case 'remove_queued_message': {
      const id = String(args?.id ?? '');
      program.audience_queue = (program.audience_queue ?? []).filter(m => m.id !== id);
      engine.bumpVersion();
      engine.persistAndBroadcast();
      return { done: true, value: undefined };
    }
    case 'clear_audience_queue': {
      program.audience_queue = [];
      engine.bumpVersion();
      engine.persistAndBroadcast();
      return { done: true, value: undefined };
    }
    case 'toggle_prop': {
      const propId = String(args?.propId ?? '');
      const def = engine.overlaysConfig.props.find(p => p.id === propId);
      if (!def) throw new Error('That prop no longer exists');
      const current = program.active_props ?? [];
      if (current.some(p => p.prop_id === propId)) {
        program.active_props = current.filter(p => p.prop_id !== propId);
      } else {
        program.active_props = [...current, {
          prop_id: propId,
          locked: def.locked,
          started_at_ms: now,
          expires_at_ms: def.autoClearSecs ? now + def.autoClearSecs * 1000 : undefined,
        }];
      }
      engine.bumpVersion();
      engine.persistAndBroadcast();
      return { done: true, value: undefined };
    }
    case 'clear_props': {
      const includeLocked = Boolean(args?.includeLocked);
      program.active_props = includeLocked ? [] : (program.active_props ?? []).filter(p => p.locked);
      engine.bumpVersion();
      engine.persistAndBroadcast();
      return { done: true, value: undefined };
    }
    case 'start_announcement_loop': {
      const loopId = String(args?.loopId ?? '');
      const loop = engine.overlaysConfig.announcements.find(l => l.id === loopId);
      if (!loop) throw new Error('That announcement loop no longer exists');
      const slides = loop.slides.filter(s => s.enabled);
      if (!slides.length) throw new Error('Add or enable at least one slide in this announcement loop first.');
      const entry = {
        loop_id: loopId,
        slide_index: 0,
        slide_count: slides.length,
        playing: true,
        interval_ms: loop.intervalSecs * 1000,
        next_advance_at_ms: now + loop.intervalSecs * 1000,
        shuffle: loop.shuffle,
        stop_on_cue: loop.stopOnCue,
        targets: loop.targets,
      };
      program.announcements = [...(program.announcements ?? []).filter(a => a.loop_id !== loopId), entry];
      engine.bumpVersion();
      engine.persistAndBroadcast();
      return { done: true, value: undefined };
    }
    case 'control_announcement_loop': {
      const loopId = String(args?.loopId ?? '');
      const action = args?.action as AnnouncementControl;
      const list = [...(program.announcements ?? [])];
      if (action.type === 'stop') {
        program.announcements = list.filter(a => a.loop_id !== loopId);
      } else {
        program.announcements = list.map(a => {
          if (a.loop_id !== loopId) return a;
          if (action.type === 'pause') return { ...a, playing: false, next_advance_at_ms: undefined };
          if (action.type === 'resume') return { ...a, playing: true, next_advance_at_ms: now + a.interval_ms };
          if (action.type === 'next') return { ...a, slide_index: (a.slide_index + 1) % a.slide_count };
          if (action.type === 'prev') return { ...a, slide_index: (a.slide_index + a.slide_count - 1) % a.slide_count };
          return { ...a, slide_index: Math.min(action.index, a.slide_count - 1) };
        });
      }
      engine.bumpVersion();
      engine.persistAndBroadcast();
      return { done: true, value: undefined };
    }
    case 'get_signage_status':
      return {
        done: true,
        value: {
          enabled: engine.overlaysConfig.signage.enabled,
          listening: engine.overlaysConfig.signage.enabled,
          error: null,
          nameUrl: 'http://palto.local:8080/signage',
          addressUrls: engine.overlaysConfig.signage.enabled ? ['http://192.168.1.20:8080/signage'] : [],
          qrSvg: null,
        },
      };
    default:
      return { done: false };
  }
}
