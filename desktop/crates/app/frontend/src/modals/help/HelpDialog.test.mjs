import { afterEach, beforeEach, expect, mock, test } from 'bun:test';
import { createElement as h, act } from 'react';
import { installDom, setValue, buttonNamed } from '../../ui/testDom.mjs';

mock.module('../../api/tauri', () => ({ invoke: mock(async () => undefined), isTauri: () => false, listen: async () => () => {} }));
const browser = installDom();
const { createRoot } = await import('react-dom/client');
const { default: HelpDialog } = await import('./HelpDialog');
const bindings = { version: 1, bindings: [{ trigger: { device: 'key', key: 'PageDown', ctrl: false, alt: false, shift: false }, action: 'next' }, { trigger: { device: 'midi', message: 'note', channel: 1, number: 5 }, action: 'black' }] };
let root, props;

beforeEach(() => {
  browser.document.body.innerHTML = '';
  props = { bindings, onSetup: mock(), onClose: mock() };
  root = createRoot(document.body.appendChild(document.createElement('div')));
});
afterEach(async () => { await act(async () => root.unmount()); });
const render = (patch = {}) => act(async () => root.render(h(HelpDialog, { ...props, ...patch })));

test('opens on the topic it was asked for and lists its text', async () => {
  await render({ topic: 'no-picture' });
  expect(document.querySelector('.help-article h3').textContent).toBe('Nothing shows on the projector');
  expect(document.querySelector('[aria-current]').textContent).toBe('Nothing shows on the projector');
});

test('searching narrows the topic list and picking one shows it', async () => {
  await render();
  await act(async () => setValue(browser, document.querySelector('input[type=search]'), 'hdmi sound'));
  const titles = [...document.querySelectorAll('.help-nav section button')].map(node => node.textContent);
  expect(titles).toEqual(['No sound or the wrong speakers']);
  await act(async () => buttonNamed(titles[0]).click());
  expect(document.querySelector('.help-article h3').textContent).toBe(titles[0]);
});

test('the shortcut sheet shows the keys bound now, not the factory keys', async () => {
  await render();
  await act(async () => buttonNamed('Keyboard shortcuts').click());
  const rows = [...document.querySelectorAll('.help-keys > div')].map(node => [node.querySelector('dt').textContent, [...node.querySelectorAll('kbd')].map(k => k.textContent)]);
  expect(rows).toContainEqual(['Next', ['Page Down']]);
  expect(rows.find(([label]) => label === 'Black (toggle)')).toBeUndefined();
  expect(rows).toContainEqual(['Search songs and media', ['Ctrl+K']]);
});

test('the footer reopens the setup checklist and Escape closes help', async () => {
  await render();
  await act(async () => buttonNamed('Open the setup checklist').click());
  expect(props.onSetup).toHaveBeenCalled();
  await act(async () => document.querySelector('.help-dialog').dispatchEvent(new browser.KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
  expect(props.onClose).toHaveBeenCalled();
});
