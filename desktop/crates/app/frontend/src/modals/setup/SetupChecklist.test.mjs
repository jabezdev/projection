import { afterEach, beforeEach, expect, mock, test } from 'bun:test';
import { createElement as h, act } from 'react';
import { installDom, buttonNamed } from '../../ui/testDom.mjs';

let displays;
mock.module('../../api/tauri', () => ({
  invoke: mock(async command => command === 'get_output_displays' ? displays : command === 'get_remote_status' ? { lan_enabled: false } : undefined),
  isTauri: () => true, listen: async () => () => {},
}));
const browser = installDom();
const { createRoot } = await import('react-dom/client');
const { default: SetupChecklist } = await import('./SetupChecklist');
const { defaultOutputConfig } = await import('../../output/outputState');
let root, props;

beforeEach(async () => {
  browser.document.body.innerHTML = '';
  displays = { monitors: [{}, {}], shown: false, outputs: { projection: { monitor: 1 } } };
  props = { config: defaultOutputConfig, onTarget: mock(), onFinish: mock(), onClose: mock() };
  root = createRoot(document.body.appendChild(document.createElement('div')));
  await act(async () => root.render(h(SetupChecklist, props)));
});
afterEach(async () => { await act(async () => root.unmount()); });

const checks = () => [...document.querySelectorAll('.setup-checklist input[type=checkbox]')].map(box => box.checked);

test('steps tick themselves from the displays PALTO sees', () => {
  expect(checks()).toEqual([true, false, false, false, false]);
  expect(document.querySelector('[role=status]').textContent).toBe('1 of 4 done');
});

test('a step can be ticked by hand, but a self-ticked one cannot be unticked', async () => {
  const boxes = [...document.querySelectorAll('.setup-checklist input[type=checkbox]')];
  expect(boxes[0].disabled).toBe(true);
  await act(async () => boxes[3].click());
  expect(checks()[3]).toBe(true);
  expect(document.querySelector('[role=status]').textContent).toBe('2 of 4 done');
});

test('the buttons open the right settings tab, and Finish tells the app to stop showing it', async () => {
  await act(async () => buttonNamed('Open Projection settings').click());
  expect(props.onTarget).toHaveBeenCalledWith({ kind: 'settings', tab: 'projection' });
  expect(checks()[2]).toBe(true);
  await act(async () => buttonNamed('Done, do not show again').click());
  expect(props.onFinish).toHaveBeenCalled();
  await act(async () => buttonNamed('Finish later').click());
  expect(props.onClose).toHaveBeenCalled();
});
