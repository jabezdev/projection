import { useEffect, useState } from 'react';
import { invoke, isTauri } from '../../../api/tauri';
import { Icon } from '../../../ui/Icons';
import { DEMO_SOURCES } from '../../../demo/service';
import type { CaptureFit, CaptureKind, CaptureOptions, CaptureSource } from '../../../api/models';
import { t } from '../../../i18n';

type Method = { name: string; label: string; system_picker: boolean };
type Methods = { current: string | null; choice: string; methods: Method[] };

export function CaptureSettings({ source, options, onSource, onOptions }: { source: CaptureSource | null; options: CaptureOptions; onSource: (source: CaptureSource) => void; onOptions: (options: CaptureOptions) => void }) {
  const [method, setMethod] = useState<Method | null>(isTauri() ? null : { name: 'demo', label: 'Demo', system_picker: false });
  const [sources, setSources] = useState<CaptureSource[]>(isTauri() ? [] : DEMO_SOURCES);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const refresh = () => {
    if (!isTauri()) { setSources(DEMO_SOURCES); return; }
    void invoke<CaptureSource[]>('list_capture_sources').then(setSources).catch(e => setError(String(e)));
  };
  useEffect(() => {
    if (!isTauri()) return;
    void invoke<Methods>('get_capture_methods').then(methods => {
      const current = methods.methods.find(m => m.name === methods.current) ?? null;
      setMethod(current);
      if (current && !current.system_picker) void invoke<CaptureSource[]>('list_capture_sources').then(setSources).catch(e => setError(String(e)));
      if (!current) setError(t("No screen capture method is available on this computer."));
    }).catch(e => setError(String(e)));
  }, []);
  const pick = async (kind: CaptureKind) => {
    setBusy(true); setError('');
    try { const picked = await invoke<CaptureSource | null>('pick_capture_source', { kind }); if (picked) onSource(picked); }
    catch (e) { setError(String(e)); }
    finally { setBusy(false); }
  };
  const fit = (key: 'projection_fit' | 'confidence_fit', label: string, disabled: boolean) => <label>{label}<select aria-label={label} disabled={disabled} value={options[key]} onChange={e => onOptions({ ...options, [key]: e.target.value as CaptureFit })}><option value="fit">{t("Fit the whole picture")}</option><option value="fill">{t("Fill the screen (crop edges)")}</option></select></label>;
  const group = (kind: CaptureKind, heading: string) => {
    const list = sources.filter(s => s.kind === kind);
    return list.length > 0 && <div className="capture-sources"><small>{heading}</small>{list.map(s => <label key={s.id} className="setting-check"><input type="radio" name="capture-source" checked={source?.id === s.id} onChange={() => onSource(s)}/>{s.name}</label>)}</div>;
  };
  return <>
    {error && <p role="alert" className="ui-error">{error}</p>}
    <fieldset><legend>{t("What to show")}</legend>
      {source && <p className="capture-chosen"><Icon name="capture"/>{source.name}</p>}
      {method?.system_picker
        ? <><div className="capture-pick"><button type="button" disabled={busy} onClick={() => void pick('screen')}>{t("Choose a screen…")}</button><button type="button" disabled={busy} onClick={() => void pick('window')}>{t("Choose a window…")}</button></div><small>{t("The system asks which screen or window to share, once; PALTO remembers it.")}</small></>
        : <>{group('screen', t("Screens"))}{group('window', t("Windows"))}{!sources.length && <small>{t("No screens or windows found.")}</small>}<button type="button" onClick={refresh}>{t("Refresh list")}</button></>}
      {method && <small>{t("Capture method: {label} (Settings → System).", { label: method.label })}</small>}
    </fieldset>
    <fieldset><legend>{t("Show on")}</legend>
      <label className="setting-check"><input type="checkbox" checked={options.projection} onChange={e => onOptions({ ...options, projection: e.target.checked })}/>{t("Projection")}</label>
      {fit('projection_fit', t("Projection fit"), !options.projection)}
      <label className="setting-check"><input type="checkbox" checked={options.confidence} onChange={e => onOptions({ ...options, confidence: e.target.checked })}/>{t("Confidence screen")}</label>
      {fit('confidence_fit', t("Confidence fit"), !options.confidence)}
      <small>{t("The capture runs only while this item is cued. If the window closes or the screen disconnects, the outputs go black and the cue shows why.")}</small>
    </fieldset>
  </>;
}
