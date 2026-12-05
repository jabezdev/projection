import { useEffect, useRef, useState } from 'react';
import type { EmphasisCue } from '../../../api/models';
import type { Theme } from '../../../api/motion';
import { isTauri } from '../../../api/tauri';
import { load, type Frames } from '../../themes/useThemeFrames';
import { hash } from '../../themes/sample';
import { chosen, envelope, type Envelope, type Phase } from '../../../song/cueEffects';

const PREVIEW_HOLD = 2;
const next: Record<Phase, Phase> = { off: 'in', in: 'hold', hold: 'out', out: 'off' };

export function usePlayer(cue: EmphasisCue | null, theme: Theme | null) {
  const [frames, setFrames] = useState<Frames | null>(null);
  const [phase, setPhase] = useState<Phase>('hold');
  const [t, setT] = useState(0);
  const [playing, setPlaying] = useState(false);
  const [loop, setLoop] = useState(false);
  const template = theme?.motion;
  const key = template && isTauri() ? `${theme!.id}:${hash(JSON.stringify([template, cue?.fields ?? {}]))}` : '';
  const latest = useRef({ template, fields: cue?.fields ?? {} });
  useEffect(() => { latest.current = { template, fields: cue?.fields ?? {} }; });
  useEffect(() => {
    if (!key || !latest.current.template) return;
    let alive = true;
    void load(key, latest.current.template, latest.current.fields).then(f => { if (alive) setFrames(f); }, () => {});
    return () => { alive = false; };
  }, [key]);
  const effects = cue?.effects;
  const lengths: Record<Phase, number> = {
    off: 0.6,
    in: effects?.in ? effects.in.ms / 1000 : template?.durationIn ?? 0.5,
    hold: cue?.autoOutMs ? cue.autoOutMs / 1000 : PREVIEW_HOLD,
    out: effects?.out ? effects.out.ms / 1000 : template?.durationOut ?? 0.5,
  };
  const len = lengths[phase];
  const clock = useRef({ phase, t, lengths, loop });
  useEffect(() => { clock.current = { phase, t, lengths, loop }; });
  useEffect(() => {
    if (!playing) return;
    let frame = 0;
    let last = performance.now();
    const tick = (now: number) => {
      const c = clock.current;
      const time = c.t + (now - last) / 1000;
      last = now;
      if (time < c.lengths[c.phase]) setT(time);
      else if (next[c.phase] === 'off' && !c.loop) { setPlaying(false); setPhase('off'); setT(0); return; }
      else { setPhase(next[c.phase]); setT(0); }
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [playing]);
  const effect = chosen(effects, phase);
  const env: Envelope | null = effect ? envelope(effect, phase, t) : null;
  let index = -1;
  if (frames && phase !== 'off') {
    if (effect || phase === 'hold') index = frames.hold;
    else if (phase === 'in') index = Math.min(frames.hold - 1, Math.floor(t * frames.fps));
    else index = Math.min(frames.frames.length - 1, frames.hold + 1 + Math.floor(t * frames.fps));
  }
  return {
    phase, t, len, lengths, playing, loop, env, image: index >= 0 ? frames!.frames[Math.max(0, index)] : '',
    play: () => { if (phase === 'off') { setPhase('in'); setT(0); } setPlaying(true); },
    pause: () => setPlaying(false),
    reset: () => { setPlaying(false); setPhase('off'); setT(0); },
    jump: (to: Phase) => { setPhase(to); setT(0); },
    toggleLoop: () => setLoop(l => !l),
  };
}
export type Player = ReturnType<typeof usePlayer>;
