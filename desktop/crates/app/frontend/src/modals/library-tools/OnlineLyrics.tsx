import { useState } from 'react';
import { invoke } from '../../api/tauri';
import type { Song } from '../../api/models';
import { songFromOnline, type OnlineSong } from '../../library/online';
import Modal from '../../ui/modal/Modal';

export default function OnlineLyrics({ onAdded, onClose }: { onAdded: (song: Song) => Promise<void>; onClose: () => void }) {
  const [query, setQuery] = useState('');
  const [found, setFound] = useState<OnlineSong[] | null>(null);
  const [chosen, setChosen] = useState<OnlineSong | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  async function search() {
    setBusy(true); setError(''); setChosen(null);
    try { const list = await invoke<OnlineSong[]>('search_online_lyrics', { query }); setFound(list); setChosen(list[0] ?? null); } catch (e) { setError(String(e)); } finally { setBusy(false); }
  }
  async function add() {
    if (!chosen) return;
    setBusy(true); setError('');
    try { await onAdded(await invoke<Song>('create_song', { song: songFromOnline(chosen) })); } catch (e) { setError(String(e)); setBusy(false); }
  }
  return <Modal onDismiss={() => { if (!busy) onClose(); }}>
    <section className="library-tool online-lyrics" role="dialog" aria-modal="true" aria-label="Search lyrics online">
      <header className="library-tool-head">
        <h2>Search lyrics online</h2>
        <form onSubmit={e => { e.preventDefault(); void search(); }}>
          <input autoFocus aria-label="Song title or a line of the words" placeholder="Title or a line of the words…" value={query} onChange={e => setQuery(e.target.value)}/>
          <button disabled={busy || query.trim().length < 3}>{busy && !chosen ? 'Searching…' : 'Search'}</button>
        </form>
        <span className="grow"/>
        <button disabled={busy} onClick={onClose}>Close</button>
      </header>
      {error && <p className="ui-error" role="alert">{error}</p>}
      <div className="online-lyrics-body">
        <ul aria-label="Results">{found?.map(song => <li key={song.id}><button aria-pressed={chosen?.id === song.id} onClick={() => setChosen(song)}><strong>{song.title}</strong><small>{song.artist}</small></button></li>)}</ul>
        <div className="online-lyrics-preview">
          {!found && <p className="empty-panel">Searching only happens when you press Search. Nothing is sent while you run a service.</p>}
          {found && !found.length && <p className="empty-panel">No songs with words were found. Try fewer words, or add the song by hand.</p>}
          {chosen && <pre aria-label="Lyrics">{chosen.lyrics}</pre>}
        </div>
      </div>
      <footer className="library-tool-foot">
        <span>Lyrics come from lrclib.net. Check the words, and add the copyright and CCLI number in the editor before the song is used: your church licence has to cover showing it.</span>
        <button className="primary-action" disabled={busy || !chosen} onClick={() => void add()}>{busy && chosen ? 'Adding…' : 'Add and review'}</button>
      </footer>
    </section>
  </Modal>;
}
