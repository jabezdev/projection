import { afterEach, beforeEach, expect, mock, test } from 'bun:test';
import { createElement as h, act } from 'react';
import { Window } from 'happy-dom';

const invoke = mock(async command => command === 'set_output_monitor' ? true : undefined);
mock.module('../api/tauri', () => ({ invoke, isTauri: () => true, listen: async () => () => {} }));

const browser = new Window({ url: 'http://localhost/' });
for (const name of ['window', 'document', 'HTMLElement', 'Node', 'DOMRect', 'MutationObserver']) {
  Object.defineProperty(globalThis, name, { configurable: true, writable: true, value: name === 'window' ? browser : name === 'document' ? browser.document : browser[name] });
}
globalThis.getComputedStyle = browser.getComputedStyle.bind(browser);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
Object.defineProperty(browser.document, 'visibilityState', { configurable: true, value: 'visible' });
Object.defineProperty(browser, 'innerWidth', { value: 1280 });
Object.defineProperty(browser, 'innerHeight', { value: 800 });
Object.defineProperty(browser, 'devicePixelRatio', { value: 2 });
let frameId = 0;
const frames = new Map();
globalThis.requestAnimationFrame = callback => { frames.set(++frameId, callback); return frameId; };
globalThis.cancelAnimationFrame = id => frames.delete(id);
globalThis.ResizeObserver = class { observe() {} disconnect() {} };
let boxes = new WeakMap();
const viewport = new DOMRect(0, 0, 1280, 800);
const projection = new DOMRect(900, 100, 300, 169);
const confidence = new DOMRect(900, 420, 300, 169);
browser.HTMLElement.prototype.getBoundingClientRect = function () {
  if (boxes.has(this)) return boxes.get(this);
  if (this.classList.contains('live-monitor')) return this.querySelector('[aria-label]')?.getAttribute('aria-label') === 'Projection' ? projection : confidence;
  return viewport;
};
const { createRoot } = await import('react-dom/client');
const { LiveMonitor } = await import('./NativePreview');
const { visibleMonitorRect } = await import('./monitorVisibility');
let root, host;

async function settle(change = () => {}) {
  await act(async () => { change(); await browser.happyDOM.whenAsyncComplete(); });
  await act(async () => {
    const pending = [...frames.values()]; frames.clear();
    for (const callback of pending) callback(0);
    await browser.happyDOM.whenAsyncComplete();
  });
}
function monitorCalls() { return invoke.mock.calls.filter(([command]) => command === 'set_output_monitor').map(([, args]) => args); }
function popup(rect, className = 'service-popover') {
  const panel = document.createElement('div');
  panel.className = className; panel.setAttribute('data-covers-monitors', '');
  boxes.set(panel, rect);
  return panel;
}

beforeEach(async () => {
  document.body.innerHTML = ''; boxes = new WeakMap(); frames.clear();
  host = document.createElement('div'); document.body.append(host); root = createRoot(host);
  await settle(() => root.render(h('div', null, h(LiveMonitor, { target: 'projection', label: 'Projection' }), h(LiveMonitor, { target: 'confidence', label: 'Confidence' }))));
  invoke.mockClear();
});
afterEach(async () => { await act(async () => root.unmount()); frames.clear(); });

test('native monitor bounds retain device-pixel scaling', () => {
  expect(visibleMonitorRect(document.querySelector('.live-monitor'))).toEqual({ x: 1800, y: 200, width: 600, height: 338 });
});

test.each(['service-popover', 'mini-library', 'rundown-action-menu'])('%s leaves both native previews running when it stays in the left column', async className => {
  const panel = popup(new DOMRect(12, 80, 560, 500), className);
  await settle(() => document.body.append(panel));
  expect(monitorCalls()).toEqual([]);
  await settle(() => panel.remove());
  expect(monitorCalls()).toEqual([]);
});

test('an overlapping popup hides and restores only the covered preview', async () => {
  const panel = popup(new DOMRect(850, 90, 350, 210));
  await settle(() => document.body.append(panel));
  expect(monitorCalls()).toEqual([{ target: 'projection', rect: null }]);
  await settle(() => panel.remove());
  expect(monitorCalls()).toEqual([
    { target: 'projection', rect: null },
    { target: 'projection', rect: { x: 1800, y: 200, width: 600, height: 338 } },
  ]);
});

