import { useState } from 'react';
import { invoke, isTauri } from '../../api/tauri';
import type { BibleInfo, Versification } from '../../api/models';
import { readPreference, sortBiblesByFavourite, useBibles, useFavouriteBibles, writePreference } from '../../api/bible';
import { TranslationPicker } from '../../modals/bible/ScriptureFields';
import { Icon } from '../../ui/Icons';
import type { OutputConfig } from '../../output/outputState';
import BibleLooks from './BibleLooks';
import BibleCatalogue from './BibleCatalogue';
import BibleOnline from './BibleOnline';

const VERSIFICATIONS: [Versification, string][] = [
  ['english', 'English / KJV'],
  ['synodal', 'Synodal / LXX'],
  ['vulgate', 'Vulgate'],
  ['hebrew', 'Hebrew / Luther'],
];

export default function BibleSettings({ config, update }: { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void }) {
  const [revision, setRevision] = useState(0);
  const rawBibles = useBibles(revision);
  const favBibles = useFavouriteBibles();
  const bibles = sortBiblesByFavourite(rawBibles, favBibles.ids);
  const [preference, setPreference] = useState(readPreference);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState('');
  async function importBible() {
    setBusy(true); setMessage('');
    try {
      const info = await invoke<BibleInfo | null>('import_bible');
      if (info) { setMessage(`Imported ${info.name} (${info.abbreviation}).`); setRevision(r => r + 1); }
    } catch (e) { setMessage(String(e)); } finally { setBusy(false); }
  }
  async function remove(bible: BibleInfo) {
    try {
      await invoke(bible.online ? 'disable_online_bible' : 'remove_bible', { id: bible.id });
      setRevision(r => r + 1);
    } catch (e) { setMessage(String(e)); }
  }
  async function setVersification(bible: BibleInfo, versification: Versification) {
    try {
      await invoke('set_bible_versification', { id: bible.id, versification });
      setRevision(r => r + 1);
    } catch (e) { setMessage(String(e)); }
  }
  const choose = (next: typeof preference) => { setPreference(next); writePreference(next); };
  return <div className="settings-fields bible-settings">
    <p className="field-hint">New Bible passages use these. Each passage can still pick its own.</p>
    <TranslationPicker bibles={bibles} translation={preference.translation} parallel={preference.parallel}
      onTranslation={id => choose({ translation: id, parallel: preference.parallel === id ? '' : preference.parallel })} onParallel={id => choose({ ...preference, parallel: id })}/>
    <h3>Bibles on this computer</h3>
    <ul className="bible-list">{bibles.map(b => {
      const starred = favBibles.ids.includes(b.id);
      return <li key={b.id}>
        <button type="button" className={`icon-button bible-star ${starred ? 'is-active' : ''}`} aria-pressed={starred}
          aria-label={starred ? `Unpin ${b.name}` : `Pin ${b.name} first`} title={starred ? 'Pinned first' : 'Pin first in translation bar'} onClick={() => void favBibles.toggle(b.id)}>
          <Icon name="star"/>
        </button>
        <strong>{b.abbreviation}</strong><span>{b.name}</span><small className="metadata-row"><span>{b.bundled ? 'Included' : b.online ? 'Online' : b.licensed ? 'Licensed' : 'Imported'}</span><span>{b.language}</span></small>
        {!b.bundled && !b.online ? <select aria-label={`${b.name} versification`} value={b.versification ?? 'english'} onChange={e => void setVersification(b, e.target.value as Versification)}>
          {VERSIFICATIONS.map(([value, label]) => <option key={value} value={value}>{label}</option>)}
        </select> : <span/>}
        {!b.bundled ? <button className="icon-button" aria-label={`Remove ${b.name}`} onClick={() => void remove(b)}><Icon name="trash"/></button> : <span/>}
      </li>;
    })}</ul>
    <div><button disabled={busy || !isTauri()} title={isTauri() ? undefined : 'Needs the desktop app'} onClick={() => void importBible()}><Icon name="import"/>{busy ? 'Importing…' : 'Import a Bible…'}</button></div>
    <p className="field-hint">OSIS, USFX, Zefania, OpenSong, Beblia, USFM (file or zip), or a .palto-bible pack. Only import translations the church has a license for. Imported Bibles stay on this computer and never sync.</p>
    {message && <p role="status" className="field-hint">{message}</p>}
    <BibleCatalogue revision={revision} onInstalled={info => { setMessage(`Downloaded ${info.name} (${info.abbreviation}).`); setRevision(r => r + 1); }}/>
    <BibleOnline revision={revision} onChanged={msg => { setMessage(msg); setRevision(r => r + 1); }}/>
    <BibleLooks config={config} update={update}/>
  </div>;
}
