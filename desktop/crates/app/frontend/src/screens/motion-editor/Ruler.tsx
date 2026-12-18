import { forwardRef } from 'react';
import { t } from '../../i18n';

type Props = { length: number; pps: number; width: number; onScrub: (e: React.PointerEvent) => void; onDrag: (e: React.PointerEvent) => void };
const STEPS = [0.1, 0.25, 0.5, 1, 2, 5, 10];

export default forwardRef<HTMLDivElement, Props>(function Ruler({ length, pps, width, onScrub, onDrag }, ref) {
  const step = STEPS.find(s => s * pps >= 48) ?? 10;
  const ticks: number[] = [];
  for (let i = 0; i * step <= length + 1e-6; i++) ticks.push(+(i * step).toFixed(3));
  return (
    <div className="me-row me-ruler-row">
      <div className="me-label me-band-label">{t("Time")}</div>
      <div className="me-track me-ruler" ref={ref} style={{ width }} onPointerDown={onScrub} onPointerMove={onDrag}>
        {ticks.map(tick => <span key={tick} className="me-tick" style={{ left: tick * pps }}>{t("{tick}s", { tick })}</span>)}
      </div>
    </div>
  );
});
