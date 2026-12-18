import { useState } from 'react';
import type { AudioPlaylist } from '../../../api/audio';
import { Icon } from '../../../ui/Icons';
import type { MusicChoice } from './musicSources';

type Props = {
  choices: MusicChoice[];
  playlists: AudioPlaylist[];
  selected: string;
  playing: string;
  activePlaylistId?: string | null;
  onPick: (key: string) => void;
  onPickPlaylist: (playlist: AudioPlaylist) => void;
  onEditPlaylist: (playlist: AudioPlaylist | null) => void;
  onDone: () => void;
};

export default function MusicPicker({
  choices,
  playlists,
  selected,
  playing,
  activePlaylistId,
  onPick,
  onPickPlaylist,
  onEditPlaylist,
  onDone,
}: Props) {
  const [query, setQuery] = useState('');
  const text = query.trim().toLowerCase();
  const shown = choices.filter(c => !text || c.label.toLowerCase().includes(text));
  const shownPlaylists = playlists.filter(p => !text || p.name.toLowerCase().includes(text));
  const group = (name: MusicChoice['group'], title: string) => {
    const rows = shown.filter(c => c.group === name);
    return rows.length > 0 && <div className="music-group" role="group" aria-label={title}>
      <h3>{title}</h3>
      {rows.map(c => <button key={c.key} className="music-row" aria-pressed={c.key === selected && !activePlaylistId} onClick={() => onPick(c.key)}>
        <span>{c.label}</span>{c.key === playing && !activePlaylistId && <Icon name="volume"/>}
      </button>)}
    </div>;
  };
  return <div className="audio-sheet is-picker" role="group" aria-label="Choose music">
    <div className="music-search"><Icon name="search"/><input aria-label="Find music" placeholder="Find music…" autoFocus value={query} onChange={e => setQuery(e.target.value)}
      onKeyDown={e => { if (e.key === 'Escape') { e.preventDefault(); onDone(); } }}/></div>
    <div className="music-list">
      <div className="music-group" role="group" aria-label="Walk-in playlists">
        <div className="playlist-picker-head">
          <h3>Playlists</h3>
          <button type="button" onClick={() => onEditPlaylist(null)} title="New walk-in playlist"><Icon name="plus"/></button>
        </div>
        {shownPlaylists.map(pl => <div key={pl.id} className="playlist-pick-row">
          <button className="music-row" aria-pressed={pl.id === activePlaylistId} disabled={!pl.tracks.length} onClick={() => onPickPlaylist(pl)}>
            <span>{pl.name} ({pl.tracks.length})</span>
            {pl.id === activePlaylistId && <Icon name="volume"/>}
          </button>
          <button className="playlist-pick-edit" aria-label={`Edit ${pl.name}`} title={`Edit ${pl.name}`} onClick={() => onEditPlaylist(pl)}><Icon name="edit"/></button>
        </div>)}
        {!shownPlaylists.length && !text && <button type="button" className="music-row" onClick={() => onEditPlaylist(null)}><span>New walk-in playlist…</span><Icon name="plus"/></button>}
      </div>
      {group('service', 'This service')}
      {group('library', 'Library')}
      {!shown.length && !shownPlaylists.length && <p className="audio-empty">{choices.length || playlists.length ? 'Nothing matches.' : 'No audio files yet. Import some in the library.'}</p>}
    </div>
    <button className="audio-sheet-done" onClick={onDone}>Done</button>
  </div>;
}
