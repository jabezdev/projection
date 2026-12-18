import { expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { Window } from 'happy-dom';

const remote = new URL('../../../../network_server/remote/', import.meta.url);
const read = name => readFileSync(new URL(name, remote), 'utf8');

async function openRemote() {
  const window = new Window({ url: 'http://palto.local:8080/' });
  window.document.documentElement.innerHTML = read('index.html').replace(/<script[^>]*><\/script>/g, '');
  const sent = [];
  window.fetch = async () => ({ status: 200, ok: true, json: async () => ({}) });
  window.WebSocket = class {
    static OPEN = 1;
    readyState = 1;
    addEventListener() {}
    send(message) { sent.push(JSON.parse(message).type); }
  };
  window.localStorage.setItem('palto.token', 'token');
  window.eval(`${['slides.js', 'remote.js', 'presenter.js'].map(read).join('\n')}\nwindow.receive = receive;`);
  await new Promise(resolve => setTimeout(resolve, 20));
  const item = { id: 'a', title: 'Welcome', kind: { kind: 'text', data: { steps: ['Hello church', 'Second'], captions: [] } } };
  window.receive({ type: 'service_changed', payload: { service: { service: { title: 'Sunday' }, items: [item] } } });
  window.receive({ type: 'program_changed', payload: { program_state: { active_item_id: 'a', active_step_index: 0, active_text: 'Hello church', display: 'live', cleared: {} } } });
  return { window, sent, byId: id => window.document.getElementById(id) };
}

test('the present view shows the current slide and sends steps and black', async () => {
  const { sent, byId } = await openRemote();
  expect(byId('present').hidden).toBe(true);
  byId('present-open').click();
  expect(byId('present').hidden).toBe(false);
  expect(byId('present-text').textContent).toBe('Hello church');
  byId('present-next').click();
  byId('present-back').click();
  byId('present-black').click();
  expect(sent).toEqual(['next', 'prev', 'toggle_black']);
});

test('clicker keys and Enter advance, Escape and Exit leave', async () => {
  const { window, sent, byId } = await openRemote();
  byId('present-open').click();
  for (const key of ['PageDown', 'PageUp', 'Enter']) window.document.dispatchEvent(new window.KeyboardEvent('keydown', { key }));
  expect(sent).toEqual(['next', 'prev', 'next']);
  window.document.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'Escape' }));
  expect(byId('present').hidden).toBe(true);
  byId('present-open').click();
  byId('present-exit').click();
  expect(byId('present').hidden).toBe(true);
});
