'use strict';

const PaltoChat = (() => {
  const $ = id => document.getElementById(id);
  const phrases = ['Repeat the chorus', 'Mic issue', 'Slide is wrong', 'Need help', 'Ready'];
  const MB = 1024 * 1024;
  const limits = { image: 25 * MB, pdf: 60 * MB, audio: 80 * MB, video: 300 * MB };
  const extensions = { image: 'png jpg jpeg webp gif bmp', pdf: 'pdf', audio: 'mp3 wav m4a aac ogg flac', video: 'mp4 m4v mov webm mkv' };
  let source = null;
  let messages = [];
  let seenUpTo = 0;
  let visible = false;
  let unreadFrom = 0;

  function kindOf(name) {
    const ext = name.split('.').pop().toLowerCase();
    return Object.keys(extensions).find(kind => extensions[kind].split(' ').includes(ext));
  }

  function tell(text, bad) {
    $('chat-note').textContent = text;
    $('chat-note').classList.toggle('error', !!bad);
  }

  async function post(what, body) {
    const token = encodeURIComponent(localStorage.getItem('palto.token') || '');
    const response = await fetch(`/api/v1/room/${what}?token=${token}`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
    const answer = await response.json().catch(() => ({}));
    if (!response.ok) throw new Error(answer.error || 'That did not work');
  }

  function badge() {
    const waiting = messages.filter(m => m.from_operator && m.id > unreadFrom).length;
    const tab = $('tab-chat');
    tab.dataset.unread = !visible && waiting ? String(waiting) : '';
    if (visible && messages.length) {
      const latest = Math.max(...messages.map(m => m.id));
      unreadFrom = Math.max(unreadFrom, latest);
      if (latest > seenUpTo) { seenUpTo = latest; post('seen', { upto: latest }).catch(() => {}); }
    }
  }

  function render() {
    const list = $('chat-list');
    const atEnd = list.scrollHeight - list.scrollTop - list.clientHeight < 80;
    list.replaceChildren(...messages.map(message => {
      const row = document.createElement('li');
      row.className = message.from_operator ? 'from-operator' : 'from-me';
      const text = document.createElement('p');
      text.textContent = message.text;
      const meta = document.createElement('small');
      const time = new Date(message.at_ms).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
      meta.textContent = message.from_operator ? `Operator, ${time}` : `${time}${message.read ? ', read' : ', sent'}`;
      row.append(text, meta);
      return row;
    }));
    if (atEnd) list.scrollTop = list.scrollHeight;
    badge();
  }

  function start(token) {
    if (source) source.close();
    source = new EventSource(`/api/v1/room/events?token=${encodeURIComponent(token)}`);
    source.onmessage = event => {
      const data = JSON.parse(event.data);
      messages = data.messages;
      $('chat-upload').hidden = !data.can_upload;
      render();
    };
  }

  function setVisible(shown) {
    visible = shown;
    if (shown) requestAnimationFrame(() => { $('chat-list').scrollTop = $('chat-list').scrollHeight; });
    badge();
  }

  async function say(text) {
    try { await post('chat', { text }); tell(''); } catch (e) { tell(e.message, true); }
  }

  $('chat-phrases').replaceChildren(...phrases.map(phrase => {
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = phrase;
    button.addEventListener('click', () => say(phrase));
    return button;
  }));
  $('chat-form').addEventListener('submit', event => {
    event.preventDefault();
    const text = $('chat-text').value.trim();
    if (!text) return;
    $('chat-text').value = '';
    say(text);
  });

  $('chat-file').addEventListener('change', () => {
    const file = $('chat-file').files[0];
    $('chat-file').value = '';
    if (!file) return;
    const kind = kindOf(file.name);
    if (!kind) return tell('PALTO accepts pictures, videos, audio and PDF files.', true);
    if (!file.size || file.size > limits[kind]) return tell(`That file is too big. The limit is ${limits[kind] / MB} MB for this kind of file.`, true);
    const request = new XMLHttpRequest();
    request.open('POST', `/api/v1/room/upload?token=${encodeURIComponent(localStorage.getItem('palto.token') || '')}&name=${encodeURIComponent(file.name)}`);
    request.upload.onprogress = e => { if (e.lengthComputable) tell(`Sending ${file.name}: ${Math.round(e.loaded / e.total * 100)}%`); };
    request.onload = () => {
      let answer = {};
      try { answer = JSON.parse(request.responseText); } catch {}
      tell(request.status === 200 ? `${file.name} was sent. The operator will look at it.` : (answer.error || 'That did not work. Try again.'), request.status !== 200);
    };
    request.onerror = () => tell('The connection dropped. Check the Wi-Fi and try again.', true);
    tell(`Sending ${file.name}…`);
    request.send(file);
  });

  return { start, setVisible };
})();
