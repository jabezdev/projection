import { useState } from 'react';
import {
  CROSSFADE_LENGTHS,
  deleteAudioPlaylist,
  notifyPlaylistsChanged,
  saveAudioPlaylist,
  type AudioPlaylist,
  type AudioPlaylistTrack,
} from '../../api/audio';
import type { MediaFile } from '../../api/models';
import { playMusicPlaylist } from '../../api/playback';
import { invoke } from '../../api/tauri';
import { Icon } from '../../ui/Icons';
import Modal from '../../ui/modal/Modal';

type Props = {
  initial?: AudioPlaylist | null;
  media: MediaFile[];
  onClose: () => void;
  onError: (message: string) => void;
};

const fileName = (path: string) => path.split(/[\\/]/).pop() || path;

const makeId = () => `trk-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`;

function blankPlaylist(): AudioPlaylist {
  return { id: '', name: 'Sunday Walk-in', tracks: [], looping: true, shuffle: false, crossfade_ms: 4000 };
}

export default function PlaylistEditorModal({ initial, media, onClose, onError }: Props) {
  const [draft, setDraft] = useState<AudioPlaylist>(() => initial ? structuredClone(initial) : blankPlaylist());
  const [query, setQuery] = useState('');
  const [saving, setSaving] = useState(false);
  const [imported, setImported] = useState<MediaFile[]>([]);

  const allAudio = [...media, ...imported].filter((m, idx, arr) => m.kind === 'audio' && m.path && arr.findIndex(x => x.path === m.path) === idx);
  const needle = query.trim().toLowerCase();
  const available = allAudio.filter(m => !needle || (m.title || fileName(m.path!)).toLowerCase().includes(needle));

  const addTrack = (file: MediaFile) => {
    if (!file.path) return;
    const track: AudioPlaylistTrack = { id: makeId(), title: file.title || fileName(file.path), path: file.path, media_id: file.id };
    setDraft(old => ({ ...old, tracks: [...old.tracks, track] }));
  };

  const move = (index: number, delta: number) => {
    setDraft(old => {
      const target = index + delta;
      if (target < 0 || target >= old.tracks.length) return old;
      const tracks = [...old.tracks];
      const [item] = tracks.splice(index, 1);
      tracks.splice(target, 0, item);
      return { ...old, tracks };
    });
  };

  const remove = (index: number) => {
    setDraft(old => ({ ...old, tracks: old.tracks.filter((_, i) => i !== index) }));
  };

  const importFiles = async () => {
    try {
      const files = await invoke<MediaFile[]>('import_media_files');
      const audio = (files ?? []).filter(f => f.kind === 'audio' && f.path);
      if (!audio.length) return;
      setImported(old => [...old, ...audio]);
      setDraft(old => ({
        ...old,
        tracks: [...old.tracks, ...audio.map(f => ({ id: makeId(), title: f.title || fileName(f.path!), path: f.path!, media_id: f.id }))],
      }));
    } catch (e) {
      onError(String(e));
    }
  };

  const save = async (andPlay: boolean) => {
    if (!draft.name.trim()) { onError('Give the playlist a name.'); return; }
    setSaving(true);
    try {
      const saved = await saveAudioPlaylist(draft);
      notifyPlaylistsChanged();
      if (andPlay && saved.tracks.length > 0) {
        await playMusicPlaylist(saved);
      }
      onClose();
    } catch (e) {
      onError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const removePlaylist = async () => {
    if (!draft.id) return;
    setSaving(true);
    try {
      await deleteAudioPlaylist(draft.id);
      notifyPlaylistsChanged();
      onClose();
    } catch (e) {
      onError(String(e));
    } finally {
      setSaving(false);
    }
  };

  return <Modal onDismiss={onClose}>
    <section className="playlist-modal" role="dialog" aria-modal="true" aria-label={initial ? 'Edit walk-in playlist' : 'New walk-in playlist'}>
      <header className="surface-header">
        <div><h2>{initial ? 'Edit walk-in playlist' : 'New walk-in playlist'}</h2></div>
        <button className="icon-button" aria-label="Close playlist editor" onClick={onClose}><Icon name="close"/></button>
      </header>
      <div className="playlist-modal-top">
        <label className="playlist-field">
          <span>Name</span>
          <input autoFocus value={draft.name} onChange={e => setDraft(old => ({ ...old, name: e.target.value }))} placeholder="Sunday Walk-in"/>
        </label>
        <div className="playlist-field">
          <span>Crossfade</span>
          <div className="playlist-fade-choices">
            {CROSSFADE_LENGTHS.map(ms => <button key={ms} type="button" aria-pressed={draft.crossfade_ms === ms} onClick={() => setDraft(old => ({ ...old, crossfade_ms: ms }))}>{ms === 0 ? 'Off' : `${ms / 1000}s`}</button>)}
          </div>
        </div>
        <div className="playlist-toggles">
          <label><input type="checkbox" checked={draft.looping} onChange={e => setDraft(old => ({ ...old, looping: e.target.checked }))}/>Loop playlist</label>
          <label><input type="checkbox" checked={draft.shuffle} onChange={e => setDraft(old => ({ ...old, shuffle: e.target.checked }))}/>Shuffle order</label>
        </div>
      </div>
      <div className="playlist-modal-columns">
        <div className="playlist-pane">
          <div className="playlist-pane-head"><h3>Tracks ({draft.tracks.length})</h3></div>
          <div className="playlist-pane-list">
            {draft.tracks.map((track, idx) => <div key={track.id} className="playlist-track-row">
              <span className="playlist-track-num tabular">{idx + 1}</span>
              <span className="playlist-track-title" title={track.path}>{track.title}</span>
              <button type="button" aria-label="Move up" disabled={idx === 0} onClick={() => move(idx, -1)}><Icon name="up"/></button>
              <button type="button" aria-label="Move down" disabled={idx === draft.tracks.length - 1} onClick={() => move(idx, 1)}><Icon name="down"/></button>
              <button type="button" aria-label="Remove track" onClick={() => remove(idx)}><Icon name="trash"/></button>
            </div>)}
            {!draft.tracks.length && <p className="playlist-empty">Pick tracks from your library on the right, or import audio files.</p>}
          </div>
        </div>
        <div className="playlist-pane">
          <div className="playlist-pane-head">
            <h3>Audio library</h3>
            <button type="button" onClick={() => void importFiles()}><Icon name="import"/><span>Import audio…</span></button>
          </div>
          <div className="playlist-search">
            <Icon name="search"/>
            <input aria-label="Filter audio library" placeholder="Filter audio…" value={query} onChange={e => setQuery(e.target.value)}/>
          </div>
          <div className="playlist-pane-list">
            {available.map(file => <button key={file.id} type="button" className="playlist-add-row" onClick={() => addTrack(file)}>
              <span>{file.title || fileName(file.path!)}</span>
              <Icon name="plus"/>
            </button>)}
            {!available.length && <p className="playlist-empty">{allAudio.length ? 'Nothing matches.' : 'No audio files in library yet.'}</p>}
          </div>
        </div>
      </div>
      <footer className="playlist-modal-foot">
        {draft.id ? <button type="button" className="playlist-danger" disabled={saving} onClick={() => void removePlaylist()}>Delete</button> : <span/>}
        <div className="playlist-foot-actions">
          <button type="button" disabled={saving} onClick={onClose}>Cancel</button>
          <button type="button" disabled={saving} onClick={() => void save(false)}>Save</button>
          <button type="button" className="playlist-primary" disabled={saving || !draft.tracks.length} onClick={() => void save(true)}>Save and play</button>
        </div>
      </footer>
    </section>
  </Modal>;
}
