import { Icon } from '../../ui/Icons';
import type { DisplayMode } from '../../api/useEngine';

type Override = 'logo' | 'black';
const OVERRIDES: [Override, string, string][] = [
  ['logo', 'Logo', 'Show the logo instead of the cue (L)'],
  ['black', 'Black', 'Black out the projection (B)'],
];

type Props = { display: DisplayMode; frozen?: boolean; onDisplay: (display: DisplayMode) => void; onFreeze: (frozen: boolean) => void };

export default function DisplayOverrides({ display, frozen = false, onDisplay, onFreeze }: Props) {
  return <div className="display-overrides" role="group" aria-label="Projection overrides">
    {OVERRIDES.map(([value, label, hint]) => <button key={value} className={`display-override is-${value}`} aria-pressed={display === value}
      title={display === value ? `${label} is on. Click to go back to live.` : hint}
      onClick={() => onDisplay(display === value ? 'live' : value)}>
      <Icon name={value}/><span>{label}</span>
    </button>)}
    <button className="display-override is-freeze" aria-pressed={frozen}
      title={frozen ? 'The outputs are frozen. Click to show what you have cued (F8).' : 'Hold the outputs still while you get the next thing ready (F8)'}
      onClick={() => onFreeze(!frozen)}>
      <Icon name="freeze"/><span>{frozen ? 'Frozen' : 'Freeze'}</span>
    </button>
  </div>;
}
