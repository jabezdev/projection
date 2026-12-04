import { afterEach, beforeEach, expect, mock, spyOn, test } from 'bun:test';
import { createElement as h, act } from 'react';
import { Window } from 'happy-dom';
import { demoService, demoSongs, demoMedia } from '../../demo/service';
import { catalog, resolveService } from '../../api/resolve';
import { cueStatus, groupRundown, itemSummary } from './rundown';

let displays;
let native = false;
let addedDemo;
const listeners = new Map();
const invoke = mock(async (command) => {
  if (command === 'list_templates') return [];
  if (command === 'get_output_displays') return displays;
  if (command === 'add_demo_service') return addedDemo;
  return undefined;
});
mock.module('../../api/tauri', () => ({
  invoke, invokeBytes: mock(async () => {}), isTauri: () => native,
  listen: async (event, handler) => { listeners.set(event, handler); return () => listeners.delete(event); },
}));

const browser = new Window({ url: 'http://localhost/' });
for (const name of ['window', 'document', 'HTMLElement', 'Node', 'MouseEvent', 'PointerEvent', 'KeyboardEvent', 'Event', 'ResizeObserver']) {
  Object.defineProperty(globalThis, name, { configurable: true, writable: true, value: name === 'window' ? browser : name === 'document' ? browser.document : browser[name] });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
globalThis.requestAnimationFrame = callback => setTimeout(callback, 0);
const intersections = [];
globalThis.IntersectionObserver = class {
  constructor(callback) { this.callback = callback; intersections.push(this); }
  observe(target) { this.target = target; }
  disconnect() { this.target = null; }
};
const scrolled = mock();
browser.HTMLElement.prototype.scrollIntoView = scrolled;
const { createRoot } = await import('react-dom/client');
const { default: SessionPane } = await import('./RundownColumn');
const { default: ServiceMenu } = await import('./service-menu/ServiceMenu');
const { default: MiniLibrary } = await import('./insert/MiniLibrary');
const { FocusTrap } = await import('../../ui/modal/FocusTrap');
const { useOutputsShown } = await import('../../output/useOutputs');
const { useKeyboardInput } = await import('../../api/input');
let root, host, props;

beforeEach(() => {
  browser.document.body.innerHTML = '';
  browser.localStorage.clear();
  invoke.mockClear(); scrolled.mockClear(); listeners.clear(); intersections.length = 0;
  native = false; addedDemo = undefined;
  displays = { shown: true, outputs: { projection: { shown: false }, confidence: { shown: true } } };
  host = document.createElement('div'); document.body.append(host); root = createRoot(host);
  const live = resolveService(demoService(), catalog(demoSongs, demoMedia));
  props = {
    live, projectionShown: false, pending: false, serviceRef: { current: live.service }, services: [live.service],
    program: { display: 'live', active_item_id: 'i101', active_step_index: 0, next_item_id: 'i102' },
    run: work => work(), persist: mock(async () => {}),
    actions: { history: {}, busy: false, notice: '', move: mock(async () => {}), duplicate: mock(async () => {}), remove: mock(async () => {}), removeEmpty: mock(async () => {}), step: mock(async () => {}), addPart: mock(async () => {}) },
    onInsert: mock(), onAddSection: mock(), onOpenSettings: mock(), onOpenBible: mock(), onLoadService: mock(async () => true), onEditService: mock(), onOpenLibrary: mock(), onServicesChanged: mock(async () => {}), confirm: mock(async () => false), onError: mock(), onEditPart: mock(), onCue: mock(async () => {}),
  };
});
afterEach(async () => { await act(async () => root.unmount()); });

async function render(patch = {}) {
  props = { ...props, ...patch };
  props.serviceRef.current = props.live?.service ?? null;
  await act(async () => root.render(h(SessionPane, props)));
}
function button(label) {
  const found = [...document.querySelectorAll('button')].find(node => node.getAttribute('aria-label') === label || node.textContent.trim() === label);
  expect(found, `button: ${label}`).toBeDefined();
  return found;
}
function row(id) { return document.querySelector(`.run-item[data-rundown-item="${id}"]`); }
async function click(element) {
  await act(async () => {
    element.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }));
    element.click();
  });
}
async function drag(element, type, y = 0) {
  const event = new MouseEvent(type, { bubbles: true, cancelable: true, clientY: y });
  Object.defineProperty(event, 'dataTransfer', { value: new browser.DataTransfer() });
  await act(async () => element.dispatchEvent(event));
}

