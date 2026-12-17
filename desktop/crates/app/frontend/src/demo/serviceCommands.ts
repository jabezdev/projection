import type { UiOnlyEngine } from './engine';
import { isPast, newId, type Service, type ServiceItem } from '../api/models';
import { saveUiOnlyStore } from './store';
import { dropHistory, historyOf, recordService, stepService, stepSong } from './history';
import { refresh, writeSong, type Handled } from './records';

function freeze(engine: UiOnlyEngine, service: Service): Service {
  dropHistory(service.id);
  if (!engine.store.frozen.includes(service.id)) engine.store.frozen.push(service.id);
  return { ...service, items: service.items.map(item => item.content.kind === 'song' && !item.content.versionId ? { ...item, content: { ...item.content, versionId: engine.store.songs[item.content.songId]?.current.id } } : item) };
}

function store(engine: UiOnlyEngine, service: Service) {
  const frozen = engine.store.frozen.includes(service.id) ? freeze(engine, service) : service;
  engine.store.services[service.id] = frozen;
  return frozen;
}

function itemName(engine: UiOnlyEngine, items: ServiceItem[]) {
  return (id: string) => {
    const item = items.find(i => i.id === id);
    if (!item) return 'an item';
    if (item.title?.trim()) return item.title.trim();
    const c = item.content;
    if (c.kind === 'song') return engine.store.songs[c.songId]?.title ?? 'a song';
    if (c.kind === 'media') return engine.store.media.find(m => m.id === c.mediaId)?.title ?? 'a media item';
    if (c.kind === 'text') return c.steps[0]?.split('\n')[0] || 'a text item';
    return `a ${c.kind}`;
  };
}

export function runServiceCommand(engine: UiOnlyEngine, command: string, args: Record<string, unknown> | undefined, now: number): Handled {
  const id = String(args?.id ?? '');
  switch (command) {
    case 'list_services': return { done: true, value: Object.values(engine.store.services).sort((a, b) => b.scheduledAtMs - a.scheduledAtMs) };
    case 'get_service': {
      const service = engine.store.services[String(args?.serviceId)];
      if (!service) throw new Error('Service not found');
      return { done: true, value: structuredClone(service) };
    }
    case 'create_service': {
      const service: Service = { id: newId(), title: String(args?.title || '').trim() || 'Service', scheduledAtMs: Number(args?.scheduledAtMs ?? now), items: [] };
      engine.store.services[service.id] = service;
      saveUiOnlyStore(engine.store);
      return { done: true, value: service };
    }
    case 'save_service': {
      const incoming = args?.service as Service;
      const old = engine.store.services[incoming.id];
      const service = store(engine, incoming);
      if (old && !engine.store.frozen.includes(service.id)) recordService(old, service, itemName(engine, [...service.items, ...old.items]));
      if (engine.store.active_service_id === service.id) refresh(engine); else saveUiOnlyStore(engine.store);
      return { done: true };
    }
    case 'edit_history': return { done: true, value: historyOf(id) };
    case 'undo_edit':
    case 'redo_edit': {
      const redo = command === 'redo_edit';
      if (args?.record === 'song') {
        const song = engine.store.songs[id];
        const next = song && stepSong(song, redo);
        const saved = next ? writeSong(engine, next, false) : undefined;
        if (saved) refresh(engine);
        return { done: true, value: { song: saved, history: historyOf(id) } };
      }
      const service = engine.store.services[id];
      const next = service && !engine.store.frozen.includes(id) ? stepService(service, redo) : null;
      if (next) { engine.store.services[id] = next; if (engine.store.active_service_id === id) refresh(engine); else saveUiOnlyStore(engine.store); }
      return { done: true, value: { service: next ?? undefined, history: historyOf(id) } };
    }
    case 'end_service': {
      const service = engine.store.services[String(args?.serviceId)];
      if (service) engine.store.services[service.id] = freeze(engine, { ...service, endedAtMs: service.endedAtMs ?? now });
      refresh(engine); return { done: true };
    }
    case 'freeze_past_services': {
      const cutoff = Number(args?.todayStartsAtMs ?? now);
      const due = Object.values(engine.store.services).filter(s => !engine.store.frozen.includes(s.id) && isPast(s, cutoff));
      for (const service of due) engine.store.services[service.id] = freeze(engine, service);
      if (due.length) refresh(engine);
      return { done: true, value: due.length };
    }
    case 'delete_service': {
      const serviceId = String(args?.serviceId);
      if (engine.store.active_service_id === serviceId) throw new Error('This service is loaded. Load another service before deleting it.');
      delete engine.store.services[serviceId];
      dropHistory(serviceId);
      saveUiOnlyStore(engine.store); return { done: true };
    }
    case 'load_service': {
      engine.store.active_service_id = String(args?.serviceId);
      engine.store.program_state.shown_item_ids = [];
      engine.store.program_state.starts = [];
      engine.setActiveItem(engine.items()[0]?.id ?? null);
      engine.bumpVersion(); engine.persistAndBroadcast(); return { done: true };
    }
    default: return { done: false };
  }
}
