import { useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';
import type { SpeechStatus } from '../../../api/speech';
import type { SectionProps } from './types';

type Props = SectionProps & { status: SpeechStatus | null };

export default function ListeningSection({ settings, status, change }: Props) {
  const [microphones, setMicrophones] = useState<string[]>([]);
  const [heard, setHeard] = useState('');
  const [testing, setTesting] = useState(false);
  const [error, setError] = useState('');
  useEffect(() => { void invoke<string[]>('list_microphones').then(setMicrophones).catch(() => {}); }, []);
  const on = !!status?.listening || !!status?.starting;
  const toggle = () => void invoke(on ? 'stop_listening' : 'start_listening').then(() => setError('')).catch(e => setError(String(e)));
  const test = () => {
    setTesting(true); setHeard(''); setError('');
    void invoke<string>('test_speech').then(text => setHeard(text || 'Nothing was heard.')).catch(e => setError(String(e))).finally(() => setTesting(false));
  };
  return <fieldset><legend>Listening</legend>
    <button className={on ? 'danger-action' : 'primary-action'} onClick={toggle}>{status?.starting ? 'Starting… (stop)' : on ? 'Stop listening' : 'Start listening'}</button>
    <small>{on ? 'The microphone is being heard. Nothing is sent anywhere unless the addresses below point to an online service.' : 'Listening never starts by itself. Start it when the service begins.'}</small>
    {(error || status?.error) && <p role="alert" className="ui-error">{error || status?.error}</p>}
    {status?.listening && status.heard && <small>Last heard: “{status.heard}”</small>}
    <label>Microphone
      <select aria-label="Microphone" value={settings.microphone} onChange={e => void change({ microphone: e.target.value })}>
        <option value="">Default microphone</option>
        {microphones.map(name => <option key={name} value={name}>{name}</option>)}
      </select>
    </label>
    <button disabled={testing || on} onClick={test}>{testing ? 'Listening for 5 seconds… speak now' : 'Test the microphone'}</button>
    {heard && <small role="status">Heard: “{heard}”</small>}
    {on && <small>Stop listening to test the microphone.</small>}
  </fieldset>;
}
