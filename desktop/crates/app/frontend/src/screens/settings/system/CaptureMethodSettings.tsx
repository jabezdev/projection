import { useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';

type CaptureMethods = { current: string | null; choice: string; methods: { name: string; label: string; system_picker: boolean }[] };

export default function CaptureMethodSettings({ onError }: { onError: (message: string) => void }) {
  const [methods, setMethods] = useState<CaptureMethods | null>(null);
  useEffect(() => { void invoke<CaptureMethods>('get_capture_methods').then(setMethods).catch(e => onError(String(e))); }, [onError]);
  if (!methods) return null;
  const choose = (name: string) => void invoke('set_capture_method', { name }).then(() => invoke<CaptureMethods>('get_capture_methods')).then(setMethods).catch(e => onError(String(e)));
  const automatic = methods.methods[0]?.label;
  return <fieldset><legend>Screen capture</legend>
    <label>Capture method<select aria-label="Capture method" value={methods.choice} onChange={e => choose(e.target.value)}><option value="">Automatic{automatic ? ` (${automatic})` : ''}</option>{methods.methods.map(m => <option key={m.name} value={m.name}>{m.label}</option>)}</select></label>
    <small>{methods.methods.length ? 'Switch if captures look wrong or stay black; running captures restart with the new method.' : 'No screen capture method is available on this computer.'}</small>
  </fieldset>;
}