test('rundown starts expanded, counts cues without section headings, and omits secondary labels', async () => {
  await render();
  expect(document.querySelector('.schedule-heading small').textContent).toBe('11');
  expect(document.querySelectorAll('.run-item')).toHaveLength(11);
  expect(document.querySelectorAll('.run-item-details')).toHaveLength(document.querySelectorAll('.run-expand').length);
  expect(row('i103').textContent).not.toContain('4 parts');
  expect(row('i106').textContent).not.toContain('4 slides');
  expect(row('i102').querySelector('.run-state')).toBeNull();
  expect(row('i101').querySelector('.run-state')).toBeNull();
});

test('cue, inspect, edit, and part editing have separate hit targets', async () => {
  await render();
  await click(button('Hide parts for Great Is Thy Faithfulness'));
  await click(button('Show parts for Great Is Thy Faithfulness'));
  expect(row('i103').querySelector('.run-item-details')).not.toBeNull();
  expect(props.onCue).not.toHaveBeenCalled();
  await click(button('Actions for Great Is Thy Faithfulness'));
  await click(button('Edit for this service'));
  expect(props.onEditService).toHaveBeenCalledWith('i103');
  expect(props.onCue).not.toHaveBeenCalled();
  await click(button('Cue Great Is Thy Faithfulness'));
  expect(props.onCue).toHaveBeenLastCalledWith(props.live.items.find(item => item.id === 'i103'), 0);
  const chorus = button('Cue C1, Great Is Thy Faithfulness, occurrence 2');
  await click(chorus);
  expect(props.onCue.mock.calls.at(-1)[1]).toBe(2);
  await act(() => chorus.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true })));
  expect(props.onEditPart.mock.calls.at(-1)[0]).toMatchObject({ itemId: 'i103', occurrence: 1 });
});

test('manual collapse persists when the current cue changes', async () => {
  await render({ program: { ...props.program, active_item_id: 'i103' } });
  expect(row('i103').querySelector('.run-item-details')).not.toBeNull();
  await click(button('Hide parts for Be Thou My Vision'));
  expect(row('i104').querySelector('.run-item-details')).toBeNull();
  expect(row('i103').querySelector('.run-item-details')).not.toBeNull();
  await render({ program: { ...props.program, active_item_id: 'i106' } });
  expect(row('i104').querySelector('.run-item-details')).toBeNull();
  expect(row('i103').querySelector('.run-item-details')).not.toBeNull();
  expect(row('i106').querySelectorAll('.slide-key')).toHaveLength(4);
  expect(props.onCue).not.toHaveBeenCalled();
  await click(button('Cue slide 3 of Sermon slides (PDF)'));
  expect(props.onCue.mock.calls.at(-1)[1]).toBe(2);
});

test('plain text exposes each slide with its own cue action', async () => {
  const source = { id: 'text', title: 'Announcements', content: { kind: 'text', steps: ['First', 'Second'] } };
  const live = resolveService({ ...props.live.service, items: [source] }, catalog(demoSongs, demoMedia));
  await render({ live, program: { ...props.program, active_item_id: 'text' } });
  await click(button('Cue slide 2 of Announcements'));
  expect(props.onCue.mock.calls.at(-1)[1]).toBe(1);
});

