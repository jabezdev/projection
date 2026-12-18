import { useRef, useState } from 'react';
import { Glyph } from './glyphs';
import { REGION_LABEL } from './model';
import TimelineRows from './TimelineRows';
import RegionBand from './RegionBand';
import Ruler from './Ruler';
import { useTimelineKeys } from './useTimelineKeys';
import type { Editor } from './useEditor';
import './timeline.css';
import { t } from '../../i18n';

const LABEL = 200;

export default function Timeline({ ed }: { ed: Editor }) {
  const { template, length } = ed;
  const [pps, setPps] = useState(240);
  const [open, setOpen] = useState<Set<string>>(new Set());
  const [height, setHeight] = useState<number | null>(null);
  const trackRef = useRef<HTMLDivElement>(null);
  const rootRef = useRef<HTMLElement>(null);
  const width = Math.max(length * pps, 1);
  useTimelineKeys(ed);

  const timeAt = (clientX: number) => {
    const r = trackRef.current!.getBoundingClientRect();
    return Math.round(((clientX - r.left) / pps) * template.fps) / template.fps;
  };
  function scrub(e: React.PointerEvent) {
    e.currentTarget.setPointerCapture(e.pointerId);
    ed.setTime(timeAt(e.clientX));
    ed.setPlaying(false);
  }
  function resize(e: React.PointerEvent) {
    const y0 = e.clientY;
    const h0 = rootRef.current!.getBoundingClientRect().height;
    const max = (rootRef.current!.parentElement?.clientHeight ?? 800) - 260;
    const move = (ev: PointerEvent) => setHeight(Math.max(140, Math.min(max, h0 + y0 - ev.clientY)));
    const up = () => { window.removeEventListener('pointermove', move); window.removeEventListener('pointerup', up); };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }

  return (
    <section className={`me-timeline${height == null ? ' auto' : ''}`} ref={rootRef} style={height == null ? undefined : { height }}>
      <div className="me-splitter" onPointerDown={resize} onDoubleClick={() => setHeight(null)} title={t("Drag to resize. Double-click to fit.")}/>
      <div className="me-tl-bar">
        <button className="me-btn me-square" onClick={() => ed.setPlaying(!ed.playing)} title={ed.playing ? t("Pause (Space)") : t("Play (Space)")}><Glyph name={ed.playing ? 'pause' : 'play'}/></button>
        <button className={`me-btn me-square me-toggle${ed.loop ? ' on' : ''}`} onClick={() => ed.setLoop(!ed.loop)} title={ed.loop ? t("Looping") : t("Play once")} aria-pressed={ed.loop}><Glyph name="loop"/></button>
        <span className="me-time"><b>{t("{v}s", { v: ed.time.toFixed(2) })}</b> {t("/ {v}s", { v: length.toFixed(2) })}</span>
        <span className="me-time me-region-now">{t("Previewing {v}", { v: REGION_LABEL[ed.region] })}</span>
        <span className="me-spacer"/>
        <label className="me-zoom">{t("Zoom")}<input type="range" min={60} max={600} value={pps} onChange={e => setPps(Number(e.target.value))}/></label>
      </div>
      <div className="me-tl-scroll">
        <div className="me-tl-inner" style={{ width: width + LABEL + 24 }}>
          <RegionBand ed={ed} pps={pps} width={width} timeAt={timeAt}/>
          <Ruler ref={trackRef} length={length} pps={pps} width={width} onScrub={scrub} onDrag={e => e.buttons && ed.setTime(timeAt(e.clientX))}/>
          <TimelineRows ed={ed} pps={pps} width={width} open={open} setOpen={setOpen}/>
          <div className="me-playhead" style={{ left: LABEL + ed.time * pps }}><i/></div>
        </div>
      </div>
    </section>
  );
}
