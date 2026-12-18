import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { Icon } from '../../ui/Icons';
import ActionMenu from '../../ui/ActionMenu';
import { invoke, isTauri } from '../../api/tauri';
import type { MediaFile, Service, Song } from '../../api/models';
import { searchLibrary, type SearchResult } from '../../library/search';
import Modal from '../../ui/modal/Modal';
import { key, tagsOf, titleOf, usesOf, type Entry } from './entries';
import { buildViews } from './views';
import LibrarySidebar from './LibrarySidebar';
import LibraryGrid from './LibraryGrid';
import Inspector from './inspector/Inspector';
import { Arrangement, Credits, Graphics, Slides } from './inspector/SongPages';
import { Info, Playback, Player } from './inspector/MediaPages';
import type { CropBox } from './inspector/ImageCrop';
import { Collections, UsedIn } from './inspector/SharedPages';
import WatchFoldersDialog from './WatchFolders';
import StockMediaDialog from './StockMediaDialog';
import { scanNotice, type WatchScan } from './watchScan';
import { useMediaJob, type JobStatus } from './mediaJob';

type MissingMedia = { path: string; title: string | null; services: string[] };
type Props = {
  songs: Song[];
  media: MediaFile[];
  onClose: () => void;
  onCatalogChanged: () => Promise<void>;
  onNewSong: () => void;
  onEditSong: (id: string) => void;
  onAdd?: (entry: SearchResult) => Promise<void>;
  confirm: (message: string, action: string) => Promise<boolean>;
};

