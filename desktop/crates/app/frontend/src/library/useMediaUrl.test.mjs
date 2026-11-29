import { afterEach, beforeEach, expect, mock, test } from 'bun:test';
import { act, createElement as h, StrictMode } from 'react';
import { Window } from 'happy-dom';

let native = true;
const invoke = mock(async (command, { path }) => command === 'video_thumbnail' ? `${path}.jpg` : path);
mock.module('../api/tauri', () => ({ invoke, isTauri: () => native }));
mock.module('./media', () => ({ mediaSource: path => native ? `asset://localhost/${encodeURIComponent(path)}` : path }));

const browser = new Window({ url: 'http://localhost/' });
for (const name of ['window', 'document', 'HTMLElement', 'Node']) {
  Object.defineProperty(globalThis, name, { configurable: true, writable: true, value: name === 'window' ? browser : name === 'document' ? browser.document : browser[name] });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const fetchImage = mock(async () => new Response(new Blob(['image bytes'], { type: 'image/png' })));
globalThis.fetch = fetchImage;
let serial = 0;
const createUrl = mock(() => `blob:preview-${++serial}`);
const revokeUrl = mock(() => {});
URL.createObjectURL = createUrl;
URL.revokeObjectURL = revokeUrl;

const { createRoot } = await import('react-dom/client');
const { useMediaResource } = await import('./useMediaUrl');
const { useVideoPoster } = await import('./useVideoPoster');
let root, host;

function Preview({ path }) {
  const { url, error } = useMediaResource(path);
  return h('img', { src: url || undefined, 'data-error': error });
}
function Poster({ path }) { return h('img', { src: useVideoPoster(path) || undefined }); }
async function render(element) { await act(async () => { root.render(element); }); }

beforeEach(() => {
  native = true; serial = 0;
  invoke.mockClear(); fetchImage.mockClear(); createUrl.mockClear(); revokeUrl.mockClear();
  host = document.createElement('div'); document.body.append(host); root = createRoot(host);
});
afterEach(async () => { await act(async () => root.unmount()); host.remove(); });

test('desktop image previews fetch the approved file and display a blob URL', async () => {
  await render(h(Preview, { path: '/media/Sunday welcome.png' }));
  expect(invoke).toHaveBeenCalledWith('resolve_media_path', { path: '/media/Sunday welcome.png' });
  expect(fetchImage).toHaveBeenCalledWith('asset://localhost/%2Fmedia%2FSunday%20welcome.png');
  expect(createUrl.mock.calls[0][0].type).toBe('image/png');
  expect(host.querySelector('img').getAttribute('src')).toBe('blob:preview-1');
});

test('rundown and center previews share one URL until the last consumer closes', async () => {
  const first = h(Preview, { key: 'first', path: '/shared.png' });
  await render(h(StrictMode, null, first, h(Preview, { key: 'second', path: '/shared.png' })));
  expect(invoke).toHaveBeenCalledTimes(1);
  expect(fetchImage).toHaveBeenCalledTimes(1);
  expect([...host.querySelectorAll('img')].map(img => img.getAttribute('src'))).toEqual(['blob:preview-1', 'blob:preview-1']);
  await render(h(StrictMode, null, first));
  expect(revokeUrl).not.toHaveBeenCalled();
  await render(null);
  expect(revokeUrl).toHaveBeenCalledWith('blob:preview-1');
});

test('a late image response cannot replace the newly selected image or leak its URL', async () => {
  let finish;
  fetchImage.mockImplementationOnce(() => new Promise(resolve => { finish = resolve; }));
  await render(h(Preview, { path: '/old.png' }));
  await render(h(Preview, { path: '/new.png' }));
  expect(host.querySelector('img').getAttribute('src')).toBe('blob:preview-1');
  await act(async () => { finish(new Response(new Blob(['old'], { type: 'image/png' }))); });
  expect(host.querySelector('img').getAttribute('src')).toBe('blob:preview-1');
  expect(revokeUrl).toHaveBeenCalledWith('blob:preview-2');
});

test('failed asset requests surface an error and can be retried', async () => {
  fetchImage.mockImplementationOnce(async () => new Response('', { status: 404 }));
  await render(h(Preview, { path: '/retry.png' }));
  expect(host.querySelector('img').getAttribute('src')).toBeNull();
  expect(host.querySelector('img').dataset.error).toContain('404');
  expect(createUrl).not.toHaveBeenCalled();
  await render(null);
  await render(h(Preview, { path: '/retry.png' }));
  expect(host.querySelector('img').getAttribute('src')).toBe('blob:preview-1');
});

test('video thumbnails use the extracted still image through the same blob loader', async () => {
  await render(h(Poster, { path: '/countdown.mp4' }));
  expect(invoke).toHaveBeenCalledWith('video_thumbnail', { path: '/countdown.mp4' });
  expect(fetchImage).toHaveBeenCalledWith('asset://localhost/%2Fcountdown.mp4.jpg');
  expect(host.querySelector('img').getAttribute('src')).toBe('blob:preview-1');
});

test('browser previews keep their public image URLs', async () => {
  native = false;
  await render(h(Preview, { path: '/demo/welcome.svg' }));
  expect(host.querySelector('img').getAttribute('src')).toBe('/demo/welcome.svg');
  expect(invoke).not.toHaveBeenCalled();
  expect(fetchImage).not.toHaveBeenCalled();
});
