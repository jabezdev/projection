'use strict';

const SWIPE_DISTANCE = 60;
let swipeFrom = null;

function presenting() {
  return !$('present').hidden;
}

function openPresent() {
  $('present').hidden = false;
  renderPresent();
  keepAwake();
  document.documentElement.requestFullscreen?.().catch(() => {});
}

function closePresent() {
  $('present').hidden = true;
  if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
}

function renderPresent() {
  if (!presenting()) return;
  $('present-label').textContent = $('now-label').textContent;
  $('present-count').textContent = $('now-count').textContent;
  $('present-text').textContent = $('now-text').textContent;
  $('present-text').classList.toggle('quiet', $('now-text').classList.contains('quiet'));
  $('present-up').textContent = [$('next-label').textContent, $('next-text').textContent].filter(Boolean).join('\n');
  $('present-black').setAttribute('aria-pressed', $('black').getAttribute('aria-pressed'));
}

$('present-open').addEventListener('click', openPresent);
$('present-exit').addEventListener('click', closePresent);
$('present-next').addEventListener('click', () => send('next'));
$('present-back').addEventListener('click', () => send('prev'));
$('present-black').addEventListener('click', () => send('toggle_black'));
$('present').addEventListener('touchstart', event => { swipeFrom = event.touches[0].clientX; }, { passive: true });
$('present').addEventListener('touchend', event => {
  if (swipeFrom === null) return;
  const distance = event.changedTouches[0].clientX - swipeFrom;
  swipeFrom = null;
  if (Math.abs(distance) < SWIPE_DISTANCE) return;
  event.preventDefault();
  send(distance < 0 ? 'next' : 'prev');
});
document.addEventListener('keydown', event => {
  if (presenting() && event.key === 'Escape') closePresent();
  if (presenting() && event.key === 'Enter' && !(event.target instanceof HTMLButtonElement)) { event.preventDefault(); send('next'); }
});
