import { afterEach, beforeEach, expect, mock, test } from 'bun:test';
import { createElement as h, act } from 'react';
import { installDom, setValue, buttonNamed } from '../../../ui/testDom.mjs';

const main = { id: 'default', name: 'Main', current: true, is_default: true };
const youth = { id: 'youth', name: 'Youth', current: false, is_default: false };
let list;
const invoke = mock(async (command, args) => {
  if (command === 'list_profiles') return list;
  if (command === 'create_profile') { list = { ...list, profiles: [...list.profiles, { id: 'kids', name: args.name, current: false, is_default: false }] }; return list; }
  if (command === 'delete_profile') { list = { ...list, profiles: list.profiles.filter(p => p.id !== args.id) }; return list; }
  return undefined;
});
mock.module('../../../api/tauri', () => ({ invoke, isTauri: () => true, listen: async () => () => {} }));
const browser = installDom();
const { createRoot } = await import('react-dom/client');
const { default: ProfilesSettings } = await import('./ProfilesSettings');
let root, onError;

beforeEach(async () => {
  browser.document.body.innerHTML = '';
  list = { current: 'default', profiles: [main, youth] };
  invoke.mockClear();
  onError = mock();
  root = createRoot(document.body.appendChild(document.createElement('div')));
  await act(async () => root.render(h(ProfilesSettings, { onError })));
});
afterEach(async () => { await act(async () => root.unmount()); });

test('lists the profiles, marks the one in use and offers actions only where they are allowed', () => {
  const rows = [...document.querySelectorAll('.profile-list li')];
  expect(rows.map(row => row.querySelector('strong').textContent)).toEqual(['Main', 'Youth']);
  expect(rows[0].textContent).toContain('In use');
  expect([...rows[0].querySelectorAll('button')]).toHaveLength(0);
  expect([...rows[1].querySelectorAll('button')].map(b => b.textContent)).toEqual(['Switch', 'Rename', 'Delete']);
});

test('creates a profile from the typed name', async () => {
  const field = document.querySelector('input[placeholder="Youth room"]');
  expect(buttonNamed('Create profile').disabled).toBe(true);
  await act(async () => setValue(browser, field, 'Kids'));
  await act(async () => buttonNamed('Create profile').click());
  expect(invoke).toHaveBeenCalledWith('create_profile', { name: 'Kids' });
  expect([...document.querySelectorAll('.profile-list strong')].map(n => n.textContent)).toEqual(['Main', 'Youth', 'Kids']);
});

test('switching and deleting ask first, and nothing happens when declined', async () => {
  await act(async () => buttonNamed('Switch').click());
  expect(document.querySelector('[role=alertdialog]').textContent).toContain('PALTO restarts');
  await act(async () => buttonNamed('Cancel').click());
  expect(invoke).not.toHaveBeenCalledWith('switch_profile', expect.anything());
  await act(async () => buttonNamed('Delete').click());
  await act(async () => buttonNamed('Delete profile').click());
  expect(invoke).toHaveBeenCalledWith('delete_profile', { id: 'youth' });
  expect([...document.querySelectorAll('.profile-list strong')].map(n => n.textContent)).toEqual(['Main']);
});

test('a refusal from the app is reported, not swallowed', async () => {
  invoke.mockImplementationOnce(async () => { throw 'A profile called Kids already exists. Choose another name.'; });
  await act(async () => setValue(browser, document.querySelector('input[placeholder="Youth room"]'), 'Kids'));
  await act(async () => buttonNamed('Create profile').click());
  expect(onError).toHaveBeenCalledWith('A profile called Kids already exists. Choose another name.');
});
