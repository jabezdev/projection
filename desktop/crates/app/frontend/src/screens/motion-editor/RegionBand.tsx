import type { Region } from '../../api/motion';
import { REGION_LABEL, regionEnd, regionStart, updateLength } from './model';
import type { Editor } from './useEditor';

type Props = { ed: Editor; pps: number; width: number; timeAt: (x: number) => number };
const SEGMENTS: Region[] = ['in', 'out', 'update'];

export default function RegionBand({ ed, pps, width, timeAt }: Props) {
  const { template, region } = ed;
  function dragEnd(e: React.PointerEvent, r: Region) {
    e.stopPropagation();
    ed.begin();
    const move = (ev: PointerEvent) => {
      const len = Math.max(0.1, Math.round(timeAt(ev.clientX) * 20) / 20 - regionStart(template, r));
      if (r === 'in') ed.set({ ...template, durationIn: len }, false);
      if (r === 'out') ed.set({ ...template, durationOut: len }, false);
      if (r === 'update') ed.set({ ...template, durationUpdate: len }, false);
    };
    const up = () => { window.removeEventListener('pointermove', move); window.removeEventListener('pointerup', up); };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }
  const holdX = template.durationIn * pps;
  return (
    <div className="me-row me-band-row">
      <div className="me-label me-band-label">Animation</div>
      <div className="me-track me-band" style={{ width }}>
        {SEGMENTS.filter(r => r !== 'update' || updateLength(template) > 0).map(r => {
          const a = regionStart(template, r), b = regionEnd(template, r);
          return (
            <button key={r} className={`me-seg ${r}${region === r ? ' on' : ''}`} style={{ left: a * pps, width: (b - a) * pps }}
              title={`Preview the ${REGION_LABEL[r]} animation`} onClick={() => ed.setRegion(r)}>
              <span>{REGION_LABEL[r]}</span><small>{(b - a).toFixed(2)}s</small>
              <i className="me-seg-handle" title={`Drag to change ${REGION_LABEL[r]} length`} onPointerDown={e => dragEnd(e, r)} onClick={e => e.stopPropagation()}/>
            </button>
          );
        })}
        <button className={`me-hold${region === 'hold' ? ' on' : ''}`} style={{ left: holdX }} title="Preview the held frame between In and Out" onClick={() => ed.setRegion('hold')}>Hold</button>
      </div>
    </div>
  );
}
