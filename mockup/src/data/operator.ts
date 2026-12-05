import { useEffect, useState } from 'react';
import { itemById, steps, type Item, type Slide } from './service';

export type Display = 'live' | 'logo' | 'black';
export type Layer = 'words' | 'background' | 'audio' | 'messages' | 'graphics';
export const layers: [Layer, string, string][] = [['words', 'Words', 'F2'], ['background', 'Background', 'F3'], ['audio', 'Audio', 'F4'], ['messages', 'Messages', 'F5'], ['graphics', 'Graphics', 'F6']];
type Cue = { itemId: string; index: number };

const noLayers = (): Record<Layer, boolean> => ({ words: false, background: false, audio: false, messages: false, graphics: false });
const position = (cue: Cue | null) => cue ? steps.findIndex(s => s.item.id === cue.itemId && s.index === cue.index) : -1;

export function useOperator(start: Cue | null = { itemId: 'morning', index: 2 }) {
  const [onAir, setOnAir] = useState<Cue | null>(start);
  const [waiting, setWaiting] = useState<Cue | null>(null);
  const [display, setDisplayMode] = useState<Display>('live');
  const [cleared, setCleared] = useState(noLayers);
  const [lastCleared, setLastCleared] = useState<Record<Layer, boolean> | null>(null);
  const [frozen, setFrozen] = useState(false);
  const [screens, setScreens] = useState({ projection: true, confidence: true });
  const [playing, setPlaying] = useState(false);
  const [volume, setVolume] = useState(80);
  const [music, setMusic] = useState({ playing: true, volume: 70, muted: false, master: 90 });
  const [graphic, setGraphic] = useState<string | null>(null);
  const [timer, setTimer] = useState<{ total: number; left: number; running: boolean } | null>({ total: 300, left: 247, running: true });
  const [message, setMessage] = useState({ text: 'Wrap up in 2 minutes', shown: false });

  useEffect(() => {
    if (!timer?.running) return;
    const tick = window.setInterval(() => setTimer(t => t && { ...t, left: t.left - 1 }), 1000);
    return () => window.clearInterval(tick);
  }, [timer?.running]);

  const current = frozen ? waiting ?? onAir : onAir;
  const at = position(current);
  const cue = (itemId: string, index = 0) => { if (frozen) setWaiting({ itemId, index }); else setOnAir({ itemId, index }); setCleared(c => ({ ...c, words: false })); };
  const go = (to: number) => { const s = steps[Math.max(0, Math.min(steps.length - 1, to))]; cue(s.item.id, s.index); };
  const itemStart = (dir: 1 | -1) => { for (let i = at + dir; i >= 0 && i < steps.length; i += dir) if (steps[i].item.id !== steps[at]?.item.id && steps[i].index === 0) return go(i); };
  const nextStep = at >= 0 ? steps[at + 1] : steps[0];
  const slideOf = (c: Cue | null): Slide | null => c ? itemById(c.itemId).slides[c.index] : null;
  const itemOf = (c: Cue | null): Item | null => c ? itemById(c.itemId) : null;

  return {
    onAir, waiting, frozen, display, cleared, screens, playing, volume, music, graphic, timer, message,
    canRestore: lastCleared !== null,
    onAirItem: itemOf(onAir), onAirSlide: slideOf(onAir),
    next: nextStep ? { itemId: nextStep.item.id, index: nextStep.index } : null,
    nextItem: nextStep?.item ?? null, nextSlide: nextStep?.slide ?? null,
    isOnAir: (itemId: string, index?: number) => onAir?.itemId === itemId && (index === undefined || onAir.index === index),
    isNext: (itemId: string, index: number) => nextStep?.item.id === itemId && nextStep.index === index,
    isWaiting: (itemId: string, index: number) => waiting?.itemId === itemId && waiting.index === index,
    cue, goNext: () => go(at + 1), goPrev: () => go(at - 1), nextItemCue: () => itemStart(1), prevItemCue: () => itemStart(-1),
    setDisplay: (mode: Display) => setDisplayMode(d => d === mode ? 'live' : mode),
    toggleLayer: (layer: Layer) => setCleared(c => ({ ...c, [layer]: !c[layer] })),
    clearAll: () => { setLastCleared(cleared); setCleared({ words: true, background: true, audio: true, graphics: true, messages: cleared.messages }); },
    restore: () => { if (lastCleared) { setCleared(lastCleared); setLastCleared(null); } },
    toggleFreeze: () => { if (frozen && waiting) setOnAir(waiting); setWaiting(null); setFrozen(!frozen); },
    toggleScreen: (name: 'projection' | 'confidence') => setScreens(s => ({ ...s, [name]: !s[name] })),
    togglePlay: () => setPlaying(p => !p), setVolume,
    toggleMusic: () => setMusic(m => ({ ...m, playing: !m.playing })),
    muteMusic: () => setMusic(m => ({ ...m, muted: !m.muted })),
    toggleGraphic: (id: string) => setGraphic(g => g === id ? null : id),
    startTimer: (minutes: number) => setTimer({ total: minutes * 60, left: minutes * 60, running: true }),
    pauseTimer: () => setTimer(t => t && { ...t, running: !t.running }),
    adjustTimer: (minutes: number) => setTimer(t => t && { ...t, left: t.left + minutes * 60 }),
    clearTimer: () => setTimer(null),
    setMessageText: (text: string) => setMessage(m => ({ ...m, text })),
    toggleMessage: () => setMessage(m => ({ ...m, shown: !m.shown })),
  };
}

export type Operator = ReturnType<typeof useOperator>;
export const clock = (s: number) => `${s < 0 ? '−' : ''}${Math.floor(Math.abs(s) / 60)}:${String(Math.abs(s) % 60).padStart(2, '0')}`;
