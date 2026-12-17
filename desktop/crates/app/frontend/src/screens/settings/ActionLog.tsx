import { useEffect, useState } from 'react';
import { invoke } from '../../api/tauri';

type Entry = { at_ms: number; source: string; what: string; ok: boolean; note: string | null };

const clock = (ms: number) => new Date(ms).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' });

export default function ActionLog() {
  const [entries, setEntries] = useState<Entry[]>([]);
  const [saved, setSaved] = useState('');
  const [error, setError] = useState('');
  useEffect(() => {
    const load = () => void invoke<Entry[]>('get_action_log', { limit: 100 }).then(list => setEntries(list.reverse())).catch(() => {});
    load();
    const timer = window.setInterval(load, 2000);
    return () => window.clearInterval(timer);
  }, []);
  return <fieldset className="action-log"><legend>Action log</legend>
    <small>The last 750 things that were done to the screens, and who did them: keys, MIDI, phones, scripts, macros. It is cleared when PALTO closes.</small>
    {error && <p role="alert" className="ui-error">{error}</p>}
    {entries.length ? <ol>{entries.slice(0, 30).map((entry, index) => <li key={`${entry.at_ms}-${index}`} className={entry.ok ? '' : 'is-refused'}><time>{clock(entry.at_ms)}</time><span>{entry.source}</span><span>{entry.what}</span>{entry.note && <small>{entry.note}</small>}</li>)}</ol> : <small>Nothing has been done yet.</small>}
    <button disabled={!entries.length} onClick={() => void invoke<string>('export_action_log').then(path => { setSaved(path); setError(''); }).catch(e => setError(String(e)))}>Save the log to a file</button>
    {saved && <small role="status">Saved as {saved}</small>}
  </fieldset>;
}