test('on-air status requires the projection to be shown, loaded, and in live mode', async () => {
  await render({ projectionShown: true, pending: true });
  expect(row('i101').querySelector('.run-state').textContent).toBe('Loading');
  await render({ pending: false });
  expect(row('i101').querySelector('.run-state').textContent).toBe('On air');
  await render({ program: { ...props.program, display: 'black' } });
  expect(row('i101').querySelector('.run-state')).toBeNull();
  await render({ projectionShown: false });
  expect(row('i101').querySelector('.run-state')).toBeNull();
  expect(cueStatus(false, true).label).toBe('Cued');
  expect(cueStatus(true, false, 'logo').description).toContain('Logo');
  expect(cueStatus(true, false, 'clear').description).toContain('Clear');
  expect(cueStatus(true, false, 'live', true).tone).toBe('ready');
});

test('section collapse and jump to current preserve the cue', async () => {
  await render({ program: { ...props.program, active_item_id: 'i103' } });
  const section = document.querySelector('[data-rundown-item="i112"]');
  await click(section.querySelector('.run-section-toggle'));
  expect(row('i103')).toBeNull();
  expect(section.textContent).not.toContain('Cued');
  await act(() => intersections.at(-1).callback([{ isIntersecting: false, intersectionRatio: 0 }]));
  await click(document.querySelector('.rundown-jump'));
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 5)); });
  expect(row('i103')).not.toBeNull();
  expect(scrolled).toHaveBeenCalledWith({ block: 'center', behavior: 'smooth' });
  expect(props.onCue).not.toHaveBeenCalled();
});

test('fixed add, insertion gaps, and row menus keep the requested insertion position', async () => {
  await render();
  await click(button('Add item'));
  expect(props.onInsert.mock.calls.at(-1)[0]).toBe('i111');
  await click(button('Insert after Great Is Thy Faithfulness'));
  expect(props.onInsert.mock.calls.at(-1)[0]).toBe('i103');
  await click(button('Actions for Great Is Thy Faithfulness'));
  await click(button('Insert after…'));
  expect(props.onInsert.mock.calls.at(-1)[0]).toBe('i103');
  expect(props.onInsert.mock.calls.at(-1)[1]).toBe(row('i103'));
  expect(props.onCue).not.toHaveBeenCalled();
});

test('a section drag targets the whole destination section and never cues', async () => {
  await render();
  await drag(button('Reorder section Praise & Worship and its 2 items'), 'dragstart');
  expect(document.querySelector('.rundown-drag-notice').textContent).toContain('2 items together');
  const destination = row('i106');
  destination.closest('.run-group').getBoundingClientRect = () => ({ top: 100, height: 200 });
  await drag(destination, 'dragover', 120);
  expect(destination.closest('.run-group').classList.contains('is-drop-before')).toBe(true);
  await drag(destination, 'drop', 120);
  expect(props.actions.move).toHaveBeenCalledWith('i112', 'i113', true);
  expect(props.onCue).not.toHaveBeenCalled();
  expect(document.querySelector('.rundown-drag-notice')).toBeNull();
});

test('menus support arrow keys, Escape, and outside dismissal without cueing', async () => {
  await render();
  const trigger = button('Actions for Great Is Thy Faithfulness');
  await click(trigger);
  expect(document.activeElement.textContent).toBe('Edit for this service');
  await act(() => document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true })));
  expect(document.activeElement.textContent).toBe('Graphics for this service…');
  await act(() => document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true })));
  expect(document.activeElement.textContent).toBe('Insert after…');
  await act(() => document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })));
  expect(document.querySelector('[role=menu]')).toBeNull();
  expect(document.activeElement).toBe(trigger);
  await click(trigger);
  await click(document.body);
  expect(document.querySelector('[role=menu]')).toBeNull();
  expect(props.onCue).not.toHaveBeenCalled();
});

