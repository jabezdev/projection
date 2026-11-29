import type { Monitor, Output, OutputDisplay, Pair, Screens } from './useScreens';

const sizes: Pair[] = [[3840, 2160], [2560, 1440], [1920, 1080], [1600, 900], [1280, 720], [1024, 768], [800, 600]];
const aspects: Pair[] = [[16, 9], [16, 10], [4, 3], [21, 9]];
const aspectLabel = ([w, h]: Pair) => `${w}:${h}`;
const monitorLabel = (monitor: Monitor) => [monitor.name, monitor.connector, monitor.operator ? 'operator screen' : null].filter(Boolean).join(', ');
const pair = (value: string): Pair | null => { const [w, h] = value.split(/[x:]/).map(Number); return w > 0 && h > 0 ? [w, h] : null; };

export default function ScreenSettings({ output, name, current, monitor, monitors, screens }: { output: Output; name: string; current: OutputDisplay; monitor: Monitor | null; monitors: Monitor[]; screens: Screens }) {
  const fitting = sizes.filter(([w, h]) => !monitor || (w <= monitor.width && h <= monitor.height && !(w === monitor.width && h === monitor.height)));
  const sizeOptions = current.size && !fitting.some(size => size.join('x') === current.size?.join('x')) ? [...fitting, current.size] : fitting;
  const aspectOptions = aspects.filter(aspect => aspectLabel(aspect) !== monitor?.aspect || aspectLabel(aspect) === (current.aspect && aspectLabel(current.aspect)));
  return <>
    <label>Display
      <select aria-label={`${name} display`} value={current.monitor ?? -1} onChange={e => screens.change(output, { monitor: Number(e.target.value) })}>
        {current.monitor == null && <option value={-1} disabled>Saved display disconnected</option>}
        {monitors.map((entry, index) => <option value={index} key={entry.key}>{monitorLabel(entry)}</option>)}
      </select>
    </label>
    <label>Size
      <select aria-label={`${name} size`} disabled={current.monitor == null} value={current.fullscreen ? 'full' : (current.size ?? [1280, 720]).join('x')} onChange={e => screens.change(output, e.target.value === 'full' ? { fullscreen: true } : { fullscreen: false, size: pair(e.target.value) })}>
        <option value="full">{monitor ? `Fullscreen (${monitor.width} × ${monitor.height})` : 'Fullscreen'}</option>
        {sizeOptions.map(size => <option key={size.join('x')} value={size.join('x')}>{`Window (${size.join(' × ')})`}</option>)}
      </select>
    </label>
    <label>Aspect ratio
      <select aria-label={`${name} aspect ratio`} disabled={current.monitor == null} value={current.aspect ? aspectLabel(current.aspect) : 'fill'} onChange={e => screens.change(output, { aspect: pair(e.target.value) })}>
        <option value="fill">{monitor?.aspect ? `Fill screen (${monitor.aspect})` : 'Fill screen'}</option>
        {aspectOptions.map(aspect => <option key={aspectLabel(aspect)} value={aspectLabel(aspect)}>{`Letterbox to ${aspectLabel(aspect)}`}</option>)}
      </select>
    </label>
  </>;
}
