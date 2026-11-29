import { test, expect } from 'bun:test';
import { UiOnlyEngine } from './engine';

function engine() {
  const storage = new Map();
  Object.assign(globalThis, {
    window: Object.assign(new EventTarget(), { localStorage: { getItem: key => storage.get(key) ?? null, setItem: (key, value) => storage.set(key, value) } }),
  });
  return new UiOnlyEngine();
}

test('presentation navigation visits slides before moving to the next item', async () => {
  const e = engine();
  const item = e.items().find(i => i.kind.kind === 'presentation');
  expect(item).toBeDefined();
  await e.invoke('cue', { itemId: item.id, index: 0 });
  for (let i = 1; i < item.kind.data.slides.length; i++) {
    await e.invoke('nav_next');
    expect(e.store.program_state.active_item_id).toBe(item.id);
    expect(e.store.program_state.active_step_index).toBe(i);
    expect(e.store.program_state.background.path).toBe(item.kind.data.slides[i]);
  }
  await e.invoke('nav_prev');
  expect(e.store.program_state.active_step_index).toBe(item.kind.data.slides.length - 2);
});

test('selection updates scripture captions and clears them on other items', async () => {
  const e = engine();
  const item = { id: 'scripture', kind: { kind: 'text', data: { steps: ['First', 'Second'], captions: ['John 3:16', 'John 3:17'], parallel: ['Uno', 'Dos'] } } };
  const other = { id: 'image', kind: { kind: 'image', data: { path: '/demo/welcome.svg' } } };
  e.items = () => [item, other];
  await e.invoke('go_to_item', { itemId: item.id });
  expect(e.store.program_state.active_caption).toBe(item.kind.data.captions[0]);
  await e.invoke('nav_next');
  expect(e.store.program_state.active_caption).toBe(item.kind.data.captions[1]);
  await e.invoke('go_to_step', { index: 0 });
  expect(e.store.program_state.active_caption).toBe(item.kind.data.captions[0]);
  await e.invoke('go_to_item', { itemId: other.id });
  expect(e.store.program_state.active_caption).toBe('');
  expect(e.store.program_state.active_parallel).toBe('');
});
