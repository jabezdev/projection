import { useState } from 'react';
import type { OutputGeometry, TestPattern } from '../../../output/outputs';
import type { Monitor, Output, OutputDisplay, Pair, Screens } from './useScreens';

const sizes: Pair[] = [[3840, 2160], [2560, 1440], [1920, 1080], [1600, 900], [1280, 720], [1024, 768], [960, 540], [800, 600]];
const aspects: Pair[] = [[16, 9], [16, 10], [4, 3], [21, 9], [32, 9], [9, 16]];
const patterns: [TestPattern, string][] = [['none', 'Off'], ['color_bars', 'Color bars'], ['grid', 'Alignment grid'], ['safe_area', 'Safe areas'], ['white', 'White field']];
const aspectLabel = ([w, h]: Pair) => `${w}:${h}`;
const monitorLabel = (monitor: Monitor) => [monitor.name, monitor.connector, monitor.operator ? 'operator screen' : null].filter(Boolean).join(', ');
const pair = (value: string): Pair | null => { const [w, h] = value.split(/[x:]/).map(Number); return w > 0 && h > 0 ? [w, h] : null; };

export default function ScreenSettings({ output, name, current, monitor, monitors, screens }: { output: Output; name: string; current: OutputDisplay; monitor: Monitor | null; monitors: Monitor[]; screens: Screens }) {
  const [draftGeo, setDraftGeo] = useState<OutputGeometry>(() => current.geometry ?? { x: 0, y: 0, width: monitor?.width ?? 1920, height: monitor?.height ?? 1080 });
  const fitting = sizes.filter(([w, h]) => !monitor || (w <= monitor.width && h <= monitor.height && !(w === monitor.width && h === monitor.height)));
  const sizeOptions = current.size && !fitting.some(size => size.join('x') === current.size?.join('x')) ? [...fitting, current.size] : fitting;
  const aspectOptions = aspects.filter(aspect => aspectLabel(aspect) !== monitor?.aspect || aspectLabel(aspect) === (current.aspect && aspectLabel(current.aspect)));
  const sizeValue = current.geometry ? 'custom' : current.fullscreen ? 'full' : (current.size ?? [1280, 720]).join('x');

  const onSizeChange = (value: string) => {
    if (value === 'full') screens.change(output, { fullscreen: true, geometry: null });
    else if (value === 'custom') screens.change(output, { fullscreen: false, geometry: draftGeo });
    else screens.change(output, { fullscreen: false, size: pair(value), geometry: null });
  };

  return <>
    <label>Display
      <select aria-label={`${name} display`} value={current.monitor ?? -1} onChange={e => screens.change(output, { monitor: Number(e.target.value) })}>
        {current.monitor == null && <option value={-1} disabled>Saved display disconnected</option>}
        {monitors.map((entry, index) => <option value={index} key={entry.key}>{monitorLabel(entry)}</option>)}
      </select>
    </label>
    <label>Size
      <select aria-label={`${name} size`} disabled={current.monitor == null} value={sizeValue} onChange={e => onSizeChange(e.target.value)}>
        <option value="full">{monitor ? `Fullscreen (${monitor.width} × ${monitor.height})` : 'Fullscreen'}</option>
        {sizeOptions.map(size => <option key={size.join('x')} value={size.join('x')}>{`Window (${size.join(' × ')})`}</option>)}
        <option value="custom">Custom geometry (pixels)</option>
      </select>
    </label>
    {current.geometry && <div className="screen-geometry" aria-label={`${name} custom geometry`}>
      <label>X<input type="number" value={draftGeo.x} onChange={e => setDraftGeo({ ...draftGeo, x: Number(e.target.value) || 0 })}/></label>
      <label>Y<input type="number" value={draftGeo.y} onChange={e => setDraftGeo({ ...draftGeo, y: Number(e.target.value) || 0 })}/></label>
      <label>W<input type="number" min={64} max={16384} value={draftGeo.width} onChange={e => setDraftGeo({ ...draftGeo, width: Math.max(64, Number(e.target.value) || 64) })}/></label>
      <label>H<input type="number" min={64} max={16384} value={draftGeo.height} onChange={e => setDraftGeo({ ...draftGeo, height: Math.max(64, Number(e.target.value) || 64) })}/></label>
      <button type="button" className="screen-popover-action" onClick={() => screens.change(output, { fullscreen: false, geometry: draftGeo })}>Apply bounds</button>
    </div>}
    {!current.fullscreen && !current.geometry && <label className="screen-check">
      <input type="checkbox" checked={Boolean(current.decorations)} onChange={e => screens.change(output, { decorations: e.target.checked })}/>
      <span>Show window title bar</span>
    </label>}
    {current.singleMonitorFallback && <div className="screen-note" role="status">
      <span>Opens as a window so it does not cover the operator screen.</span>
      <label className="screen-check">
        <input type="checkbox" checked={Boolean(current.allowOperatorFullscreen)} onChange={e => screens.change(output, { allowOperatorFullscreen: e.target.checked })}/>
        <span>Allow fullscreen here</span>
      </label>
    </div>}
    <label>Aspect ratio
      <select aria-label={`${name} aspect ratio`} disabled={current.monitor == null && !current.geometry} value={current.aspect ? aspectLabel(current.aspect) : 'fill'} onChange={e => screens.change(output, { aspect: pair(e.target.value) })}>
        <option value="fill">{monitor?.aspect ? `Fill screen (${monitor.aspect})` : 'Fill screen'}</option>
        {aspectOptions.map(aspect => <option key={aspectLabel(aspect)} value={aspectLabel(aspect)}>{`Letterbox to ${aspectLabel(aspect)}`}</option>)}
      </select>
    </label>
    <label>Test pattern
      <select aria-label={`${name} test pattern`} value={current.pattern ?? 'none'} onChange={e => screens.setPattern(output, e.target.value as TestPattern)}>
        {patterns.map(([value, label]) => <option key={value} value={value}>{label}</option>)}
      </select>
    </label>
    <button type="button" className="screen-popover-action" onClick={() => screens.identify()}>Identify screens</button>
  </>;
}
