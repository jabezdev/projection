import { useEffect, useRef, useState } from 'react';
import { closeMusic, sendMedia, type PlaybackState } from '../../../api/playback';
import type { FadeSettings } from './useFadeSettings';

const STEP_MS = 100;

export function useFadeOut(onError: (message: string) => void) {
  const [fading, setFading] = useState(false);
  const timer = useRef<number | undefined>(undefined);
  useEffect(() => () => window.clearInterval(timer.current), []);
  const fadeOut = (playback: PlaybackState, { ms, then }: FadeSettings) => {
    if (fading) return;
    const from = playback.volume, id = playback.session_id;
    const steps = Math.max(1, Math.round(ms / STEP_MS));
    let step = 0;
    setFading(true);
    window.clearInterval(timer.current);
    const fail = (e: unknown) => { window.clearInterval(timer.current); setFading(false); onError(String(e)); };
    const finish = () => then === 'stop'
      ? closeMusic()
      : sendMedia(id, { type: 'pause' }).then(() => sendMedia(id, { type: 'set_volume', payload: { volume: from } }));
    timer.current = window.setInterval(() => {
      step++;
      void sendMedia(id, { type: 'set_volume', payload: { volume: Math.round(from * (1 - step / steps)) } }).catch(fail);
      if (step < steps) return;
      window.clearInterval(timer.current);
      void finish().catch(fail).finally(() => setFading(false));
    }, ms / steps);
  };
  return { fading, fadeOut };
}
