'use strict';

const $ = id => document.getElementById(id);
const key = location.pathname.split('/')[2] || '';
const storage = {
  get(name) { try { return localStorage.getItem(name); } catch { return null; } },
  set(name, value) { try { localStorage.setItem(name, value); } catch {} },
};
const fresh = () => (crypto.randomUUID ? crypto.randomUUID().replace(/-/g, '') : Math.random().toString(16).slice(2).padEnd(20, '0'));
const client = storage.get('palto.client') || (() => { const id = fresh(); storage.set('palto.client', id); return id; })();
let size = Number(storage.get('palto.size')) || 1.7;
let theme = storage.get('palto.theme') || (matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark');

function applyLook() {
  document.documentElement.style.setProperty('--size', `${size}rem`);
  document.documentElement.dataset.theme = theme;
  $('theme').textContent = theme === 'dark' ? 'Light' : 'Dark';
  storage.set('palto.size', String(size));
  storage.set('palto.theme', theme);
}
$('smaller').addEventListener('click', () => { size = Math.max(1, size - 0.2); applyLook(); });
$('bigger').addEventListener('click', () => { size = Math.min(4, size + 0.2); applyLook(); });
$('theme').addEventListener('click', () => { theme = theme === 'dark' ? 'light' : 'dark'; applyLook(); });
applyLook();

async function post(what, body) {
  const response = await fetch(`/room/${key}/${what}`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ client, ...body }) });
  const answer = await response.json().catch(() => ({}));
  if (!response.ok) throw new Error(answer.error || 'That did not work');
}

function words(live, church) {
  $('church').textContent = church || 'Service';
  document.title = live.service || church || 'Service words';
  const quiet = live.hidden || !live.text.trim();
  $('title').textContent = quiet ? live.service : live.title;
  $('text').textContent = quiet ? 'Waiting for the next words' : live.text;
  $('text').classList.toggle('quiet', quiet);
  $('parallel').textContent = quiet ? '' : live.parallel;
}

function button(text, props = {}) {
  const node = document.createElement('button');
  node.textContent = text;
  for (const [name, value] of Object.entries(props)) node.setAttribute(name, value);
  return node;
}

function renderPoll(poll) {
  $('poll').hidden = !poll;
  if (!poll) return;
  $('poll-question').textContent = poll.question;
  const best = poll.counts ? Math.max(1, ...poll.counts) : 1;
  $('poll-options').replaceChildren(...poll.options.map((option, index) => {
    const row = button('', { class: 'option', 'aria-pressed': String(poll.mine === index) });
    const bar = document.createElement('i');
    bar.style.width = poll.counts ? `${poll.counts[index] / best * 100}%` : '0';
    const label = document.createElement('span');
    label.textContent = option;
    row.append(bar, label);
    if (poll.counts) { const count = document.createElement('span'); count.textContent = poll.counts[index]; row.append(count); }
    row.disabled = !poll.open;
    row.addEventListener('click', () => post('vote', { poll: poll.id, choice: index }).catch(e => { $('poll-note').textContent = e.message; }));
    return row;
  }));
  $('poll-note').textContent = !poll.open ? `Voting is closed. ${poll.total} vote${poll.total === 1 ? '' : 's'}.` : poll.mine === undefined || poll.mine === null ? 'Tap an answer to vote.' : 'Thank you. You can change your answer until voting closes.';
}

function renderQuestions(audience) {
  $('qa').hidden = !audience.qa_open && !audience.questions.length;
  $('ask').hidden = !audience.qa_open;
  if (!audience.qa_open && !audience.questions.length) return;
  $('questions').replaceChildren(...audience.questions.map(question => {
    const item = document.createElement('li');
    const text = document.createElement('p');
    text.textContent = question.text;
    const who = document.createElement('small');
    who.textContent = question.status === 'pending' ? 'Waiting for the operator to approve it' : question.name;
    text.append(who);
    item.append(text);
    if (question.status === 'approved') {
      const vote = button(`▲ ${question.votes}`, { class: 'vote', 'aria-pressed': String(question.mine), 'aria-label': 'I want this asked too' });
      vote.addEventListener('click', () => post('upvote', { question: question.id }).catch(() => {}));
      item.append(vote);
    }
    return item;
  }));
}

$('ask').addEventListener('submit', async event => {
  event.preventDefault();
  $('ask-note').textContent = '';
  try {
    await post('ask', { name: $('ask-name').value, text: $('ask-text').value });
    $('ask-text').value = '';
    $('ask-note').textContent = 'Sent. The operator will look at it.';
  } catch (e) { $('ask-note').textContent = e.message; }
});

function listen() {
  const source = new EventSource(`/room/${key}/events?client=${client}`);
  source.onmessage = message => {
    const data = JSON.parse(message.data);
    words(data.live, data.church);
    renderPoll(data.audience.poll);
    renderQuestions(data.audience);
  };
  source.onerror = () => {
    if (source.readyState === EventSource.CLOSED) $('text').textContent = 'This link is not open. Scan the code in church again.';
    else $('text').textContent = 'Reconnecting…';
    $('text').classList.add('quiet');
  };
}

async function keepAwake() { try { await navigator.wakeLock?.request('screen'); } catch {} }
document.addEventListener('visibilitychange', () => { if (document.visibilityState === 'visible') keepAwake(); });
keepAwake();
listen();
