import { useEffect, useState } from 'react';
import { invoke, isTauri } from '../../../api/tauri';
import { Icon } from '../../../ui/Icons';
import { DEMO_SOURCES } from '../../../demo/service';
import { KIND_ICON, isScreenKind } from '../../../library/liveSources';
import type { CaptureFit, CaptureKind, CaptureOptions, CaptureSource } from '../../../api/models';
import { DeviceFields } from './live/DeviceFields';
import { PhoneFields } from './live/PhoneFields';
import { SlideshowFields } from './live/SlideshowFields';
import { WebFields } from './live/WebFields';

type Method = { name: string; label: string; system_picker: boolean };
type Methods = { current: string | null; choice: string; methods: Method[] };
type Tab = 'screen' | 'camera' | 'ndi' | 'phone' | 'web' | 'slideshow';

const TABS: [Tab, string][] = [['screen', 'Screen or window'], ['camera', 'Camera or capture card'], ['ndi', 'NDI'], ['phone', 'Phone or laptop'], ['web', 'Web page'], ['slideshow', 'PowerPoint show']];

function ScreenFields({ source, onSource, onError }: { source: CaptureSource | null; onSource: (source: CaptureSource) => void; onError: (message: string) => void }) {
  const [method, setMethod] = useState<Method | null>(isTauri() ? null : { name: 'demo', label: 'Demo', system_picker: false });
  const [sources, setSources] = useState<CaptureSource[]>(isTauri() ? [] : DEMO_SOURCES);
  const [busy, setBusy] = useState(false);
  const refresh = () => {
    if (!isTauri()) { setSources(DEMO_SOURCES); return; }
    void invoke<CaptureSource[]>('list_capture_sources').then(setSources).catch(e => onError(String(e)));
  };
  useEffect(() => {
    if (!isTauri()) return;
    void invoke<Methods>('get_capture_methods').then(methods => {
      const current = methods.methods.find(m => m.name === methods.current) ?? null;
      setMethod(current);
      if (current && !current.system_picker) void invoke<CaptureSource[]>('list_capture_sources').then(setSources).catch(e => onError(String(e)));
      if (!current) onError('No screen capture method is available on this computer.');
    }).catch(e => onError(String(e)));
  }, [onError]);
  const pick = async (kind: CaptureKind) => {
    setBusy(true); onError('');
    try { const picked = await invoke<CaptureSource | null>('pick_capture_source', { kind }); if (picked) onSource(picked); }
    catch (e) { onError(String(e)); }
    finally { setBusy(false); }
  };
  const group = (kind: CaptureKind, heading: string) => {
    const list = sources.filter(s => s.kind === kind);
    return list.length > 0 && <div className="capture-sources"><small>{heading}</small>{list.map(s => <label key={s.id} className="setting-check"><input type="radio" name="capture-source" checked={source?.id === s.id} onChange={() => onSource(s)}/>{s.name}</label>)}</div>;
  };
  return <>
    {method?.system_picker
      ? <><div className="capture-pick"><button type="button" disabled={busy} onClick={() => void pick('screen')}>Choose a screen…</button><button type="button" disabled={busy} onClick={() => void pick('window')}>Choose a window…</button></div><small>The system asks which screen or window to share, once; PALTO remembers it.</small></>
      : <>{group('screen', 'Screens')}{group('window', 'Windows')}{!sources.length && <small>No screens or windows found.</small>}<button type="button" onClick={refresh}>Refresh list</button></>}
    {method && <small>Capture method: {method.label} (Settings → System).</small>}
  </>;
}

export function CaptureSettings({ source, options, onSource, onOptions }: { source: CaptureSource | null; options: CaptureOptions; onSource: (source: CaptureSource) => void; onOptions: (options: CaptureOptions) => void }) {
  const [tab, setTab] = useState<Tab>(source ? (isScreenKind(source.kind) ? 'screen' : source.kind) : 'screen');
  const [error, setError] = useState('');
  const fit = (key: 'projection_fit' | 'confidence_fit', label: string, disabled: boolean) => <label>{label}<select aria-label={label} disabled={disabled} value={options[key]} onChange={e => onOptions({ ...options, [key]: e.target.value as CaptureFit })}><option value="fit">Fit the whole picture</option><option value="fill">Fill the screen (crop edges)</option></select></label>;
  return <>
    {error && <p role="alert" className="ui-error">{error}</p>}
    <fieldset><legend>What to show</legend>
      {source && <p className="capture-chosen"><Icon name={KIND_ICON[source.kind]}/>{source.name}</p>}
      <label>Kind of source<select aria-label="Kind of source" value={tab} onChange={e => { setError(''); setTab(e.target.value as Tab); }}>{TABS.map(([value, label]) => <option key={value} value={value}>{label}</option>)}</select></label>
      {tab === 'screen' && <ScreenFields source={source} onSource={onSource} onError={setError}/>}
      {(tab === 'camera' || tab === 'ndi') && <DeviceFields kind={tab} source={source} onSource={onSource}/>}
      {tab === 'phone' && <PhoneFields source={source} onSource={onSource}/>}
      {tab === 'web' && <WebFields source={source} onSource={onSource}/>}
      {tab === 'slideshow' && <SlideshowFields source={source} onSource={onSource} onError={setError}/>}
    </fieldset>
    <fieldset><legend>Show on</legend>
      <label className="setting-check"><input type="checkbox" checked={options.projection} onChange={e => onOptions({ ...options, projection: e.target.checked })}/>Projection</label>
      {fit('projection_fit', 'Projection fit', !options.projection)}
      <label className="setting-check"><input type="checkbox" checked={options.confidence} onChange={e => onOptions({ ...options, confidence: e.target.checked })}/>Confidence screen</label>
      {fit('confidence_fit', 'Confidence fit', !options.confidence)}
      <small>The source runs only while this item is cued. If it stops, the outputs go black and the cue shows why.</small>
    </fieldset>
  </>;
}