export default function LibraryScreen({ songs, media: allMedia, onClose, onCatalogChanged, onNewSong, onEditSong, onAdd, confirm }: Props) {
  const [query, setQuery] = useState('');
  const [view, setView] = useState('all');
  const [sort, setSort] = useState<'name' | 'kind' | 'used'>('name');
  const [selected, setSelected] = useState<string | null>(null);
  const [tab, setTab] = useState('');
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState('');
  const [error, setError] = useState('');
  const [missing, setMissing] = useState<MissingMedia[]>([]);
  const [services, setServices] = useState<Service[]>([]);
  const [watching, setWatching] = useState(false);
  const [stockOpen, setStockOpen] = useState(false);
  const job = useMediaJob(finished);
  const media = useMemo(() => allMedia.filter(m => m.kind !== 'presentation'), [allMedia]);
  const loadServices = async () => setServices(await invoke<Service[]>('list_services'));
  useEffect(() => { if (isTauri()) void invoke<MissingMedia[]>('list_missing_media').then(setMissing).catch(() => {}); }, []);
  const onWatched = useRef(watched);
  useEffect(() => { onWatched.current = watched; });
  useEffect(() => { if (isTauri()) void invoke<WatchScan>('scan_watch_folders').then(scan => { if (scanNotice(scan)) void onWatched.current(scan); }).catch(() => {}); }, []);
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
  const shown = useMemo(() => {
    const filtered = searchLibrary(query, songs, media, Infinity).map(r => all.find(e => key(e) === (r.kind === 'song' ? `s${r.song.id}` : `m${r.media.id}`))!).filter(active.test);
    if (query.trim() || sort === 'name') return filtered;
    const rank = (e: Entry) => e.kind === 'song' ? '0' : e.media.kind;
    if (sort === 'kind') return [...filtered].sort((a, b) => rank(a).localeCompare(rank(b)) || titleOf(a).localeCompare(titleOf(b)));
    return [...filtered].sort((a, b) => usesOf(b, services).length - usesOf(a, services).length || titleOf(a).localeCompare(titleOf(b)));
  }, [query, songs, media, all, active, sort, services]);
  const current = all.find(e => key(e) === selected) ?? null;
  const collections = [...new Set(all.flatMap(tagsOf))].sort((a, b) => a.localeCompare(b));

  async function importFiles() {
    const imported = await invoke<MediaFile[]>('import_media_files');
    if (!imported.length) return;
    await onCatalogChanged();
    setNotice(`Imported ${imported.length} file${imported.length === 1 ? '' : 's'}.`);
    setSelected(`m${imported[0].id}`);
  }
  async function watched(scan: WatchScan) {
    if (scan.imported) await onCatalogChanged();
    setNotice(scanNotice(scan) || (scan.folders ? 'No new files in the watched folders.' : ''));
  }
  function finished(status: JobStatus) {
    if (status.error) setError(`${status.label}: ${status.error}`);
    else if (status.mediaId) { setNotice(`${status.label}: done. The new file is in the library.`); setSelected(`m${status.mediaId}`); }
    else if (status.cancelled) setNotice('Cancelled.');
    void onCatalogChanged();
  }
  async function rotate(m: MediaFile, quarterTurns: number) {
    const copy = await invoke<MediaFile>('rotate_image', { id: m.id, quarterTurns });
    await onCatalogChanged();
    setNotice(`Saved ${copy.title}.`);
    setSelected(`m${copy.id}`);
  }
  async function crop(m: MediaFile, box: CropBox) {
    const copy = await invoke<MediaFile>('crop_image', { id: m.id, ...box });
    await onCatalogChanged();
    setNotice(`Saved ${copy.title}.`);
    setSelected(`m${copy.id}`);
  }
  async function importOpenLyrics() {
    const result = await invoke<{ imported: Song[]; failed: string[] }>('import_openlyrics');
    if (result.imported.length) await onCatalogChanged();
    setNotice(result.imported.length ? `Imported ${result.imported.length} song${result.imported.length === 1 ? '' : 's'}.` : '');
    if (result.failed.length) setError(`Not imported: ${result.failed.join('; ')}`);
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
    if (entry.kind === 'song') return { Slides: <Slides song={entry.song} media={media}/>, Arrangement: <Arrangement song={entry.song}/>, Graphics: <Graphics song={entry.song}/>, Credits: <Credits song={entry.song}/>, ...shared };
    const m = entry.media;
    const lost = !!m.path && missingPaths.has(m.path);
    const info = <Info key={m.id} media={m} missing={lost} busy={busy} job={job} onRename={title => void saveMedia(m, { title })} onRotate={turns => void run(() => rotate(m, turns))} onCrop={box => void run(() => crop(m, box))}/>;
    if (m.kind === 'image') return { Preview: <Player media={m} missing={lost}/>, Info: info, ...shared };
    return { Player: <Player media={m} missing={lost}/>, Playback: <Playback key={m.id} media={m} busy={busy} job={job} missing={lost} onSave={defaults => void saveMedia(m, { defaults })}/>, Info: info, ...shared };
  }

  const open = (entry: Entry) => { if (entry.kind === 'song' && !busy) onEditSong(entry.song.id); };
  const empty = query.trim() ? 'Nothing matches. Song lyrics are searched too.' : view === 'all' ? 'Your library is empty. Create a song or import files.' : 'Nothing here yet.';
  return <Modal onDismiss={() => { if (!busy) onClose(); }}>
    <section className="library-modal" role="dialog" aria-modal="true" aria-label="Library">
      <header className="library-modal-head">
        <h2>Library</h2>
        <div className="library-search-box"><Icon name="search"/><input autoFocus aria-label="Search the library" placeholder="Search titles and lyrics…" value={query} onChange={e => setQuery(e.target.value)}/></div>
        <span className="grow"/>
        <ActionMenu label="Add to the library" className="primary-action" trigger={<><Icon name="plus"/>Add</>} disabled={busy}>
          <button role="menuitem" onClick={onNewSong}><Icon name="edit"/>New song</button>
          <button role="menuitem" disabled={!isTauri()} onClick={() => void run(importFiles)}><Icon name="import"/>Import files…</button>
          <button role="menuitem" disabled={!isTauri()} onClick={() => void run(importOpenLyrics)}><Icon name="import"/>Import OpenLyrics…</button>
          <button role="menuitem" disabled={!isTauri()} onClick={() => setWatching(true)}><Icon name="import"/>Watched folders…</button>
          <button role="menuitem" disabled={!isTauri()} onClick={() => setStockOpen(true)}><Icon name="search"/>Stock media…</button>
        </ActionMenu>
        <button className="icon-button" aria-label="Close library" disabled={busy} onClick={onClose}><Icon name="close"/></button>
      </header>
      {error && <p className="ui-error" role="alert">{error}</p>}
      {notice && <p className="library-notice" role="status">{notice}</p>}
      {job.status?.running && <div className="library-banner library-job" role="status"><span>{job.status.label} {Math.round(job.status.progress * 100)}%</span><button onClick={job.cancel}>Cancel</button></div>}
      <div className={`library-modal-body ${current ? 'has-detail' : ''}`}>
        <LibrarySidebar views={views} entries={all} active={active.id} onPick={setView} canFile={!!current && !busy} onNewCollection={name => { if (current && !tagsOf(current).includes(name)) void saveTags(current, [...tagsOf(current), name]); }}/>
        <div className="library-main">
          <div className="library-main-head"><strong>{active.label}</strong><small>{shown.length} {shown.length === 1 ? 'item' : 'items'}</small><span className="grow"/><select className="library-sort" aria-label="Sort library" value={sort} onChange={e => setSort(e.target.value as 'name' | 'kind' | 'used')}><option value="name">Sort: Name</option><option value="kind">Sort: Type</option><option value="used">Sort: Most used</option></select></div>
          {active.id === 'missing' && missing.length > 0 && <div className="library-banner" role="status"><span>{missing.length} file{missing.length === 1 ? ' is' : 's are'} missing (moved, or on another computer).</span><button disabled={busy} onClick={() => void run(relink)}>{busy ? 'Searching…' : 'Find them in a folder…'}</button></div>}
          <LibraryGrid entries={shown} media={media} selected={selected} missing={missingPaths} empty={empty} onSelect={entry => setSelected(selected === key(entry) ? null : key(entry))} onOpen={open}/>
        </div>
        {current && <Inspector key={key(current)} entry={current} pages={pagesFor(current)} tab={tab} onTab={setTab} busy={busy} onClose={() => setSelected(null)}
          onAdd={onAdd ? () => void run(async () => { await onAdd(current.kind === 'song' ? { kind: 'song', song: current.song } : { kind: 'media', media: current.media }); await loadServices(); setNotice('Added to the loaded service.'); }) : undefined}
          onEdit={current.kind === 'song' ? () => open(current) : undefined}
          onDelete={() => void remove(current)}/>}
      </div>
    </section>
    {watching && <WatchFoldersDialog onScanned={watched} onClose={() => setWatching(false)}/>}
    {stockOpen && <StockMediaDialog onImported={async item => { await onCatalogChanged(); setNotice(`Imported ${item.title} into the library.`); setSelected(`m${item.id}`); }} onClose={() => setStockOpen(false)}/>}
  </Modal>;
}
