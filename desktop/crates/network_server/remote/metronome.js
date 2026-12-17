'use strict';

const Metronome = (() => {
  let context = null;
  let timer = null;
  let nextAt = 0;
  let beat = 0;
  let config = { bpm: 72, beats: 4, sound: true, onBeat: () => {} };

  function click(at, accent) {
    const oscillator = context.createOscillator();
    const gain = context.createGain();
    oscillator.frequency.value = accent ? 1568 : 1046;
    gain.gain.setValueAtTime(0.0001, at);
    gain.gain.exponentialRampToValueAtTime(0.5, at + 0.002);
    gain.gain.exponentialRampToValueAtTime(0.0001, at + 0.05);
    oscillator.connect(gain).connect(context.destination);
    oscillator.start(at);
    oscillator.stop(at + 0.06);
  }

  function schedule() {
    while (nextAt < context.currentTime + 0.12) {
      const accent = beat === 0;
      if (config.sound) click(nextAt, accent);
      setTimeout(() => config.onBeat(accent), Math.max(0, (nextAt - context.currentTime) * 1000));
      beat = (beat + 1) % config.beats;
      nextAt += 60 / config.bpm;
    }
  }

  return {
    get running() { return timer !== null; },
    start(next) {
      Metronome.stop();
      config = next;
      context = context || new (window.AudioContext || window.webkitAudioContext)();
      context.resume();
      beat = 0;
      nextAt = context.currentTime + 0.05;
      timer = setInterval(schedule, 25);
    },
    update(next) {
      config = next;
      if (beat >= config.beats) beat = 0;
    },
    stop() {
      if (timer !== null) clearInterval(timer);
      timer = null;
    },
  };
})();

function meterBeats(meter) {
  const match = /^(\d+)\/(\d+)$/.exec(meter || '4/4');
  if (!match) return 4;
  const count = Number(match[1]);
  return Number(match[2]) === 8 && count % 3 === 0 ? count / 3 : Math.max(1, Math.min(count, 16));
}
