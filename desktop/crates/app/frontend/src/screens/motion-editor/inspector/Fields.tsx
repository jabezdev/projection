import { useRef } from 'react';
import { colorFromHex, hexOf } from './props';
import type { Color } from '../../../api/motion';

export function Num({ value, onChange, step = 1, min, max, label }: { value: number; onChange(v: number): void; step?: number; min?: number; max?: number; label?: string }) {
  const drag = useRef<{ x: number; v: number } | null>(null);
  const clamp = (v: number) => Math.min(max ?? Infinity, Math.max(min ?? -Infinity, v));
  const round = (v: number) => Math.round(v / (step / 10)) * (step / 10);
  return (
    <span className="insp-num">
      <span
        className="insp-grip"
        title={label}
        onPointerDown={(e) => {
          e.currentTarget.setPointerCapture(e.pointerId);
          drag.current = { x: e.clientX, v: value };
        }}
        onPointerMove={(e) => {
          if (drag.current) onChange(clamp(round(drag.current.v + (e.clientX - drag.current.x) * step * (e.shiftKey ? 0.1 : 1))));
        }}
        onPointerUp={() => (drag.current = null)}
      >
        {label ?? '↔'}
      </span>
      <input type="number" value={Number.isFinite(value) ? +value.toFixed(4) : 0} step={step} min={min} max={max} onChange={(e) => e.target.value !== '' && onChange(clamp(+e.target.value))} />
    </span>
  );
}

export function Text({ value, onChange, placeholder }: { value: string; onChange(v: string): void; placeholder?: string }) {
  return <input className="insp-text" value={value} placeholder={placeholder} onChange={(e) => onChange(e.target.value)} />;
}

export function Pick<T extends string>({ value, options, onChange }: { value: T; options: readonly T[]; onChange(v: T): void }) {
  return (
    <select className="insp-pick" value={value} onChange={(e) => onChange(e.target.value as T)}>
      {options.map((o) => <option key={o} value={o}>{o}</option>)}
    </select>
  );
}

export function Check({ value, onChange, label }: { value: boolean; onChange(v: boolean): void; label: string }) {
  return (
    <label className="insp-check">
      <input type="checkbox" checked={value} onChange={(e) => onChange(e.target.checked)} />
      {label}
    </label>
  );
}

export function ColorInput({ value, onChange }: { value: Color; onChange(c: Color): void }) {
  return (
    <span className="insp-color">
      <input type="color" value={hexOf(value)} onChange={(e) => onChange(colorFromHex(e.target.value, value[3]))} />
      <Num value={value[3]} step={0.05} min={0} max={1} label="A" onChange={(a) => onChange([value[0], value[1], value[2], a])} />
    </span>
  );
}

export function Row({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="insp-row">
      <span className="insp-label">{label}</span>
      <div className="insp-ctl">{children}</div>
    </div>
  );
}

export function Section({ title, actions, children }: { title: string; actions?: React.ReactNode; children: React.ReactNode }) {
  return (
    <section className="insp-section">
      <header><h3>{title}</h3>{actions}</header>
      {children}
    </section>
  );
}
