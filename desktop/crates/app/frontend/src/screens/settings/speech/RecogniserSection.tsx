import { remoteAddress } from '../../../api/speech';
import ModelList from './ModelList';
import type { SectionProps } from './types';

export default function RecogniserSection({ settings, change }: SectionProps) {
  const online = !!settings.sttUrl.trim() && !remoteAddress(settings.sttUrl);
  return <fieldset><legend>Speech recogniser</legend>
    <small>PALTO does not carry a speech model. It sends short pieces of sound to a recogniser: whisper.cpp on this computer (free, works offline) or any service that accepts the same requests.</small>
    <label>Address
      <input aria-label="Speech server address" value={settings.sttUrl} onChange={e => void change({ sttUrl: e.target.value })}/>
    </label>
    {online && <small role="alert">This address is outside your network. Sound from the microphone will be sent there once you allow online services below.</small>}
    <label>Key (only for online services)
      <input type="password" aria-label="Speech server key" value={settings.sttKey} onChange={e => void change({ sttKey: e.target.value })}/>
    </label>
    <label>Language
      <input aria-label="Spoken language" value={settings.language} placeholder="en, tl, es, or auto" onChange={e => void change({ language: e.target.value })}/>
    </label>
    <label>Names and words to expect (one per line, or “heard = shown”)
      <textarea aria-label="Vocabulary" rows={3} value={settings.vocabulary} onChange={e => void change({ vocabulary: e.target.value })}/>
    </label>
    <details><summary><small>Start the recogniser on this computer</small></summary>
      <label>whisper.cpp server program (whisper-server.exe)
        <input aria-label="Speech program" value={settings.serverProgram} placeholder="C:\whisper\whisper-server.exe" onChange={e => void change({ serverProgram: e.target.value })}/>
      </label>
      <label>Model file
        <input aria-label="Speech model file" value={settings.serverModel} onChange={e => void change({ serverModel: e.target.value })}/>
      </label>
      <small>When both are set and the address points to this computer, PALTO starts the program when you start listening and stops it afterwards. Get the program from the whisper.cpp releases page (github.com/ggml-org/whisper.cpp).</small>
      <ModelList settings={settings} change={change}/>
    </details>
  </fieldset>;
}
