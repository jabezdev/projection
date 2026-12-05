import type { ReactNode } from 'react';
import { tallyClass, type Tally } from './layout';

type BtnProps = {
  children?: ReactNode; on?: boolean; tally?: Tally; small?: boolean; big?: boolean; wide?: boolean; disabled?: boolean;
  kbd?: string; title?: string; grow?: boolean; onClick?: () => void;
};

export function Btn({ children, on, tally, small, big, wide, disabled, kbd, title, grow, onClick }: BtnProps) {
  const size = small ? ' is-small' : big ? ' is-big' : '';
  return <button className={`wf-btn${size}${wide ? ' is-wide' : ''}${on ? ' is-air' : ''}${tallyClass(tally)}`} style={grow ? { flex: '1 1 0' } : undefined}
    aria-pressed={on} disabled={disabled} title={title} onClick={onClick}>
    {children}{kbd && <span className="wf-kbd">{kbd}</span>}
  </button>;
}

export const Kbd = ({ children }: { children: ReactNode }) => <span className="wf-kbd">{children}</span>;

type FieldProps = { placeholder?: string; value?: string; label?: string; grow?: boolean; area?: number; onChange?: (value: string) => void };

export function Field({ placeholder, value, label, grow, area, onChange }: FieldProps) {
  const control = area
    ? <textarea className="wf-field" rows={area} placeholder={placeholder} value={value} readOnly={!onChange} onChange={e => onChange?.(e.target.value)}/>
    : <input className="wf-field" placeholder={placeholder} value={value} readOnly={!onChange} onChange={e => onChange?.(e.target.value)}/>;
  if (!label) return grow ? <div className="wf-grow wf-col">{control}</div> : control;
  return <label className="wf-label" style={grow ? { flex: '1 1 0' } : undefined}>{label}{control}</label>;
}

export function Select({ label, options, value, onChange }: { label?: string; options: string[]; value?: string; onChange?: (value: string) => void }) {
  const control = <select className="wf-field" value={value} onChange={e => onChange?.(e.target.value)}>{options.map(o => <option key={o}>{o}</option>)}</select>;
  return label ? <label className="wf-label">{label}{control}</label> : control;
}

export function Check({ label, on, onChange }: { label: ReactNode; on?: boolean; onChange?: (on: boolean) => void }) {
  return <span className="wf-check" onClick={() => onChange?.(!on)}><span className="wf-check-box">{on ? '✕' : ''}</span>{label}</span>;
}

export function Toggle({ label, on, onChange }: { label?: ReactNode; on?: boolean; onChange?: (on: boolean) => void }) {
  return <span className="wf-check" onClick={() => onChange?.(!on)}><span className={`wf-switch${on ? ' is-on' : ''}`}/>{label}</span>;
}

export function Slider({ label, value = 50, grow }: { label?: ReactNode; value?: number; grow?: boolean }) {
  return <div className="wf-slider" style={grow ? { flex: '1 1 0' } : undefined}>
    {label}<div className="wf-slider-track"><div className="wf-slider-fill" style={{ width: `${value}%` }}/></div>
  </div>;
}

export function Tabs({ tabs, active, onChange }: { tabs: string[]; active: string; onChange: (tab: string) => void }) {
  return <div className="wf-tabs">{tabs.map(tab => <button key={tab} className={`wf-tab${tab === active ? ' is-active' : ''}`} onClick={() => onChange(tab)}>{tab}</button>)}</div>;
}

export function Segmented({ options, value, onChange }: { options: string[]; value: string; onChange: (value: string) => void }) {
  return <div className="wf-row" style={{ gap: 0 }}>{options.map(o => <Btn key={o} small on={o === value} onClick={() => onChange(o)}>{o}</Btn>)}</div>;
}
