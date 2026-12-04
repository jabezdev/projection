import type { MotionTemplate, Theme } from '../api/motion';
import type { UiOnlyStore } from './types';

function preset(id: string, name: string, color: [number, number, number, number]): Theme {
  const motion: MotionTemplate = {
    id: `${id}-motion`, name, width: 1920, height: 1080, fps: 30, durationIn: 0.6, durationOut: 0.4,
    fields: [{ key: 'text', label: 'Text', default: 'Lyrics' }],
    layers: [
      { id: 'bar', name: 'Bar', kind: { kind: 'solid', color, w: 1920, h: 220 }, inPoint: 0, outPoint: 10, transform: { anchor: [0, 0], position: [0, 860], scale: [1, 1], rotation: 0, opacity: 1, skew: 0 } },
      { id: 'text', name: 'Text', kind: { kind: 'text', field: 'text', font: 'Geist', size: 72, weight: 600, color: [1, 1, 1, 1] }, inPoint: 0, outPoint: 10, transform: { anchor: [0, 0], position: [120, 920], scale: [1, 1], rotation: 0, opacity: 1, skew: 0 } },
    ],
  };
  return { id, name, motion };
}

export function demoThemes(store: UiOnlyStore): Record<string, Theme> {
  store.themes ??= {
    'preset-lower-third': preset('preset-lower-third', 'Lower third', [0, 0, 0, 0.7]),
    'preset-accent-bar': preset('preset-accent-bar', 'Accent bar', [0.9, 0.7, 0.1, 0.9]),
  };
  return store.themes;
}

export function runThemeCommand(store: UiOnlyStore, command: string, payload: Record<string, unknown> = {}): { done: boolean; value?: unknown } {
  const all = demoThemes(store);
  switch (command) {
    case 'list_themes': return { done: true, value: Object.values(all) };
    case 'save_theme': { const theme = payload.theme as Theme; all[theme.id] = structuredClone(theme); return { done: true }; }
    case 'delete_theme': {
      const id = String(payload.theme_id);
      delete all[id];
      for (const service of Object.values(store.services)) for (const item of service.items) if (item.themeId === id) delete item.themeId;
      return { done: true };
    }
    case 'set_item_theme': {
      const itemId = String(payload.item_id);
      const themeId = payload.theme_id ? String(payload.theme_id) : undefined;
      const service = store.active_service_id ? store.services[store.active_service_id] : undefined;
      const item = service?.items.find(i => i.id === itemId);
      if (item) { if (themeId) item.themeId = themeId; else delete item.themeId; }
      return { done: true };
    }
    default: return { done: false };
  }
}
