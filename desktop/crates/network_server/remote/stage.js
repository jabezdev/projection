(() => {
  const WARN_MS = 120000;
  const $ = id => document.getElementById(id);
  const stage = $('stage'), views = $('views');
  const params = new URLSearchParams(location.search);
  const saved = () => { try { return localStorage.getItem('palto-stage-view'); } catch { return null; } };
  let view = ['words', 'speaker', 'clock'].find(v => v === (params.get('view') || saved())) || 'words';
  let feed = null, offset = 0, retry = 1000, ticker = 0;

  const remaining = (timer, now) => {
    const elapsed = timer.running_since_ms == null ? 0 : Math.max(0, now - timer.running_since_ms);
    return timer.kind === 'up' ? timer.remaining_ms + elapsed : timer.remaining_ms - elapsed;
  };
  const format = ms => {
    const seconds = Math.ceil(Math.abs(ms) / 1000);
    const h = Math.floor(seconds / 3600), m = Math.floor(seconds / 60) % 60, s = seconds % 60;
    const body = h ? `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}` : `${m}:${String(s).padStart(2, '0')}`;
    return ms < 0 ? `+${body}` : body;
  };
  const fit = (box, text) => {
    box.style.fontSize = '';
    if (!text) return;
    let size = Math.min(innerWidth, innerHeight) * 0.18;
    const holder = box.parentElement;
    for (let i = 0; i < 12; i += 1) {
      box.style.fontSize = `${size}px`;
      if (box.scrollHeight <= holder.clientHeight && box.scrollWidth <= holder.clientWidth) return;
      size *= 0.85;
    }
  };
  const tick = () => {
    const now = Date.now() + offset;
    $('clock').textContent = new Date().toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', hour12: false });
    const timer = $('timer');
    if (!feed || !feed.timer) { timer.textContent = ''; timer.className = ''; return; }
    const left = remaining(feed.timer, now);
    timer.textContent = format(left);
    timer.className = feed.timer.kind === 'up' ? '' : left <= 0 ? 'is-over' : left <= WARN_MS ? 'is-warn' : '';
  };
  const draw = () => {
    if (!feed) return;
    stage.dataset.view = view;
    stage.classList.toggle('is-blank', feed.blank);
    $('title').textContent = [feed.title, feed.section].filter(Boolean).join(': ');
    $('text').textContent = feed.text;
    $('next-text').textContent = feed.next;
    $('notes-text').textContent = feed.notes;
    $('next').hidden = !feed.next;
    $('notes').hidden = !feed.notes;
    $('message').hidden = !feed.message;
    $('message').textContent = feed.message;
    if (view !== 'clock') fit($('text'), feed.text);
    tick();
    const running = feed.timer && feed.timer.running_since_ms != null;
    clearInterval(ticker);
    ticker = setInterval(tick, running ? 250 : 1000);
  };
  const choose = next => {
    view = next;
    try { localStorage.setItem('palto-stage-view', next); } catch {}
    for (const b of views.querySelectorAll('[data-view]')) b.setAttribute('aria-pressed', String(b.dataset.view === view));
    draw();
  };
  const connect = () => {
    const socket = new WebSocket(`${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}/stage/v1`);
    socket.onopen = () => { retry = 1000; $('state').textContent = ''; };
    socket.onmessage = event => {
      const next = JSON.parse(event.data);
      offset = next.now_ms - Date.now();
      feed = next;
      draw();
    };
    socket.onclose = () => {
      $('state').textContent = 'Reconnecting…';
      setTimeout(connect, retry);
      retry = Math.min(retry * 2, 10000);
    };
    socket.onerror = () => socket.close();
  };
  document.body.addEventListener('click', event => {
    const target = event.target;
    if (target instanceof HTMLElement && target.closest('#views')) {
      if (target.id === 'full') { (document.fullscreenElement ? document.exitFullscreen() : document.documentElement.requestFullscreen()).catch(() => {}); }
      else if (target.dataset.view) choose(target.dataset.view);
      return;
    }
    views.hidden = !views.hidden;
  });
  addEventListener('resize', draw);
  if (navigator.wakeLock) navigator.wakeLock.request('screen').catch(() => {});
  choose(view);
  tick();
  connect();
})();