test('service selector, item picker, and section controls focus without scrolling the viewport', async () => {
  const focus = spyOn(browser.HTMLElement.prototype, 'focus');
  try {
    await render();
    await click(button(`Switch service, ${props.live.service.title}`));
    expect(document.activeElement.getAttribute('aria-label')).toBe('Find a service');
    expect(focus).toHaveBeenLastCalledWith({ preventScroll: true });

    await click(button('Schedule options'));
    expect(document.activeElement.textContent).toBe('New section');
    expect(focus).toHaveBeenLastCalledWith({ preventScroll: true });

    await act(async () => root.render(h(MiniLibrary, { top: 100, left: 10, where: 'At the end of the service', songs: demoSongs, media: demoMedia, onClose: mock(), onPick: mock(async () => {}), onImport: mock(async () => {}), onSlides: mock() })));
    expect(document.activeElement.getAttribute('aria-label')).toBe('Search the library');
    expect(focus).toHaveBeenLastCalledWith({ preventScroll: true });

    await act(async () => root.render(h(FocusTrap, { className: 'modal-backdrop' }, h('button', null, 'Cancel'))));
    expect(document.activeElement.textContent).toBe('Cancel');
    expect(focus).toHaveBeenLastCalledWith({ preventScroll: true });
  } finally { focus.mockRestore(); }
});

test('projection keyboard shortcuts are suspended while an action menu is open', async () => {
  function WithKeyboard() {
    useKeyboardInput({ version: 1, bindings: [{ trigger: { device: 'key', key: 'PageDown', ctrl: false, alt: false, shift: false }, action: 'next' }] }, props.onError);
    return h(SessionPane, props);
  }
  await act(async () => root.render(h(WithKeyboard)));
  await click(button('Actions for Great Is Thy Faithfulness'));
  await act(() => document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'PageDown', bubbles: true, cancelable: true })));
  expect(invoke.mock.calls.some(([command]) => command === 'trigger_action')).toBe(false);
  await click(document.body);
  await act(async () => document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'PageDown', bubbles: true, cancelable: true })));
  expect(invoke).toHaveBeenCalledWith('trigger_action', { action: 'next' });
});

test('busy state blocks changes while cue and inspection remain available', async () => {
  await render({ actions: { ...props.actions, busy: true } });
  expect(button('Add item').disabled).toBe(true);
  expect(button('Actions for Great Is Thy Faithfulness').disabled).toBe(true);
  expect(button('Reorder Great Is Thy Faithfulness').getAttribute('draggable')).toBe('false');
  await click(button('Hide parts for Great Is Thy Faithfulness'));
  await click(button('Show parts for Great Is Thy Faithfulness'));
  expect(row('i103').querySelector('.run-item-details')).not.toBeNull();
  await click(button('Cue Great Is Thy Faithfulness'));
  expect(props.onCue).toHaveBeenCalledTimes(1);
});

test('service switcher groups dates, searches leaders, and counts items without headings', async () => {
  const future = { ...props.live.service, id: 'future', title: 'Evening', leader: 'Mara', scheduledAtMs: Date.now() + 86400000 };
  const past = { ...props.live.service, id: 'past', title: 'Last week', scheduledAtMs: Date.now() - 7 * 86400000 };
  await render({ services: [future, past, props.live.service] });
  await click(button(`Switch service, ${props.live.service.title}`));
  expect([...document.querySelectorAll('.service-list-group h3')].map(node => node.textContent)).toEqual(['Upcoming & today', 'Past services']);
  expect(document.querySelector('.service-row').textContent).toContain('11 items');
  const input = document.querySelector('[aria-label="Find a service"]');
  await act(() => {
    Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype, 'value').set.call(input, 'Mara');
    input.dispatchEvent(new browser.Event('input', { bubbles: true }));
  });
  expect(document.querySelectorAll('.service-row')).toHaveLength(1);
  expect(document.querySelector('.service-row').textContent).toContain('Evening');
});

test('a declined service load keeps the switcher open and a completed load dismisses it', async () => {
  const other = { ...props.live.service, id: 'other', title: 'Other service' };
  props.onLoadService.mockImplementation(async () => false);
  await render({ services: [props.live.service, other] });
  await click(button(`Switch service, ${props.live.service.title}`));
  const select = () => [...document.querySelectorAll('.service-row-main')].find(node => node.textContent.includes('Other service'));
  await click(select());
  expect(props.onLoadService).toHaveBeenCalledWith('other');
  expect(document.querySelector('[aria-label="Switch service"]')).not.toBeNull();
  props.onLoadService.mockImplementation(async () => true);
  await click(select());
  expect(document.querySelector('[aria-label="Switch service"]')).toBeNull();
});

