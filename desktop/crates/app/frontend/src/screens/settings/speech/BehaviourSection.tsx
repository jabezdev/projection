import type { CaptionMode } from '../../../api/speech';
import type { SectionProps } from './types';

const MODES: [CaptionMode, string][] = [['original', 'What was said'], ['translated', 'Translation only'], ['both', 'Both']];

export default function BehaviourSection({ settings, change }: SectionProps) {
  return <fieldset><legend>What to do with what is heard</legend>
    <label className="setting-check"><input type="checkbox" checked={settings.captions} onChange={e => void change({ captions: e.target.checked })}/>Live captions on the projection</label>
    <fieldset className="setting-group" disabled={!settings.captions}>
      <label>Show
        <select aria-label="Caption language" value={settings.captionMode} onChange={e => void change({ captionMode: e.target.value as CaptionMode })}>{MODES.map(([id, label]) => <option key={id} value={id}>{label}</option>)}</select>
      </label>
      <label>Lines on screen
        <select aria-label="Caption lines" value={settings.captionRows} onChange={e => void change({ captionRows: Number(e.target.value) })}>{[1, 2, 3].map(n => <option key={n} value={n}>{n}</option>)}</select>
      </label>
      <small>Captions sit in a band at the bottom of the projection and fade after a few seconds of quiet. The Messages key hides them.</small>
    </fieldset>
    <label className="setting-check"><input type="checkbox" checked={settings.verses} onChange={e => void change({ verses: e.target.checked })}/>Suggest verses the speaker mentions</label>
    <small>A card offers the verse. Nothing goes on air until you open it and choose.</small>
    <label className="setting-check"><input type="checkbox" checked={settings.follow} onChange={e => void change({ follow: e.target.checked })}/>Follow the singing with the lyrics</label>
    <small>Moves to the next slide when the words of the next slide are sung. You can always step in; your move wins.</small>
    <label className="setting-check"><input type="checkbox" checked={settings.commands} onChange={e => void change({ commands: e.target.checked })}/>Voice commands</label>
    <fieldset className="setting-group" disabled={!settings.commands}>
      <label>Wake word
        <input aria-label="Wake word" value={settings.wakeWord} onChange={e => void change({ wakeWord: e.target.value })}/>
      </label>
      <small>Say “next slide”, “previous slide”, “next song” or “go to verse 12” any time. Black, clear, logo, freeze and the rest need the wake word first: “{settings.wakeWord || 'palto'}, black screen”.</small>
    </fieldset>
  </fieldset>;
}
