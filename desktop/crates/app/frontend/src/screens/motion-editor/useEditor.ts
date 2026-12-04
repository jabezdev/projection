import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { Keyframe, MotionTemplate, Region } from '../../api/motion';
import { noSelection, type EditorSelection } from './selection';
import { resolveRegion, regionStart, totalLength } from './model';

type History = { template: MotionTemplate; past: MotionTemplate[]; future: MotionTemplate[] };

export function useEditor(initial: MotionTemplate) {
  const [hist, setHist] = useState<History>({ template: initial, past: [], future: [] });
  const [selection, setSelection] = useState<EditorSelection>(noSelection);
  const [multi, setMulti] = useState<string[]>([]);
  const [stored, setStored] = useState<Region>('in');
  const [time, setTime] = useState(0);
  const [playing, setPlaying] = useState(false);
  const [loop, setLoop] = useState(true);
  const [fields, setFields] = useState<Record<string, string>>(() => Object.fromEntries((initial.fields ?? []).map(f => [f.key, f.default ?? f.label])));
  const [clipboard, setClipboard] = useState<Keyframe<unknown>[]>([]);
  const [saved, setSaved] = useState(() => JSON.stringify(initial));
  const template = hist.template;

  const set = useCallback((next: MotionTemplate, record = true) => {
    setHist(h => (record ? { template: next, past: [...h.past, h.template], future: [] } : { ...h, template: next }));
  }, []);
  const begin = useCallback(() => setHist(h => ({ ...h, past: [...h.past, h.template], future: [] })), []);
  const undo = useCallback(() => setHist(h => (h.past.length ? { template: h.past[h.past.length - 1], past: h.past.slice(0, -1), future: [h.template, ...h.future] } : h)), []);
  const redo = useCallback(() => setHist(h => (h.future.length ? { template: h.future[0], past: [...h.past, h.template], future: h.future.slice(1) } : h)), []);
  const markSaved = useCallback((t: MotionTemplate) => setSaved(JSON.stringify(t)), []);

  const length = totalLength(template);
  const region = resolveRegion(template, time, stored);
  const templateRef = useRef(template);
  useEffect(() => { templateRef.current = template; });
  const setRegion = useCallback((r: Region) => { setStored(r); setTime(regionStart(templateRef.current, r)); setPlaying(false); }, []);
  const seek = (t: number) => {
    const clamped = Math.max(0, Math.min(length, t));
    setStored(resolveRegion(template, clamped, region));
    setTime(clamped);
  };

  const lengthRef = useRef(length);
  useEffect(() => { lengthRef.current = length; });
  const loopRef = useRef(loop);
  useEffect(() => { loopRef.current = loop; });
  useEffect(() => {
    if (!playing) return;
    let raf = 0;
    let last = performance.now();
    const tick = (now: number) => {
      const dt = (now - last) / 1000;
      last = now;
      setTime(cur => {
        const next = cur + dt;
        if (next < lengthRef.current) return next;
        if (loopRef.current) return 0;
        setPlaying(false);
        return lengthRef.current;
      });
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [playing]);

  const dirty = useMemo(() => JSON.stringify(template) !== saved, [template, saved]);

  return {
    template, set, begin, undo, redo, canUndo: hist.past.length > 0, canRedo: hist.future.length > 0, dirty, markSaved,
    selection, setSelection, multi, setMulti, region, setRegion, length, time, setTime: seek,
    playing, setPlaying, loop, setLoop, fields, setFields, clipboard, setClipboard,
  };
}

export type Editor = ReturnType<typeof useEditor>;