test('a modal backdrop still hides both native previews and restores them on dismissal', async () => {
  const modal = document.createElement('div'); modal.className = 'modal-backdrop';
  await settle(() => document.body.append(modal));
  expect(monitorCalls()).toEqual([{ target: 'projection', rect: null }, { target: 'confidence', rect: null }]);
  invoke.mockClear();
  await settle(() => modal.remove());
  expect(monitorCalls()).toEqual([
    { target: 'projection', rect: { x: 1800, y: 200, width: 600, height: 338 } },
    { target: 'confidence', rect: { x: 1800, y: 840, width: 600, height: 338 } },
  ]);
});

test('hidden overlays do not interrupt previews', async () => {
  const hidden = document.createElement('div'); hidden.hidden = true;
  const modal = document.createElement('div'); modal.className = 'modal-backdrop'; hidden.append(modal);
  const invisible = popup(viewport); invisible.style.visibility = 'hidden';
  const removed = popup(viewport); removed.style.display = 'none';
  await settle(() => document.body.append(hidden, invisible, removed));
  expect(monitorCalls()).toEqual([]);
});

test('moving a popup reevaluates overlap without remounting it', async () => {
  const panel = popup(new DOMRect(10, 80, 350, 210));
  await settle(() => document.body.append(panel));
  expect(monitorCalls()).toEqual([]);
  await settle(() => { boxes.set(panel, new DOMRect(850, 90, 350, 210)); panel.style.left = '850px'; });
  expect(monitorCalls()).toEqual([{ target: 'projection', rect: null }]);
  await settle(() => { boxes.set(panel, new DOMRect(10, 80, 350, 210)); panel.style.left = '10px'; });
  expect(monitorCalls().at(-1)).toEqual({ target: 'projection', rect: { x: 1800, y: 200, width: 600, height: 338 } });
});

test('touching a preview edge does not count as covering it', async () => {
  const panel = popup(new DOMRect(10, 100, 890, 169));
  await settle(() => document.body.append(panel));
  expect(monitorCalls()).toEqual([]);
});

test('clipped and off-screen monitor bounds remain hidden', () => {
  const monitor = document.querySelector('.live-monitor');
  boxes.set(monitor, new DOMRect(1200, 100, 300, 169));
  expect(visibleMonitorRect(monitor)).toBeNull();
  boxes.set(monitor, projection); boxes.set(host, new DOMRect(0, 0, 1000, 800)); host.style.overflow = 'hidden';
  expect(visibleMonitorRect(monitor)).toBeNull();
});

test('ordinary page changes wait for the next frame before measuring', async () => {
  const bar = document.createElement('div');
  await settle(() => document.body.append(bar));
  const measure = browser.HTMLElement.prototype.getBoundingClientRect;
  let measured = 0;
  browser.HTMLElement.prototype.getBoundingClientRect = function () { measured++; return measure.call(this); };
  try {
    await act(async () => { bar.style.setProperty('--progress', '40%'); bar.className = 'is-live'; await browser.happyDOM.whenAsyncComplete(); });
    expect(measured).toBe(0);
    await settle();
    expect(measured).toBeGreaterThan(0);
    expect(monitorCalls()).toEqual([]);
  } finally { browser.HTMLElement.prototype.getBoundingClientRect = measure; }
});

test('scrolling either operator list skips unrelated monitor measurements', async () => {
  const schedule = document.createElement('div');
  const lyrics = document.createElement('div');
  await settle(() => document.body.append(schedule, lyrics));
  const measure = browser.HTMLElement.prototype.getBoundingClientRect;
  let reads = 0;
  browser.HTMLElement.prototype.getBoundingClientRect = function () {
    reads++;
    return measure.call(this);
  };
  try {
    for (const list of [schedule, lyrics]) {
      for (let i = 0; i < 10; i++) {
        await settle(() => list.dispatchEvent(new browser.Event('scroll')));
      }
    }
    expect(reads).toBe(0);
    await settle(() => host.dispatchEvent(new browser.Event('scroll')));
    expect(reads).toBeGreaterThan(0);
  } finally { browser.HTMLElement.prototype.getBoundingClientRect = measure; }
});

test('scrolling an overlay ancestor still updates monitor coverage', async () => {
  const list = document.createElement('div');
  const panel = popup(new DOMRect(12, 80, 350, 210));
  list.append(panel);
  await settle(() => document.body.append(list));
  boxes.set(panel, new DOMRect(850, 90, 350, 210));
  await settle(() => list.dispatchEvent(new browser.Event('scroll')));
  expect(monitorCalls()).toEqual([{ target: 'projection', rect: null }]);
});
