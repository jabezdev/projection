import { useRef } from 'react';
import type { Ease } from '../../../api/motion';
import { EASES } from './props';

const W = 180;
const H = 140;
const PAD = 24;
const X = (v: number) => PAD + v * (W - PAD * 2);
const Y = (v: number) => H - PAD - v * (H - PAD * 2);

type Bez = Extract<Ease, { type: 'bezier' }>;

export function EaseEditor({ ease, onChange }: { ease: Ease | undefined; onChange(e: Ease | undefined): void }) {
  const svg = useRef<SVGSVGElement>(null);
  const current = ease ?? EASES.linear!;
  const bez: Bez | null = current.type === 'bezier' ? current : null;
  const move = (which: 'out' | 'in') => (e: React.PointerEvent) => {
    if (!bez || e.buttons === 0 || !svg.current) return;
    const r = svg.current.getBoundingClientRect();
    const px = ((e.clientX - r.left) / r.width) * W;
    const py = ((e.clientY - r.top) / r.height) * H;
    const x = Math.min(1, Math.max(0, (px - PAD) / (W - PAD * 2)));
    const y = (H - PAD - py) / (H - PAD * 2);
    onChange(which === 'out' ? { ...bez, outX: x, outY: y } : { ...bez, inX: x, inY: y });
  };
  const name = Object.keys(EASES).find((k) => JSON.stringify(EASES[k]) === JSON.stringify(current));
  return (
    <div className="ease-editor">
      <svg ref={svg} viewBox={`0 0 ${W} ${H}`}>
        <rect x={X(0)} y={Y(1)} width={X(1) - X(0)} height={Y(0) - Y(1)} className="ease-box" />
        {current.type === 'hold' ? (
          <path d={`M${X(0)} ${Y(0)} H${X(1)} V${Y(1)}`} className="ease-curve" />
        ) : bez ? (
          <>
            <line x1={X(0)} y1={Y(0)} x2={X(bez.outX)} y2={Y(bez.outY)} className="ease-arm" />
            <line x1={X(1)} y1={Y(1)} x2={X(bez.inX)} y2={Y(bez.inY)} className="ease-arm" />
            <path d={`M${X(0)} ${Y(0)} C${X(bez.outX)} ${Y(bez.outY)} ${X(bez.inX)} ${Y(bez.inY)} ${X(1)} ${Y(1)}`} className="ease-curve" />
            <rect x={X(bez.outX) - 5} y={Y(bez.outY) - 5} width={10} height={10} className="ease-handle" onPointerDown={(e) => e.currentTarget.setPointerCapture(e.pointerId)} onPointerMove={move('out')} />
            <rect x={X(bez.inX) - 5} y={Y(bez.inY) - 5} width={10} height={10} className="ease-handle" onPointerDown={(e) => e.currentTarget.setPointerCapture(e.pointerId)} onPointerMove={move('in')} />
          </>
        ) : (
          <path d={`M${X(0)} ${Y(0)} L${X(1)} ${Y(1)}`} className="ease-curve" />
        )}
      </svg>
      <div className="ease-presets">
        {Object.keys(EASES).map((k) => (
          <button key={k} aria-pressed={name === k} onClick={() => onChange(EASES[k])}>{k}</button>
        ))}
      </div>
    </div>
  );
}