test('existing desktop users can add and find the demo without changing the loaded service', async () => {
  native = true;
  addedDemo = { ...props.live.service, id: 'bundled-demo', title: 'Demo Sunday Service' };
  await act(async () => root.render(h(ServiceMenu, {
    live: props.live, services: props.services, persist: props.persist, onLoad: props.onLoadService, onEdit: props.onEditService,
    onListChanged: props.onServicesChanged, confirm: props.confirm, onError: props.onError,
  })));
  await click(button(`Switch service, ${props.live.service.title}`));
  await click(button('Add demo service'));
  expect(invoke).toHaveBeenCalledWith('add_demo_service');
  expect(props.onServicesChanged).toHaveBeenCalledTimes(1);
  expect(document.querySelector('[aria-label="Find a service"]').value).toBe('Demo Sunday Service');
  expect(props.onLoadService).not.toHaveBeenCalled();
  expect(props.onCue).not.toHaveBeenCalled();
});

test('empty and unloaded services have actionable guidance', async () => {
  await render({ live: { service: { ...props.live.service, items: [] }, items: [] }, program: null });
  await click(button('Add your first item'));
  expect(props.onInsert.mock.calls.at(-1)[0]).toBeNull();
  await render({ live: null });
  expect(document.querySelector('.rundown-empty h3').textContent).toBe('Start with a service');
  expect(button('Choose a service')).toBeDefined();
  expect(button('New service')).toBeDefined();
});

test('removing a section requires an explicit choice and outside dismissal cancels', async () => {
  await render();
  await click(button('Actions for Praise & Worship'));
  await click(button('Remove section…'));
  expect(document.querySelector('[role=alertdialog]').textContent).toContain('2 items');
  expect(props.actions.remove).not.toHaveBeenCalled();
  await act(() => document.querySelector('.modal-backdrop').dispatchEvent(new MouseEvent('mousedown', { bubbles: true })));
  expect(document.querySelector('[role=alertdialog]')).toBeNull();
  expect(props.actions.remove).not.toHaveBeenCalled();
  await click(button('Actions for Praise & Worship'));
  await click(button('Remove section…'));
  await click(button('Only the heading'));
  expect(props.actions.remove).toHaveBeenCalledWith('i112');
});

test('projection visibility does not mistake an enabled confidence screen for projection', async () => {
  function Probe() { return h('output', null, String(useOutputsShown('projection'))); }
  await act(() => root.render(h(Probe)));
  expect(document.querySelector('output').textContent).toBe('false');
  displays.outputs.projection.shown = true;
  await act(async () => listeners.get('output:shown')({ payload: true }));
  expect(document.querySelector('output').textContent).toBe('true');
});

test('grouping preserves loose cues and empty sections; metadata uses the source scripture type', () => {
  const section = id => ({ id, title: id, kind: { kind: 'section', data: {} } });
  const text = { id: 'text', title: 'Passage', kind: { kind: 'text', data: { steps: ['Verse'] } } };
  const groups = groupRundown([text, section('a'), section('b')]);
  expect(groups.map(group => [group.section?.id ?? null, group.items.length])).toEqual([[null, 1], ['a', 0], ['b', 0]]);
  expect(itemSummary(text, { id: 'text', content: { kind: 'scripture', reference: 'John 3:16', translation: 'KJV' } })).toEqual(['KJV', '1 slide']);
});

test('scrolling past the current cue toggles the jump button without scanning the schedule', async () => {
  await render();
  const search = spyOn(props.live.items, 'find');
  try {
    for (const visible of [false, true, false, true]) {
      await act(() => intersections.at(-1).callback([{ isIntersecting: visible, intersectionRatio: Number(visible) }]));
      expect(!!document.querySelector('.rundown-jump')).toBe(!visible);
    }
    expect(search.mock.calls.length).toBe(0);
  } finally { search.mockRestore(); }
});
