import { useEffect, useMemo, useState, type ReactNode } from 'react';
import { Icon } from '../../ui/Icons';
import ActionMenu from '../../ui/ActionMenu';
import { invoke, isTauri } from '../../api/tauri';
import type { MediaFile, Service, Song } from '../../api/models';
import { searchLibrary, type Hit, type SearchResult } from '../../library/search';
import Modal from '../../ui/modal/Modal';
import BulkEditor from '../../modals/library-tools/BulkEditor';
import LibraryCheck from '../../modals/library-tools/LibraryCheck';
import OnlineLyrics from '../../modals/library-tools/OnlineLyrics';
import { key, tagsOf, titleOf, usesOf, type Entry } from './entries';
import { buildViews } from './views';
import LibrarySidebar from './LibrarySidebar';
import LibraryGrid from './LibraryGrid';
import Inspector from './inspector/Inspector';
import { Arrangement, Credits, Graphics, Slides } from './inspector/SongPages';
import { Info, Playback, Player } from './inspector/MediaPages';
import { Collections, UsedIn } from './inspector/SharedPages';

type MissingMedia = { path: string; title: string | null; services: string[] };
type Props = {
  songs: Song[];
  media: MediaFile[];
  onClose: () => void;
  onCatalogChanged: () => Promise<void>;
  onNewSong: () => void;
  onEditSong: (id: string, land?: Hit) => void;
  onAdd?: (entry: SearchResult) => Promise<void>;
  confirm: (message: string, action: string) => Promise<boolean>;
};

