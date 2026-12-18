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

test('demo engine supports adding, updating, and removing outputs', async () => {
  const e = engine();
  const initial = await e.invoke('get_outputs');
  expect(initial.outputs.map(o => o.id)).toEqual(['projection', 'confidence']);
  const afterAdd = await e.invoke('add_output', { kind: 'lowerThird' });
  expect(afterAdd.outputs.length).toBe(3);
  const lt = afterAdd.outputs[2];
  expect(lt.maxLines).toBe(2);
  expect(lt.look).toBe('lower-third');
  const afterUpdate = await e.invoke('update_output', { output: { ...lt, name: 'Stream LT', maxLines: 3 } });
  expect(afterUpdate.outputs[2].name).toBe('Stream LT');
  expect(afterUpdate.outputs[2].maxLines).toBe(3);
  const afterRemove = await e.invoke('remove_output', { id: lt.id });
  expect(afterRemove.outputs.length).toBe(2);
});

test('demo engine supports audience messages, props, announcement loops and signage', async () => {
  const e = engine();
  const cfg = await e.invoke('get_overlays_config');
  expect(cfg.templates.length).toBeGreaterThanOrEqual(4);
  expect(cfg.props.length).toBeGreaterThanOrEqual(4);

  await e.invoke('send_audience_message', {
    message: { id: 'm1', text: 'Parent of #42', style: 'corner', position: 'top_right', severity: 'notice', duration_ms: 45_000, ticker_passes: 0, ticker_speed: 120, targets: { mode: 'audience_only' } },
    templateId: 'tpl-nursery',
    immediate: false,
  });
  await e.invoke('send_audience_message', {
    message: { id: 'm2', text: 'Move car ABC', style: 'ticker', position: 'bottom', severity: 'urgent', duration_ms: 0, ticker_passes: 3, ticker_speed: 120, targets: { mode: 'audience_only' } },
    templateId: 'tpl-parking',
    immediate: false,
  });
  expect(e.store.program_state.audience_message.text).toBe('Parent of #42');
  expect(e.store.program_state.audience_queue.length).toBe(1);
  await e.invoke('dismiss_audience_message');
  expect(e.store.program_state.audience_message.text).toBe('Move car ABC');
  expect(e.store.program_state.audience_queue.length).toBe(0);

  await e.invoke('toggle_prop', { propId: 'prop-clock' });
  await e.invoke('toggle_prop', { propId: 'prop-welcome-strap' });
  expect(e.store.program_state.active_props.length).toBe(2);
  await e.invoke('clear_props', { includeLocked: false });
  expect(e.store.program_state.active_props.map(p => p.prop_id)).toEqual(['prop-clock']);

  await e.invoke('start_announcement_loop', { loopId: 'loop-preservice' });
  expect(e.store.program_state.announcements[0].slide_index).toBe(0);
  await e.invoke('control_announcement_loop', { loopId: 'loop-preservice', action: { type: 'next' } });
  expect(e.store.program_state.announcements[0].slide_index).toBe(1);
  await e.invoke('control_announcement_loop', { loopId: 'loop-preservice', action: { type: 'stop' } });
  expect(e.store.program_state.announcements.length).toBe(0);
});
