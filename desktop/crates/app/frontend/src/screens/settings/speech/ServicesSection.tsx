import { remoteAddress } from '../../../api/speech';
import type { SectionProps } from './types';

export default function ServicesSection({ settings, change }: SectionProps) {
  const away = [settings.translateUrl, settings.aiUrl].some(url => url.trim() && !remoteAddress(url));
  return <fieldset><legend>Translation and AI</legend>
    <small>Optional. Ollama, LM Studio and LibreTranslate on this computer or this network work offline. An online service needs the box below.</small>
    <label>Translator address (LibreTranslate)
      <input aria-label="Translator address" value={settings.translateUrl} placeholder="http://127.0.0.1:5000/translate" onChange={e => void change({ translateUrl: e.target.value })}/>
    </label>
    <label>Translate into
      <input aria-label="Translate into" value={settings.translateTo} placeholder="es, tl, Spanish" onChange={e => void change({ translateTo: e.target.value })}/>
    </label>
    <label>AI address (chat completions)
      <input aria-label="AI address" value={settings.aiUrl} placeholder="http://127.0.0.1:11434/v1/chat/completions" onChange={e => void change({ aiUrl: e.target.value })}/>
    </label>
    <label>AI model
      <input aria-label="AI model" value={settings.aiModel} placeholder="llama3.2" onChange={e => void change({ aiModel: e.target.value })}/>
    </label>
    <label>Key (only for online services)
      <input type="password" aria-label="AI key" value={settings.aiKey} onChange={e => void change({ aiKey: e.target.value })}/>
    </label>
    <label className="setting-check"><input type="checkbox" checked={settings.sendOffComputer} onChange={e => void change({ sendOffComputer: e.target.checked })}/>Allow sending to online services</label>
    <small role={away ? 'alert' : undefined}>{away ? 'One of the addresses above is outside your network. What you type to the assistant, service item titles, song lyrics you translate and spoken words will be sent to it.' : 'Everything stays on this computer or network.'}</small>
    <small>Keys are saved in this computer's PALTO data folder, like the cloud sync pairing.</small>
  </fieldset>;
}
