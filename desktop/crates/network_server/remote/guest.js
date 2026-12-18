'use strict';

const $ = id => document.getElementById(id);
const token = location.pathname.split('/')[2] || '';
const MB = 1024 * 1024;
const kinds = {
  image: { ext: ['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp'], limit: 25 * MB },
  pdf: { ext: ['pdf'], limit: 60 * MB },
  audio: { ext: ['mp3', 'wav', 'm4a', 'aac', 'ogg', 'flac'], limit: 80 * MB },
  video: { ext: ['mp4', 'm4v', 'mov', 'webm', 'mkv'], limit: 300 * MB },
};

function kindOf(name) {
  const ext = name.split('.').pop().toLowerCase();
  return Object.values(kinds).find(kind => kind.ext.includes(ext));
}

function problem(file) {
  const kind = kindOf(file.name);
  if (!kind) return 'PALTO accepts pictures, videos, audio and PDF files.';
  if (file.size > kind.limit) return `That file is too big. The limit is ${kind.limit / MB} MB for this kind of file.`;
  if (!file.size) return 'That file is empty.';
  return '';
}

$('file').addEventListener('change', () => {
  const file = $('file').files[0];
  const trouble = file ? problem(file) : '';
  $('chosen').textContent = file ? `${file.name} (${(file.size / MB).toFixed(1)} MB)` : '';
  $('note').textContent = trouble;
  $('note').className = 'error';
  $('go').disabled = !file || !!trouble;
});

$('send').addEventListener('submit', event => {
  event.preventDefault();
  const file = $('file').files[0];
  if (!file || problem(file)) return;
  const request = new XMLHttpRequest();
  request.open('POST', `/guest/${token}/upload?name=${encodeURIComponent(file.name)}&who=${encodeURIComponent($('name').value)}`);
  request.upload.onprogress = e => { if (e.lengthComputable) $('bar').style.width = `${e.loaded / e.total * 100}%`; };
  request.onload = () => {
    let answer = {};
    try { answer = JSON.parse(request.responseText); } catch {}
    if (request.status === 200) {
      $('note').className = 'ok';
      $('note').textContent = 'Sent. The person running the service will look at it.';
      $('file').value = '';
      $('chosen').textContent = '';
      load(true);
    } else {
      $('note').className = 'error';
      $('note').textContent = answer.error || 'That did not work. Try again.';
      $('go').disabled = false;
    }
    $('meter').hidden = true;
  };
  request.onerror = () => {
    $('note').className = 'error';
    $('note').textContent = 'The connection dropped. Check the Wi-Fi and try again.';
    $('meter').hidden = true;
    $('go').disabled = false;
  };
  $('meter').hidden = false;
  $('bar').style.width = '0';
  $('go').disabled = true;
  request.send(file);
});

async function load(sent) {
  try {
    const response = await fetch(`/guest/${token}/info`);
    const info = await response.json();
    if (!response.ok) throw new Error();
    $('church').textContent = info.church;
    $('who').textContent = `Send your slides or pictures, ${info.label}`;
    $('left').textContent = `${info.left} file${info.left === 1 ? '' : 's'} left on this link.`;
  } catch {
    $('send').hidden = true;
    if (sent) { $('left').textContent = 'That was the last file this link takes.'; return; }
    $('note').className = 'error';
    $('note').textContent = 'This upload link is not open any more. Ask the person who sent it for a new one.';
  }
}
load();
