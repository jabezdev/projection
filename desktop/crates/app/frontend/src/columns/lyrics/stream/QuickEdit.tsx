import { useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';
import type { ServiceItem, SessionItem, Song, SongVersion } from '../../../api/models';
import { editLibrarySlide, editServiceSlide, libraryTarget } from '../../../song/quickEdit';
import Modal from '../../../ui/modal/Modal';
import { useSongSource } from '../sourceContext';
import type { Edit } from './types';

export type Fix = { at: number; slide: number; text: string };
type Props = { item: SessionItem; fix: Fix; onEdit: Edit; onError: (message: string) => void; onClose: () => void };

export default function QuickEdit({ item, fix, onEdit, onError, onClose }: Props) {
  const [text, setText] = useState(fix.text);
  const [version, setVersion] = useState<SongVersion | null>(null);
  const [busy, setBusy] = useState(false);
  const current = useSongSource(item.id);
  const id = item.song?.version_id;
  useEffect(() => {
    let live = true;
    if (id) void invoke<SongVersion>('get_song_version', { id }).then(found => { if (live) setVersion(found); }).catch(e => onError(String(e)));
    return () => { live = false; };
  }, [id, onError]);
  const changed = text.trim() !== '' && text !== fix.text;
  const target = version && current ? libraryTarget(current, version, fix.at) : null;
  const forService = () => {
    if (!version || !current) return;
    const next = editServiceSlide(current, version, fix.at, fix.slide, text);
    if (!next) return;
    onEdit((source): ServiceItem => source.content.kind === 'song' ? { ...source, content: { ...next, kind: 'song' } } : source);
    onClose();
  };
  const forLibrary = async () => {
    if (!version || !current || !target || !item.song) return;
    setBusy(true);
    try {
      const song = await invoke<Song>('get_song', { id: item.song.song_id });
      const next = editLibrarySlide(song, target, fix.slide, text);
      if (next) await invoke('update_song', { song: next });
      onClose();
    } catch (e) { onError(String(e)); setBusy(false); }
  };
  return <Modal onDismiss={onClose}>
    <section className="quick-edit" role="dialog" aria-modal="true" aria-label="Fix this slide" onKeyDown={e => { if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') { e.preventDefault(); if (changed && !busy) forService(); } }}>
      <h2>Fix this slide</h2>
      <textarea autoFocus spellCheck aria-label="Slide text" rows={6} value={text} onChange={e => setText(e.target.value)}/>
      <p className="field-hint">The slide on the screens changes as soon as you save. A blank line would split it, so keep the words together.</p>
      <footer>
        <button disabled={busy} onClick={onClose}>Cancel</button>
        <span className="grow"/>
        <button disabled={!changed || busy || !target} title={target ? 'Also change the song in the library, for every service' : 'This part is already changed for this service, so only this service can be fixed'} onClick={() => void forLibrary()}>Fix in the library</button>
        <button className="primary-action" disabled={!changed || busy || !version} onClick={forService}>Fix in this service</button>
      </footer>
    </section>
  </Modal>;
}
