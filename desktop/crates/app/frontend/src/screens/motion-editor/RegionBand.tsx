import type { Region } from '../../api/motion';
import { REGION_LABEL, regionEnd, regionStart, updateLength } from './model';
import type { Editor } from './useEditor';
import { t } from '../../i18n';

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
      <div className="me-label me-band-label">{t("Animation")}</div>
      <div className="me-track me-band" style={{ width }}>
        {SEGMENTS.filter(r => r !== 'update' || updateLength(template) > 0).map(r => {
          const a = regionStart(template, r), b = regionEnd(template, r);
          return (
            <button key={r} className={`me-seg ${r}${region === r ? ' on' : ''}`} style={{ left: a * pps, width: (b - a) * pps }}
              title={t("Preview the {v} animation", { v: REGION_LABEL[r] })} onClick={() => ed.setRegion(r)}>
              <span>{REGION_LABEL[r]}</span><small>{t("{v}s", { v: (b - a).toFixed(2) })}</small>
              <i className="me-seg-handle" title={t("Drag to change {v} length", { v: REGION_LABEL[r] })} onPointerDown={e => dragEnd(e, r)} onClick={e => e.stopPropagation()}/>
            </button>
          );
        })}
        <button className={`me-hold${region === 'hold' ? ' on' : ''}`} style={{ left: holdX }} title={t("Preview the held frame between In and Out")} onClick={() => ed.setRegion('hold')}>{t("Hold")}</button>
      </div>
    </div>
  );
}
