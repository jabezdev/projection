const KEY = 'palto.room.chime';

export function chimeOn(): boolean {
  try { return localStorage.getItem(KEY) !== 'off'; } catch { return true; }
}

export function setChime(on: boolean) {
  try { localStorage.setItem(KEY, on ? 'on' : 'off'); } catch { return; }
}

export function chime() {
  if (!chimeOn()) return;
  try {
    const audio = new AudioContext();
    const tone = audio.createOscillator();
    const level = audio.createGain();
    tone.frequency.value = 880;
    level.gain.setValueAtTime(0.0001, audio.currentTime);
    level.gain.exponentialRampToValueAtTime(0.18, audio.currentTime + 0.02);
    level.gain.exponentialRampToValueAtTime(0.0001, audio.currentTime + 0.35);
    tone.connect(level).connect(audio.destination);
    tone.start();
    tone.stop(audio.currentTime + 0.4);
    tone.onended = () => void audio.close();
  } catch { return; }
}
