import { useState } from 'react';
import { invoke } from '../../api/tauri';
import type { Design } from '../../api/speech';

type Props = { onDesign: (design: Design) => void };

export default function DesignWithAi({ onDesign }: Props) {
  const [request, setRequest] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const run = async () => {
    setBusy(true); setError('');
    try { onDesign(await invoke<Design>('design_look', { request })); } catch (e) { setError(String(e)); } finally { setBusy(false); }
  };
  return <form className="look-ai" onSubmit={event => { event.preventDefault(); void run(); }}>
    <input aria-label="Describe the look" placeholder="Design with AI: warm sunrise colors, big and calm, easy to read" value={request} onChange={e => setRequest(e.target.value)}/>
    <button disabled={busy || !request.trim()}>{busy ? 'Designing…' : 'Design'}</button>
    {error && <p role="alert" className="ui-error">{error}</p>}
  </form>;
}
