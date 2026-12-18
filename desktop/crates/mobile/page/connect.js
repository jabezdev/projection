'use strict';

const LAST = 'palto.remote.last';
const $ = id => document.getElementById(id);
const invoke = (command, args) => window.__TAURI__.core.invoke(command, args);
const storage = {
  get(key) { try { return localStorage.getItem(key); } catch { return null; } },
  set(key, value) { try { localStorage.setItem(key, value); } catch {} },
};

function status(text, error = false) {
  $('status').textContent = text;
  $('status').classList.toggle('error', error);
}

function open(found) {
  storage.set(LAST, found.address);
  status(`Opening ${found.name}…`);
  location.href = found.url;
}

function list(found) {
  $('found').replaceChildren(...found.map(item => {
    const button = document.createElement('button');
    button.type = 'button';
    const name = document.createElement('span');
    name.textContent = item.name;
    const address = document.createElement('small');
    address.textContent = item.address;
    button.append(name, address);
    button.addEventListener('click', () => open(item));
    const row = document.createElement('li');
    row.append(button);
    return row;
  }));
}

async function search() {
  $('again').disabled = true;
  status('Looking for PALTO on this Wi-Fi network…');
  list([]);
  try {
    const found = await invoke('find_palto');
    list(found);
    status(found.length ? 'Choose the PALTO computer:' : 'No PALTO computer answered. Type its address below.', !found.length);
  } catch (error) {
    status(String(error), true);
  }
  $('again').disabled = false;
}

async function connect(text) {
  try {
    open(await invoke('check_palto', { text }));
  } catch (error) {
    status(String(error), true);
  }
}

$('again').addEventListener('click', () => void search());
$('manual').addEventListener('submit', event => { event.preventDefault(); void connect($('address').value); });

const fresh = performance.getEntriesByType('navigation')[0]?.type !== 'back_forward';
const last = storage.get(LAST);
if (last) $('address').value = last;
void (async () => {
  if (last && fresh) {
    status(`Opening ${last}…`);
    try { return open(await invoke('check_palto', { text: last })); } catch {}
  }
  await search();
})();
