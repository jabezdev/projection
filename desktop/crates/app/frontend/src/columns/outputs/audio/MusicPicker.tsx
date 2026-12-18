import { useState } from 'react';
import { Icon } from '../../../ui/Icons';
import type { MusicChoice } from './musicSources';
import { t } from '../../../i18n';

type Props = { choices: MusicChoice[]; selected: string; playing: string; onPick: (key: string) => void; onDone: () => void };

export default function MusicPicker({ choices, selected, playing, onPick, onDone }: Props) {
  const [query, setQuery] = useState('');
  const text = query.trim().toLowerCase();
  const shown = choices.filter(c => !text || c.label.toLowerCase().includes(text));
  const group = (name: MusicChoice['group'], title: string) => {
    const rows = shown.filter(c => c.group === name);
    return rows.length > 0 && <div className="music-group" role="group" aria-label={title}>
      <h3>{title}</h3>
      {rows.map(c => <button key={c.key} className="music-row" aria-pressed={c.key === selected} onClick={() => onPick(c.key)}>
        <span>{c.label}</span>{c.key === playing && <Icon name="volume"/>}
      </button>)}
    </div>;
  };
  return <div className="audio-sheet is-picker" role="group" aria-label={t("Choose music")}>
    <div className="music-search"><Icon name="search"/><input aria-label={t("Find music")} placeholder={t("Find music…")} autoFocus value={query} onChange={e => setQuery(e.target.value)}
      onKeyDown={e => { if (e.key === 'Escape') { e.preventDefault(); onDone(); } }}/></div>
    <div className="music-list">
      {group('service', t("This service"))}
      {group('library', t("Library"))}
      {!shown.length && <p className="audio-empty">{choices.length ? t("Nothing matches.") : t("No audio files yet. Import some in the library.")}</p>}
    </div>
    <button className="audio-sheet-done" onClick={onDone}>{t("Done")}</button>
  </div>;
}
