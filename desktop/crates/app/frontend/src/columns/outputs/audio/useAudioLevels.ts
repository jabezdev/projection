import { useEffect, useState } from 'react';
import { getAudioLevels, type AudioLevels } from '../../../api/audio';
import { isTauri } from '../../../api/tauri';

const IDLE: AudioLevels = { video: 0, music: 0, master: 0 };
const POLL_MS = 100;

export function useAudioLevels(active: boolean): AudioLevels {
  const [levels, setLevels] = useState<AudioLevels>(IDLE);
  useEffect(() => {
    if (!active || !isTauri()) return;
    let cancelled = false;
    const tick = () => {
      void getAudioLevels().then(next => {
        if (!cancelled) setLevels(next);
      }).catch(() => {});
    };
    tick();
    const timer = window.setInterval(tick, POLL_MS);
    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, [active]);
  return active ? levels : IDLE;
}
