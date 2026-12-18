import { useState } from 'react';
import { invoke } from '../../../api/tauri';
import type { SectionProps } from './types';

export default function VoiceSection({ settings, change }: SectionProps) {
  const [text, setText] = useState('Welcome, everyone. Please take your seats.');
  const [error, setError] = useState('');
  const run = (command: string, args?: Record<string, unknown>) => void invoke(command, args).then(() => setError('')).catch(e => setError(String(e)));
  return <fieldset><legend>Spoken announcements</legend>
    <small>PALTO reads text aloud with this computer's own voice, offline. Music dips while it speaks.</small>
    <label>Voice (leave empty for the default)
      <input aria-label="Voice name" value={settings.voice} placeholder="Microsoft Zira Desktop" onChange={e => void change({ voice: e.target.value })}/>
    </label>
    <label>Speed
      <input type="range" aria-label="Speech speed" min={-10} max={10} value={settings.speechRate} onChange={e => void change({ speechRate: Number(e.target.value) })}/>
    </label>
    <label className="setting-check"><input type="checkbox" checked={settings.duckMusic} onChange={e => void change({ duckMusic: e.target.checked })}/>Lower the music while speaking</label>
    <label>Words to read
      <textarea aria-label="Words to read aloud" rows={2} value={text} onChange={e => setText(e.target.value)}/>
    </label>
    {error && <p role="alert" className="ui-error">{error}</p>}
    <div className="speech-row"><button onClick={() => run('speak_text', { text })}>Speak</button><button onClick={() => run('speak_slide')}>Read the slide on air</button><button onClick={() => run('stop_speaking')}>Stop</button></div>
  </fieldset>;
}