export default function LibraryScreen({ songs, media: allMedia, onClose, onCatalogChanged, onNewSong, onEditSong, onAdd, confirm }: Props) {
  const [query, setQuery] = useState('');
  const [view, setView] = useState('all');
  const [selected, setSelected] = useState<string | null>(null);
  const [tab, setTab] = useState('');
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState('');
  const [error, setError] = useState('');
  const [tool, setTool] = useState<'bulk' | 'check' | 'online' | null>(null);
  const [missing, setMissing] = useState<MissingMedia[]>([]);
  const [services, setServices] = useState<Service[]>([]);
  const media = useMemo(() => allMedia.filter(m => m.kind !== 'presentation'), [allMedia]);
  const loadServices = async () => setServices(await invoke<Service[]>('list_services'));
  useEffect(() => { if (isTauri()) void invoke<MissingMedia[]>('list_missing_media').then(setMissing).catch(() => {}); }, []);
  useEffect(() => {
    let disposed = false;
    void invoke<Service[]>('list_services').then(all => { if (!disposed) setServices(all); }).catch(() => {});
    return () => { disposed = true; };
  }, []);
  async function run(work: () => Promise<void>) { setBusy(true); setError(''); setNotice(''); try { await work(); } catch (e) { setError(String(e)); } finally { setBusy(false); } }

  const missingPaths = useMemo(() => new Set(missing.map(m => m.path)), [missing]);
  const all: Entry[] = useMemo(() => [...songs.map(song => ({ kind: 'song' as const, song })), ...media.map(m => ({ kind: 'media' as const, media: m }))], [songs, media]);
  const views = useMemo(() => buildViews(all, services, missingPaths), [all, services, missingPaths]);
  const active = views.find(v => v.id === view) ?? views[0];
  const { shown, hits } = useMemo(() => {
    const byKey = new Map(all.map(e => [key(e), e]));
    const found = searchLibrary(query, songs, media, Infinity);
    return {
      shown: found.map(r => byKey.get(r.kind === 'song' ? `s${r.song.id}` : `m${r.media.id}`)!).filter(active.test),
      hits: new Map<string, Hit>(found.flatMap(r => r.kind === 'song' && r.hit ? [[`s${r.song.id}` as string, r.hit] as const] : [])),
    };
  }, [query, songs, media, all, active]);
  const current = all.find(e => key(e) === selected) ?? null;
  const collections = [...new Set(all.flatMap(tagsOf))].sort((a, b) => a.localeCompare(b));

  async function importFiles() {
    const imported = await invoke<MediaFile[]>('import_media_files');
    if (!imported.length) return;
    await onCatalogChanged();
    setNotice(`Imported ${imported.length} file${imported.length === 1 ? '' : 's'}.`);
    setSelected(`m${imported[0].id}`);
  }
  async function importOpenLyrics() {
    const result = await invoke<{ imported: Song[]; failed: string[] }>('import_openlyrics');
    if (result.imported.length) await onCatalogChanged();
    setNotice(result.imported.length ? `Imported ${result.imported.length} song${result.imported.length === 1 ? '' : 's'}.` : '');
    if (result.failed.length) setError(`Not imported: ${result.failed.join('; ')}`);
  }
  async function addHymns() {
    const added = await invoke<number>('add_bundled_hymns');
    if (added) await onCatalogChanged();
    setNotice(added ? `Added ${added} public-domain hymns, filed under the songbook “Public domain hymns”.` : 'The public-domain hymns are already in the library.');
  }
  async function relink() {
    const result = await invoke<{ found: number; missing: number } | null>('relink_media');
    if (!result) return;
    setMissing(await invoke<MissingMedia[]>('list_missing_media'));
    await onCatalogChanged();
    setNotice(result.found ? `Relinked ${result.found} file${result.found === 1 ? '' : 's'}.${result.missing ? ` ${result.missing} still missing.` : ''}` : 'No missing files were found in that folder.');
  }
  const saveMedia = (m: MediaFile, patch: Partial<MediaFile>) => run(async () => {
    const next = { ...m, ...patch };
    await invoke('update_media', { id: m.id, title: next.title, tags: next.tags ?? [], defaults: next.defaults ?? null });
    await onCatalogChanged();
  });
  const saveTags = (entry: Entry, tags: string[]) => entry.kind === 'song'
    ? run(async () => { await invoke('update_song', { song: { ...entry.song, tags } }); await onCatalogChanged(); })
    : saveMedia(entry.media, { tags });
  async function remove(entry: Entry) {
    if (busy) return;
    setBusy(true); setError(''); setNotice('');
    try {
      const latest = await invoke<Service[]>('list_services');
      setServices(latest);
      const used = usesOf(entry, latest).map(s => s.title);
      const name = titleOf(entry);
      const message = entry.kind === 'song'
        ? `Delete “${name}” from the library?${used.length ? ` Services that use it (${used.join(', ')}) keep showing it.` : ''}`
        : `Remove “${name}” from the library?${used.length ? ` It is used in ${used.join(', ')}; remove its uses before deleting it.` : ''}`;
      if (!(await confirm(message, 'Delete'))) return;
      if (entry.kind === 'song') await invoke('archive_song', { id: entry.song.id, archived: true });
      else await invoke('delete_media', { id: entry.media.id });
      setSelected(null);
      await onCatalogChanged();
      setNotice(`Deleted ${name}.`);
    } catch (e) { setError(String(e)); } finally { setBusy(false); }
  }

  function pagesFor(entry: Entry): Record<string, ReactNode> {
    const shared = { 'Used in': <UsedIn services={usesOf(entry, services)}/>, Collections: <Collections tags={tagsOf(entry)} all={collections} busy={busy} onChange={tags => void saveTags(entry, tags)}/> };
    if (entry.kind === 'song') return { Slides: <Slides song={entry.song} media={media} hit={hits.get(key(entry))}/>, Arrangement: <Arrangement song={entry.song}/>, Graphics: <Graphics song={entry.song}/>, Credits: <Credits song={entry.song}/>, ...shared };
    const m = entry.media;
    const lost = !!m.path && missingPaths.has(m.path);
    const info = <Info key={m.id} media={m} missing={lost} busy={busy} onRename={title => void saveMedia(m, { title })}/>;
    if (m.kind === 'image') return { Preview: <Player media={m} missing={lost}/>, Info: info, ...shared };
    return { Player: <Player media={m} missing={lost}/>, Playback: <Playback key={m.id} media={m} busy={busy} onSave={defaults => void saveMedia(m, { defaults })}/>, Info: info, ...shared };
  }

  const open = (entry: Entry) => { if (entry.kind === 'song' && !busy) onEditSong(entry.song.id, hits.get(key(entry))); };
  const empty = query.trim() ? 'Nothing matches. Song lyrics are searched too.' : view === 'all' ? 'Your library is empty. Create a song or import files.' : 'Nothing here yet.';
  return <>
  {tool === 'bulk' && <BulkEditor songs={songs} onSaved={onCatalogChanged} onClose={() => setTool(null)}/>}
  {tool === 'online' && <OnlineLyrics onAdded={async song => { await onCatalogChanged(); setTool(null); onEditSong(song.id); }} onClose={() => setTool(null)}/>}
  {tool === 'check' && <LibraryCheck songs={songs} confirm={confirm} onEdit={id => onEditSong(id)} onChanged={onCatalogChanged} onClose={() => setTool(null)}/>}
  <div hidden={!!tool}><Modal onDismiss={() => { if (!busy) onClose(); }}>
    <section className="library-modal" role="dialog" aria-modal="true" aria-label="Library">
      <header className="library-modal-head">
        <h2>Library</h2>
        <div className="library-search-box"><Icon name="search"/><input autoFocus aria-label="Search the library" placeholder="Search titles and lyrics…" value={query} onChange={e => setQuery(e.target.value)}/></div>
        <span className="grow"/>
        <ActionMenu label="Add to the library" className="primary-action" trigger={<><Icon name="plus"/>Add</>} disabled={busy}>
          <button role="menuitem" onClick={onNewSong}><Icon name="edit"/>New song</button>
          <button role="menuitem" disabled={!isTauri()} onClick={() => void run(importFiles)}><Icon name="import"/>Import files…</button>
          <button role="menuitem" disabled={!isTauri()} onClick={() => void run(importOpenLyrics)}><Icon name="import"/>Import OpenLyrics…</button>
          <button role="menuitem" disabled={!isTauri()} onClick={() => void run(addHymns)}><Icon name="library"/>Add public-domain hymns</button>
          <button role="menuitem" disabled={!isTauri()} onClick={() => setTool('online')}><Icon name="search"/>Search lyrics online…</button>
        </ActionMenu>
        <ActionMenu label="Library tools" trigger={<>Tools</>} disabled={busy}>
          <button role="menuitem" disabled={!songs.length} onClick={() => setTool('bulk')}><Icon name="edit"/>Edit song details…</button>
          <button role="menuitem" disabled={!songs.length} onClick={() => setTool('check')}><Icon name="search"/>Check the library…</button>
        </ActionMenu>
        <button className="icon-button" aria-label="Close library" disabled={busy} onClick={onClose}><Icon name="close"/></button>
      </header>
      {error && <p className="ui-error" role="alert">{error}</p>}
      {notice && <p className="library-notice" role="status">{notice}</p>}
      <div className={`library-modal-body ${current ? 'has-detail' : ''}`}>
        <LibrarySidebar views={views} entries={all} active={active.id} onPick={setView} canFile={!!current && !busy} onNewCollection={name => { if (current && !tagsOf(current).includes(name)) void saveTags(current, [...tagsOf(current), name]); }}/>
        <div className="library-main">
          <div className="library-main-head"><strong>{active.label}</strong><small>{shown.length} {shown.length === 1 ? 'item' : 'items'}</small></div>
          {active.id === 'missing' && missing.length > 0 && <div className="library-banner" role="status"><span>{missing.length} file{missing.length === 1 ? ' is' : 's are'} missing (moved, or on another computer).</span><button disabled={busy} onClick={() => void run(relink)}>{busy ? 'Searching…' : 'Find them in a folder…'}</button></div>}
          <LibraryGrid entries={shown} media={media} selected={selected} missing={missingPaths} empty={empty} onSelect={entry => setSelected(selected === key(entry) ? null : key(entry))} onOpen={open}/>
        </div>
        {current && <Inspector key={key(current)} entry={current} pages={pagesFor(current)} tab={tab} onTab={setTab} busy={busy} onClose={() => setSelected(null)}
          onAdd={onAdd ? () => void run(async () => { await onAdd(current.kind === 'song' ? { kind: 'song', song: current.song } : { kind: 'media', media: current.media }); await loadServices(); setNotice('Added to the loaded service.'); }) : undefined}
          onEdit={current.kind === 'song' ? () => open(current) : undefined}
          onDelete={() => void remove(current)}/>}
      </div>
    </section>
  </Modal></div>
  </>;
}
