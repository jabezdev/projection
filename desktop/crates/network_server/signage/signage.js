(() => {
  const el = id => document.getElementById(id);
  let state = null;
  let slideIndex = 0;
  let nextSwapAt = 0;

  function formatClock(h24) {
    const now = new Date();
    const h = now.getHours();
    const m = String(now.getMinutes()).padStart(2, '0');
    if (h24) return `${String(h).padStart(2, '0')}:${m}`;
    const h12 = h % 12 || 12;
    return `${h12}:${m} ${h >= 12 ? 'PM' : 'AM'}`;
  }

  function renderClock() {
    const clock = el('clock');
    if (!state || !state.show_clock) { clock.hidden = true; return; }
    clock.hidden = false;
    clock.textContent = formatClock(state.clock_24h);
  }

  function render() {
    if (!state) return;
    el('title').textContent = state.title || 'Welcome';
    const tagline = el('tagline');
    tagline.textContent = state.tagline || '';
    tagline.hidden = !state.tagline;

    const logo = el('logo');
    if (state.show_logo && state.logo_available) {
      if (!logo.dataset.loaded) { logo.src = '/api/signage/logo'; logo.dataset.loaded = '1'; }
      logo.hidden = false;
    } else {
      logo.hidden = true;
    }

    const liveStatus = el('live-status');
    if (state.show_live_status && state.service_title) {
      liveStatus.textContent = state.service_title;
      liveStatus.hidden = false;
    } else {
      liveStatus.hidden = true;
    }

    const alertEl = el('alert');
    if (state.show_alerts !== false && state.alert && state.alert.text) {
      alertEl.textContent = state.alert.text;
      alertEl.className = `alert is-${state.alert.severity || 'normal'}`;
      alertEl.hidden = false;
    } else {
      alertEl.hidden = true;
    }

    renderClock();

    const showMirror = state.mirror_live && state.display === 'live' && state.live_text;
    el('mirror-view').hidden = !showMirror;
    el('slide-view').hidden = showMirror;
    if (showMirror) {
      el('mirror-text').textContent = state.live_text;
      const cap = el('mirror-caption');
      cap.textContent = state.live_caption || '';
      cap.hidden = !state.live_caption;
      return;
    }

    const slides = state.slides || [];
    const view = el('slide-view');
    const img = el('slide-image');
    const card = el('slide-card');
    const counter = el('slide-counter');
    if (!slides.length) {
      img.hidden = true;
      view.classList.remove('has-image');
      card.hidden = false;
      el('slide-title').textContent = state.title || 'Welcome';
      el('slide-body').textContent = state.tagline || 'Service begins shortly.';
      counter.hidden = true;
      return;
    }
    if (slideIndex >= slides.length) slideIndex = 0;
    const slide = slides[slideIndex];
    if (slide.has_image) {
      const url = `/api/signage/image/${encodeURIComponent(slide.id)}`;
      if (img.getAttribute('src') !== url) img.setAttribute('src', url);
      img.hidden = false;
      view.classList.add('has-image');
    } else {
      img.hidden = true;
      view.classList.remove('has-image');
    }
    const hasText = Boolean((slide.title && slide.title.trim()) || (slide.body && slide.body.trim()));
    card.hidden = !hasText;
    el('slide-title').textContent = slide.title || '';
    el('slide-body').textContent = slide.body || '';
    if (slides.length > 1) {
      counter.textContent = `${slideIndex + 1} / ${slides.length}`;
      counter.hidden = false;
    } else {
      counter.hidden = true;
    }
  }

  function scheduleNext() {
    if (!state || !state.slides || !state.slides.length) { nextSwapAt = 0; return; }
    const slide = state.slides[slideIndex] || state.slides[0];
    const secs = Math.max(2, Number(slide.duration_secs || state.interval_secs || 8));
    nextSwapAt = Date.now() + secs * 1000;
  }

  async function poll() {
    try {
      const res = await fetch('/api/signage', { cache: 'no-store' });
      if (!res.ok) return;
      const next = await res.json();
      const first = !state;
      state = next;
      if (first) scheduleNext();
      render();
    } catch {
    }
  }

  setInterval(() => {
    renderClock();
    if (state && state.slides && state.slides.length > 1 && nextSwapAt > 0 && Date.now() >= nextSwapAt) {
      if (state.shuffle) {
        const pick = Math.floor(Math.random() * (state.slides.length - 1));
        slideIndex = pick >= slideIndex ? pick + 1 : pick;
      } else {
        slideIndex = (slideIndex + 1) % state.slides.length;
      }
      scheduleNext();
      render();
    }
  }, 500);

  poll();
  setInterval(poll, 3000);
})();
