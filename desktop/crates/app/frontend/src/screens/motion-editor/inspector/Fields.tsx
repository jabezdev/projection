import { useState } from 'react';
import { colorFromHex, hexOf } from './props';
import { useScrub, type ScrubSpec } from './scrub';
import { Glyph } from '../glyphs';
import type { Color } from '../../../api/motion';
import { t } from '../../../i18n';

type NumProps = { value: number; onChange(v: number): void; step?: number; min?: number; max?: number; label?: string };

export function Num({ value, onChange, step = 1, min, max, label }: NumProps) {
  const s = useScrub({ value, onChange, step, min, max });
  return (
    <span className="insp-num">
      {label && <span className="insp-grip" title={t("Drag to change {label}", { label })} onPointerDown={s.onPointerDown} onPointerMove={s.onPointerMove} onPointerUp={s.onPointerUp}>{label}</span>}
      <input type="number" value={Number.isFinite(value) ? +value.toFixed(4) : 0} step={step} min={min} max={max} onChange={(e) => e.target.value !== '' && onChange(s.clamp(+e.target.value))} />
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
      <Num value={value[3]} step={0.05} min={0} max={1} label={t("A")} onChange={(a) => onChange([value[0], value[1], value[2], a])} />
    </span>
  );
}

function ScrubLabel({ label, spec }: { label: string; spec: ScrubSpec }) {
  const s = useScrub(spec);
  return <span className="insp-label scrub" title={t("Drag to change {label}", { label })} onPointerDown={s.onPointerDown} onPointerMove={s.onPointerMove} onPointerUp={s.onPointerUp}>{label}</span>;
}

export function Row({ label, children, scrub }: { label: string; children: React.ReactNode; scrub?: ScrubSpec }) {
  return (
    <div className="insp-row">
      {scrub ? <ScrubLabel label={label} spec={scrub}/> : <span className="insp-label">{label}</span>}
      <div className="insp-ctl">{children}</div>
    </div>
  );
}

export function NumRow({ label, ...spec }: NumProps & { label: string }) {
  return <Row label={label} scrub={spec}><Num {...spec}/></Row>;
}

export function Section({ title, actions, children }: { title: string; actions?: React.ReactNode; children: React.ReactNode }) {
  const [open, setOpen] = useState(true);
  return (
    <section className={`insp-section${open ? '' : ' closed'}`}>
      <header>
        <button className="insp-toggle" aria-expanded={open} onClick={() => setOpen(!open)}><Glyph name={open ? 'down' : 'right'} size={13}/><h3>{title}</h3></button>
        {open && actions}
      </header>
      {open && children}
    </section>
  );
}
