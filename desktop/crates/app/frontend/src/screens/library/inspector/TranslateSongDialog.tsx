import { useState } from 'react';
import { invoke } from '../../../api/tauri';
import type { Song } from '../../../api/models';
import Modal from '../../../ui/modal/Modal';

type Props = { song: Song; defaultLanguage: string; onDone: (copy: Song) => Promise<void>; onClose: () => void };

export default function TranslateSongDialog({ song, defaultLanguage, onDone, onClose }: Props) {
  const [language, setLanguage] = useState(defaultLanguage);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const run = async () => {
    setBusy(true); setError('');
    try { await onDone(await invoke<Song>('translate_song', { id: song.id, language })); onClose(); } catch (e) { setError(String(e)); setBusy(false); }
  };
  return <Modal onDismiss={() => { if (!busy) onClose(); }}>
    <form className="translate-song" role="dialog" aria-modal="true" aria-label="Translate song" onSubmit={event => { event.preventDefault(); void run(); }}>
      <h3>Translate “{song.title}”</h3>
      <label>Translate into<input autoFocus aria-label="Language" placeholder="Tagalog, Spanish, es…" value={language} onChange={e => setLanguage(e.target.value)}/></label>
      <p>PALTO makes a copy of the song with translated lyrics, keeping the slides and order. The original is not changed. Check the translation before using it; machine translation of worship songs is rarely singable as it is.</p>
      {error && <p role="alert" className="ui-error">{error}</p>}
      <div className="translate-song-actions"><button type="button" disabled={busy} onClick={onClose}>Cancel</button><button className="primary-action" disabled={busy || !language.trim()}>{busy ? 'Translating…' : 'Translate'}</button></div>
    </form>
  </Modal>;
}
