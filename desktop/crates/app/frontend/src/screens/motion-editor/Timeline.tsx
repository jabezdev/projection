import { useEffect, useRef, useState } from 'react';
import { Icon } from '../../ui/Icons';
import type { Region } from '../../api/motion';
import { REGIONS, REGION_LABEL, regionEnd, regionStart } from './model';
import { copyKeys, deleteKeys, parseKey, pasteKeys, sortKeys } from './keyframes';
import TimelineRows from './TimelineRows';
import type { Editor } from './useEditor';

export default function Timeline({ ed }: { ed: Editor }) {
  const { template, region, length } = ed;
  const [pps, setPps] = useState(120);
  const [open, setOpen] = useState<Set<string>>(new Set());
  const trackRef = useRef<HTMLDivElement>(null);
  const width = Math.max(length * pps, 1);

  const timeAt = (clientX: number) => {
    const r = trackRef.current!.getBoundingClientRect();
    return Math.round(((clientX - r.left) / pps) * template.fps) / template.fps;
  };
  function scrub(e: React.PointerEvent) {
    e.currentTarget.setPointerCapture(e.pointerId);
    ed.setTime(timeAt(e.clientX));
    ed.setPlaying(false);
  }
  function dragEnd(e: React.PointerEvent, r: Region) {
    const move = (ev: PointerEvent) => {
      const t = Math.round(timeAt(ev.clientX) * 20) / 20;
      const from = regionStart(template, r);
      const len = Math.max(0.1, t - from);
      if (r === 'in') ed.set({ ...template, durationIn: len }, false);
      if (r === 'out') ed.set({ ...template, durationOut: len }, false);
      if (r === 'update') ed.set({ ...template, durationUpdate: len }, false);
    };
    const up = () => { window.removeEventListener('pointermove', move); window.removeEventListener('pointerup', up); };
    e.stopPropagation();
    ed.begin();
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }

  useEffect(() => {
    function key(e: KeyboardEvent) {
      const tag = (e.target as HTMLElement).tagName;
      if (tag === 'INPUT' || tag === 'SELECT' || tag === 'TEXTAREA') return;
      const refs = ed.multi.map(parseKey);
      if ((e.key === 'Delete' || e.key === 'Backspace') && refs.length) {
        ed.set(deleteKeys(template, refs));
        ed.setMulti([]);
        ed.setSelection({ ...ed.selection, keyframeIndex: null });
      } else if ((e.ctrlKey || e.metaKey) && e.key === 'c' && refs.length) {
        ed.setClipboard(copyKeys(template, refs));
      } else if ((e.ctrlKey || e.metaKey) && e.key === 'v' && ed.clipboard.length && ed.selection.layerId && ed.selection.propPath) {
        ed.set(sortKeys(pasteKeys(template, ed.selection.layerId, ed.selection.propPath, ed.time, ed.clipboard)));
      } else if (e.key === ' ') {
        e.preventDefault();
        ed.setPlaying(!ed.playing);
      } else if ((e.ctrlKey || e.metaKey) && e.key === 'z') {
        e.preventDefault();
        if (e.shiftKey) ed.redo(); else ed.undo();
      }
    }
    window.addEventListener('keydown', key);
    return () => window.removeEventListener('keydown', key);
  });

  const ticks: number[] = [];
  const step = pps >= 200 ? 0.25 : pps >= 80 ? 0.5 : 1;
  for (let t = 0; t <= length + 1e-6; t += step) ticks.push(t);
  const bounds: Region[] = ['in', 'out', 'update'];

  return (
    <section className="me-timeline">
      <div className="me-tl-bar">
        <button className="me-btn" onClick={() => ed.setPlaying(!ed.playing)}><Icon name={ed.playing ? 'pause' : 'play'}/></button>
        <button className={`me-btn${ed.loop ? ' on' : ''}`} onClick={() => ed.setLoop(!ed.loop)}>Loop</button>
        <div className="me-regions">
          {REGIONS.map(r => <button key={r} className={`me-btn${r === region ? ' on' : ''}`} onClick={() => ed.setRegion(r)}>{REGION_LABEL[r]}</button>)}
        </div>
        <span className="me-time">{ed.time.toFixed(2)}s / {length.toFixed(2)}s</span>
        <span className="me-spacer"/>
        <input type="range" min={40} max={400} value={pps} onChange={e => setPps(Number(e.target.value))} aria-label="Zoom"/>
      </div>
      <div className="me-tl-scroll">
        <div className="me-tl-inner" style={{ width: width + 220 }}>
          <div className="me-row me-ruler-row">
            <div className="me-label"/>
            <div className="me-track me-ruler" ref={trackRef} style={{ width }} onPointerDown={scrub} onPointerMove={e => e.buttons && ed.setTime(timeAt(e.clientX))}>
              {ticks.map(t => <span key={t} className="me-tick" style={{ left: t * pps }}>{t.toFixed(t % 1 ? 2 : 0)}</span>)}
              {bounds.map(r => <div key={r} className="me-marker" style={{ left: regionEnd(template, r) * pps - 1 }} onPointerDown={e => dragEnd(e, r)} title={`Drag to change ${REGION_LABEL[r]} duration`}/>)}
            </div>
          </div>
          <TimelineRows ed={ed} pps={pps} width={width} open={open} setOpen={setOpen}/>
          <div className="me-playhead" style={{ left: 220 + ed.time * pps }}/>
        </div>
      </div>
    </section>
  );
}
