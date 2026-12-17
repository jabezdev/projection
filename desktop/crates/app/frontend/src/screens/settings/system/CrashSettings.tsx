import { useCallback, useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';

type Report = { id: string; summary: string; text: string; created_ms: number };
type CrashState = { consent: string; can_send: boolean; report: Report | null };

const CHOICES: [string, string][] = [['ask', 'Ask me after a crash'], ['always', 'Send automatically after a crash'], ['never', 'Never send and never ask']];

export default function CrashSettings({ onError }: { onError: (message: string) => void }) {
  const [state, setState] = useState<CrashState | null>(null);
  const [status, setStatus] = useState('');
  const load = useCallback(() => invoke<CrashState>('get_crash_state').then(setState).catch(e => onError(String(e))), [onError]);
  useEffect(() => { void load(); }, [load]);
  if (!state) return null;
  const choose = (choice: string) => void invoke('set_crash_consent', { choice }).then(load).catch(e => onError(String(e)));
  const done = (message: string) => { setStatus(message); void load(); };
  const send = (report: Report) => void invoke('send_crash_report', { id: report.id }).then(() => done('The report was sent. Thank you.')).catch(e => onError(String(e)));
  const discard = (report: Report) => void invoke('discard_crash_report', { id: report.id }).then(() => done('The report was thrown away.')).catch(e => onError(String(e)));
  const copy = (report: Report) => void navigator.clipboard.writeText(report.text).then(() => setStatus('The report was copied. Paste it into a message to whoever supports PALTO.'), e => onError(String(e)));
  return <fieldset><legend>Crash reports</legend>
    <label>When PALTO crashes<select aria-label="Crash reports" value={state.consent} onChange={e => choose(e.target.value)}>{CHOICES.map(([name, label]) => <option key={name} value={name}>{label}</option>)}</select></label>
    {state.report && <>
      <strong>{state.report.summary}, {new Date(state.report.created_ms).toLocaleString()}</strong>
      <pre className="update-notes" tabIndex={0}>{state.report.text}</pre>
      {state.can_send && <button onClick={() => send(state.report!)}>Send this report</button>}
      <button onClick={() => copy(state.report!)}>Copy this report</button>
      <button onClick={() => discard(state.report!)}>Throw it away</button>
    </>}
    <small>{status || (state.can_send ? 'A report holds the version, the computer type and where the error happened. It never holds songs, names or files, and nothing is sent unless you choose to.' : 'This copy of PALTO has no report address, so reports stay on this computer. Copy one and send it to whoever supports PALTO.')}</small>
  </fieldset>;
}
