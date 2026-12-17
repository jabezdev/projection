import { useCallback, useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';

type Graphics = { choice: string; running: string; adapter: string | null; options: { name: string; label: string }[] };

export default function GraphicsSettings({ onError }: { onError: (message: string) => void }) {
  const [graphics, setGraphics] = useState<Graphics | null>(null);
  const [changed, setChanged] = useState(false);
  const load = useCallback(() => invoke<Graphics>('get_graphics').then(setGraphics).catch(e => onError(String(e))), [onError]);
  useEffect(() => { void load(); }, [load]);
  if (!graphics) return null;
  const choose = (choice: string) => void invoke('set_graphics', { choice }).then(() => { setChanged(true); return load(); }).catch(e => onError(String(e)));
  const reset = () => void invoke('reset_graphics').then(() => { setChanged(true); return load(); }).catch(e => onError(String(e)));
  return <fieldset><legend>Graphics</legend>
    <label>Graphics mode<select aria-label="Graphics mode" value={graphics.choice} onChange={e => choose(e.target.value)}>{graphics.options.map(option => <option key={option.name} value={option.name}>{option.label}</option>)}</select></label>
    <small>Running now: {graphics.running}{graphics.adapter ? ` on ${graphics.adapter}` : ''}.</small>
    <button onClick={reset}>Try automatic graphics again</button>
    <small>{changed ? 'Restart PALTO for the change to take effect.' : 'If PALTO stops soon after it opens, it starts the next time with safer graphics by itself. Pick Compatible or Software here only if the screens stay black or flicker.'}</small>
  </fieldset>;
}
