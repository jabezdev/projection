import { useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';

type DisplaySystem = { available: boolean; current: string; choice: string; forced: boolean };

export default function DisplaySystemSettings({ onError }: { onError: (message: string) => void }) {
  const [info, setInfo] = useState<DisplaySystem | null>(null);
  useEffect(() => { void invoke<DisplaySystem>('get_display_system').then(setInfo).catch(e => onError(String(e))); }, [onError]);
  if (!info?.available) return null;
  const choose = (choice: string) => void invoke('set_display_system', { choice }).then(() => invoke<DisplaySystem>('get_display_system')).then(setInfo).catch(e => onError(String(e)));
  const pending = !info.forced && info.choice !== (info.current === 'wayland' ? 'wayland' : '');
  return <fieldset><legend>Linux display system</legend>
    <label>Outputs run on<select aria-label="Linux display system" value={info.choice} disabled={info.forced} onChange={e => choose(e.target.value)}>
      <option value="">XWayland (recommended)</option>
      <option value="wayland">Wayland (experimental)</option>
    </select></label>
    <small>{info.forced ? 'Set by the PALTO_DISPLAY_SYSTEM environment variable.' : pending ? 'Restart PALTO to apply this. If the screens misbehave, switch back to XWayland.' : 'Wayland places each screen on its own display but cannot show live monitors in the control window; they stay as still previews.'}</small>
  </fieldset>;
}
