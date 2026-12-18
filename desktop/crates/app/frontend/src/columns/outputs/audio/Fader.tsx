import { useRef, useState, type KeyboardEvent } from 'react';

type Props = { label: string; value: number; meter?: number; muted?: boolean; disabled?: boolean; empty?: string; onChange: (value: number) => void; onMute?: () => void };

const STEPS: Record<string, number> = { ArrowUp: 5, ArrowRight: 5, ArrowDown: -5, ArrowLeft: -5, PageUp: 20, PageDown: -20 };
const clamp = (value: number) => Math.max(0, Math.min(100, Math.round(value)));

export default function Fader({ label, value, meter = 0, muted = false, disabled = false, empty = 'None', onChange, onMute }: Props) {
  const track = useRef<HTMLDivElement>(null);
  const [drag, setDrag] = useState<number | null>(null);
  const level = disabled ? 0 : drag ?? value;
  const peak = disabled || muted ? 0 : Math.min(100, Math.round(Math.min(1, Math.max(0, meter)) * 100));
  const at = (y: number) => { const box = track.current!.getBoundingClientRect(); return clamp(((box.bottom - y) / box.height) * 100); };
  const set = (next: number) => { setDrag(next); if (next !== level) onChange(next); };
  const key = (event: KeyboardEvent) => {
    const step = STEPS[event.key];
    if (disabled || step === undefined) return;
    event.preventDefault();
    onChange(clamp(value + step));
  };
  return <div className={`fader${disabled ? ' is-off' : ''}${muted && !disabled ? ' is-muted' : ''}`}>
    <span className="fader-label">{label}</span>
    <div ref={track} className="fader-track" role="slider" tabIndex={disabled ? -1 : 0} aria-label={`${label} volume`} aria-disabled={disabled}
      aria-valuemin={0} aria-valuemax={100} aria-valuenow={level} aria-valuetext={disabled ? empty : `${level}%`}
      title={disabled ? `${label}: nothing playing` : `${label} volume. Double-click for 100%.`}
      onPointerDown={event => { if (disabled) return; event.preventDefault(); event.currentTarget.setPointerCapture(event.pointerId); set(at(event.clientY)); }}
      onPointerMove={event => { if (drag !== null) set(at(event.clientY)); }}
      onPointerUp={() => setDrag(null)} onLostPointerCapture={() => setDrag(null)} onPointerCancel={() => setDrag(null)}
      onDoubleClick={() => { if (!disabled) onChange(100); }} onKeyDown={key}>
      <div className="fader-fill" style={{ height: `${level}%` }}/>
      {peak > 0 && <div className={`fader-meter${peak >= 95 ? ' is-hot' : ''}`} style={{ height: `${peak}%` }} aria-hidden="true"/>}
      <div className="fader-thumb" style={{ bottom: `${level}%` }}/>
    </div>
    <span className="fader-value tabular">{disabled ? empty : muted ? 'Muted' : `${level}%`}</span>
    {onMute ? <button className="fader-mute" aria-pressed={muted && !disabled} disabled={disabled} aria-label={`${muted ? 'Unmute' : 'Mute'} ${label}`} title={muted ? 'Unmute' : 'Mute'} onClick={onMute}>M</button>
      : <span className="fader-mute is-blank" aria-hidden="true"/>}
  </div>;
}
