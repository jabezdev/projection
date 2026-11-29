import LyricStream from './service/LyricStream';
import NowPlaying from './outputs/NowPlaying';
import OutputSettings from './settings/OutputSettings';
import OutputControls from './outputs/OutputControls';
import PartEditor, { type PartEdit } from './song/PartEditor';
import SessionPane from './service/SessionPane';
import { defaultOutputConfig, useOutputState } from './settings/outputState';
import { invoke, listen } from './api/tauri';
import type { UpdateState } from './settings/UpdateSettings';
import { useCallback, useEffect, useRef, useState } from 'react';
import SongEditor from './song/SongEditor';
import LibraryModal from './library/LibraryModal';
import QuickSearch from './library/QuickSearch';
import ControlsSettings from './settings/ControlsSettings';
import RemoteSettings from './settings/RemoteSettings';
import SyncSettings from './settings/SyncSettings';
import BibleSettings from './settings/BibleSettings';
import BibleDialog from './service/BibleDialog';
import { useSyncStatus } from './settings/useSyncStatus';
import { useConfirm } from './ui/ConfirmDialog';
import { useInputBindings, useKeyboardInput } from './api/input';
import { useOutputsLoading, useOutputsShown } from './outputs/useOutputs';
import ItemEditorModal from './service/ItemEditorModal';
import ServiceDetailsDialog from './service/ServiceDetailsDialog';
import PresentationEditor from './service/PresentationEditor';
import MiniLibrary, { type LibraryPick } from './library/MiniLibrary';
import { useServiceActions } from './service/useServiceActions';
import { historyKey } from './api/history';
import { OutputConfigContext } from './outputs/preview';
import { useColumns } from './ui/useColumns';
import { useEngine, type DisplayMode } from './api/useEngine';
import { Icon } from './ui/Icons';
import type { MediaFile, Service, ServiceItem, SessionItem, Song, SongVersion } from './api/models';
import { captureItem, headerItem, mediaItem, scriptureItem, songItem, textItem, withPartLyrics } from './service/serviceItems';
import { readPreference } from './api/bible';

type Destination = { serviceId: string; after: string | null };
type Insertion = Destination & { top: number; left: number; where: string };
const NO_ITEMS: SessionItem[] = [];

function App() {
  const [outputConfig, setOutputConfig] = useOutputState('config', defaultOutputConfig);
  const { live, serviceRef, services, setServices, program, media, setMedia, error, setError, run, persist, adopt, saveQueue } = useEngine();
  const { panesRef, panesStyle, resizeDivider } = useColumns();
  const bindings = useInputBindings();
  useKeyboardInput(bindings, setError);
  const outputsShown = useOutputsShown();
  const projectionShown = useOutputsShown('projection');
  const outputsLoading = useOutputsLoading();
  const [confirmDialog, confirm] = useConfirm();
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [updateReady, setUpdateReady] = useState<string | null>(null);
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void listen<UpdateState>('update:state', event => { if (event.payload.state === 'ready') setUpdateReady(event.payload.version); }).then(u => { unlisten = u; });
    return () => unlisten?.();
  }, []);
  const [syncStatus] = useSyncStatus();
  const [settingsTab, setSettingsTab] = useState<string | undefined>(undefined);
  const refreshRef = useRef<() => Promise<void>>(async () => {});
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let timer: number | undefined;
    void listen<string[]>('library:changed', () => { window.clearTimeout(timer); timer = window.setTimeout(() => void refreshRef.current().catch(() => {}), 400); }).then(u => { unlisten = u; });
    return () => { unlisten?.(); window.clearTimeout(timer); };
  }, []);
  const streamRef = useRef<HTMLDivElement>(null);
  const [library, setLibrary] = useState<Song[]>([]);
  const [libraryOpen, setLibraryOpen] = useState(false);
  const [editor, setEditor] = useState<{ song?: Song; destination?: Destination } | null>(null);
  const [partEditor, setPartEditor] = useState<(PartEdit & { original: ServiceItem; serviceId: string }) | null>(null);
  const [itemEditor, setItemEditor] = useState<{ item: ServiceItem; serviceId: string; creating?: Destination } | null>(null);
  const [details, setDetails] = useState<Service | null>(null);
  const [insertion, setInsertion] = useState<Insertion | null>(null);
  const [slides, setSlides] = useState<Destination | null>(null);
  const actions = useServiceActions({ live, serviceRef, saveQueue, persist, adopt, activeItemId: program?.active_item_id, outputsShown, confirm });
  const [quickSearch, setQuickSearch] = useState(false);
  const [bibleOpen, setBibleOpen] = useState(false);
  const display = program?.display || 'live';
  const scrollToCue = useCallback((id: string, index = 0) => {
    const stream = streamRef.current;
    const article = stream?.querySelector<HTMLElement>(`[data-item-id="${id}"]`);
    if (article) article.style.contentVisibility = 'visible';
    const target = article?.querySelector<HTMLElement>(`[data-step-index="${index}"]`) || article;
    if (!stream || !target) return;
    stream.scrollTo({ top: stream.scrollTop + target.getBoundingClientRect().top - stream.getBoundingClientRect().top - (stream.clientHeight - target.clientHeight) / 2, behavior: 'instant' });
    if (article) requestAnimationFrame(() => { article.style.contentVisibility = ''; });
  }, []);
  useEffect(() => {
    const stream = streamRef.current;
    if (!stream) return;
    const observer = new ResizeObserver(() => stream.style.setProperty('--stream-height', `${stream.clientHeight}px`));
    observer.observe(stream);
    return () => observer.disconnect();
  }, []);
  async function editPart(itemId: string, occurrence: number, lyrics: string) {
    const original = partEditor?.original;
    const versionId = live?.items.find(i => i.id === itemId)?.song?.version_id;
    if (!partEditor || !original || original.content.kind !== 'song' || !versionId) throw new Error('The song changed. Reopen its part editor.');
    const version = await invoke<SongVersion>('get_song_version', { id: versionId });
    return actions.saveItem(partEditor.serviceId, { ...original, content: { ...withPartLyrics(original.content, version, occurrence, lyrics), kind: 'song' } }, original);
  }
  const select = useCallback(async (item: SessionItem, index = 0) => { await invoke('cue', { itemId: item.id, index }); }, []);
  const selectFromSchedule = (item: SessionItem, index = 0) => { requestAnimationFrame(() => scrollToCue(item.id, index)); return select(item, index); };
  const cueItem = useCallback((item: SessionItem, index = 0) => { void run(() => select(item, index)); }, [run, select]);
  const setDisplay = useCallback((value: DisplayMode) => void run(() => invoke('set_display', { display: value })), [run]);
  async function refreshCatalog() { const [songs, assets] = await Promise.all([invoke<Song[]>('list_songs'), invoke<MediaFile[]>('list_media')]); setLibrary(songs); setMedia(assets); }
  async function openLibrary() { await refreshCatalog(); setLibraryOpen(true); }
  async function openService(itemId?: string) {
    await refreshCatalog();
    const service = serviceRef.current;
    if (!service) return;
    if (!itemId) { setDetails(structuredClone(service)); return; }
    const item = service.items.find(i => i.id === itemId);
    if (item) setItemEditor({ item: structuredClone(item), serviceId: service.id });
  }
  async function openInsert(after: string | null, anchor: HTMLElement) {
    const service = serviceRef.current;
    if (!service) return;
    const box = anchor.getBoundingClientRect();
    const where = after === service.items.at(-1)?.id ? 'At the end of the service' : after ? `After “${live?.items.find(i => i.id === after)?.title || 'item'}”` : 'At the top of the service';
    await refreshCatalog();
    if (serviceRef.current?.id !== service.id) return;
    setInsertion({ serviceId: service.id, after, where, top: Math.max(12, Math.min(box.bottom + 4, window.innerHeight - 520)), left: Math.max(12, Math.min(box.left, window.innerWidth - 580)) });
  }
  async function addSection(after: string | null) {
    const service = serviceRef.current;
    if (!service) return;
    const item = headerItem('New section');
    setItemEditor({ item, serviceId: service.id, creating: { serviceId: service.id, after } });
  }
  async function pick(choice: LibraryPick, destination: Destination) {
    if (choice.kind === 'song' || choice.kind === 'media') {
      await actions.insert(destination.serviceId, [choice.kind === 'song' ? songItem(choice.song) : mediaItem(choice.media)], destination.after);
      setInsertion(null);
      return;
    }
    const preference = readPreference();
    const item = choice.kind === 'text' ? textItem() : choice.kind === 'scripture' ? scriptureItem('', preference.translation, preference.parallel) : captureItem(choice.source);
    setInsertion(null);
    setItemEditor({ item, serviceId: destination.serviceId, creating: destination });
  }
  async function refreshServices() { setServices(await invoke<Service[]>('list_services')); }
  useEffect(() => { refreshRef.current = async () => { await Promise.all([refreshServices(), refreshCatalog()]); }; });
  async function loadService(serviceId: string) {
    if (outputsShown && live && live.service.id !== serviceId && !(await confirm('The outputs are shown. Load another service? Its first item goes on air.', 'Load service'))) return false;
    await saveQueue.current; setInsertion(null); await invoke('load_service', { serviceId });
    return true;
  }
  async function editLibrarySong(id: string) { setEditor({ song: await invoke<Song>('get_song', { id }) }); }
  async function openQuickSearch() { if (document.querySelector('[role=dialog], [role=alertdialog], [role=menu]')) return; await refreshCatalog(); setQuickSearch(true); }
  const openQuickSearchRef = useRef(openQuickSearch);
  useEffect(() => { openQuickSearchRef.current = openQuickSearch; });
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.defaultPrevented || document.querySelector('[role=dialog], [role=alertdialog], [role=menu]')) return;
      if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key.toLowerCase() === 'k') { event.preventDefault(); void run(() => openQuickSearchRef.current()); }
      if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key.toLowerCase() === 'b') { event.preventDefault(); setBibleOpen(true); }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [run]);
  async function addMedia(item: MediaFile) { const current = serviceRef.current; if (!current) throw new Error('Select a service first.'); await actions.insert(current.id, [mediaItem(item)], current.items.at(-1)?.id ?? null); }
  async function addSong(song: Song) {
    const current = serviceRef.current;
    if (!current) throw new Error('Create or select a service first.');
    await actions.insert(current.id, [songItem(song)], current.items.at(-1)?.id ?? null);
  }
  return <OutputConfigContext.Provider value={outputConfig}><div className="operator-shell" onKeyDown={event => { if (event.defaultPrevented || document.querySelector('[role=dialog], [role=alertdialog], [role=menu]')) return; const key = historyKey(event); if (key) { event.preventDefault(); void run(() => actions.step(key === 'redo')); } }}>

    {updateReady && <div role="status" className="ui-notice">PALTO {updateReady} is ready to install: Settings → System.<button aria-label="Dismiss update notice" onClick={() => setUpdateReady(null)}><Icon name="close"/></button></div>}
    {!!syncStatus?.conflicts && <div role="status" className="ui-notice">{syncStatus.conflicts} change{syncStatus.conflicts > 1 ? 's were' : ' was'} made here and online at the same time.<button onClick={() => { setSettingsTab('sync'); setSettingsOpen(true); }}>Review</button></div>}
    {error && <div role="alert" className="ui-error">{error}<button aria-label="Dismiss error" onClick={() => setError('')}><Icon name="close"/></button></div>}
    <div ref={panesRef} className="operator-panes" style={panesStyle}>
      <SessionPane live={live} pending={outputsLoading.projection} projectionShown={projectionShown} serviceRef={serviceRef} services={services} program={program} run={run} persist={persist} actions={actions} onInsert={(after, anchor) => void run(() => openInsert(after, anchor))} onAddSection={after => void run(() => addSection(after))}
        onOpenSettings={() => setSettingsOpen(true)} onOpenBible={() => setBibleOpen(true)}
        onLoadService={loadService} onEditService={itemId => void run(() => openService(itemId))} onOpenLibrary={() => void run(openLibrary)}
        onServicesChanged={refreshServices} confirm={confirm} onError={setError} onEditPart={part => { const service = serviceRef.current; const item = service?.items.find(i => i.id === part.itemId); if (service && item) setPartEditor({ ...part, original: structuredClone(item), serviceId: service.id }); }}
        onCue={selectFromSchedule}/>
      {resizeDivider(0)}
      <section className="lyrics-pane" aria-label="Continuous lyrics"><div ref={streamRef} className="pane-scroll lyric-stream">
        <LyricStream items={live?.items} activeId={program?.active_item_id} activeStep={program?.active_step_index} onSelect={cueItem}/>
      </div><NowPlaying items={live?.items ?? NO_ITEMS} nextItemId={program?.next_item_id}/></section>
      {resizeDivider(1)}
      <OutputControls display={display} stage={program?.stage} loading={outputsLoading} onDisplay={setDisplay} onError={setError}/>
    </div>
    {settingsOpen && <OutputSettings config={outputConfig} onChange={setOutputConfig} initialTab={settingsTab} onClose={() => { setSettingsOpen(false); setSettingsTab(undefined); }} extraTabs={[{ id: 'controls', label: 'Controls', content: <ControlsSettings bindings={bindings}/> }, { id: 'remote', label: 'Remote', content: <RemoteSettings/> }, { id: 'bible', label: 'Bible', content: <BibleSettings/> }, { id: 'sync', label: 'Cloud sync', content: <SyncSettings/> }]}/>}
    {partEditor && <PartEditor part={partEditor} onClose={() => setPartEditor(null)} onSave={part => run(async () => { await editPart(part.itemId, part.occurrence, part.lyrics); setPartEditor(null); })}/>}
    {editor && <SongEditor backgrounds={media} song={editor.song} heading={editor.song ? 'Library song' : 'New library song'} onClose={() => setEditor(null)} onStepped={refreshCatalog} onSave={async song => {
      const saved = await invoke<Song>(editor.song ? 'update_song' : 'create_song', { song: editor.song ? { ...song, id: editor.song.id } : song });
      setEditor({ ...editor, song: saved });
      await refreshCatalog();
      if (editor.destination) await actions.insert(editor.destination.serviceId, [songItem(saved)], editor.destination.after);
      setEditor(null);
    }}/>}
    {itemEditor && <ItemEditorModal key={itemEditor.item.id} isNew={!!itemEditor.creating} item={itemEditor.item} songs={library} media={media} activeItemId={outputsShown ? program?.active_item_id : null} onClose={() => setItemEditor(null)} onSave={async item => {
      if (itemEditor.creating) await actions.insert(itemEditor.serviceId, [item], itemEditor.creating.after);
      else await actions.saveItem(itemEditor.serviceId, item, itemEditor.item);
      setItemEditor(null);
    }}/>}
    {details && <ServiceDetailsDialog service={details} onClose={() => setDetails(null)} onSave={async patch => {
      await actions.change(details.id, current => {
        const next = { ...current };
        for (const field of ['title', 'scheduledAtMs', 'leader', 'notes'] as const) {
          if (patch[field] === details[field]) continue;
          if (current[field] !== details[field] && current[field] !== patch[field]) throw new Error(`The service's ${field} changed while you were editing. Reopen its details.`);
          Object.assign(next, { [field]: patch[field] });
        }
        return next;
      }, 'Service details saved');
      setDetails(null);
    }}/>}
    {insertion && <MiniLibrary top={insertion.top} left={insertion.left} where={insertion.where} songs={library} media={media} onClose={() => setInsertion(null)} onPick={choice => pick(choice, insertion)} onImport={async () => { await invoke('import_media_files'); await refreshCatalog(); }} onSlides={() => { setSlides(insertion); setInsertion(null); }} onNewSong={() => { setEditor({ destination: insertion }); setInsertion(null); }}/>}
    {slides && <PresentationEditor images={media} onClose={() => setSlides(null)} onSave={async item => { await actions.insert(slides.serviceId, [item], slides.after); setSlides(null); }}/>}
    {quickSearch && <QuickSearch songs={library} media={media} canAdd={!!live} onClose={() => setQuickSearch(false)} onAdd={result => result.kind === 'song' ? addSong(result.song) : addMedia(result.media)}/>}
    {libraryOpen && <div hidden={!!editor}><LibraryModal songs={library} media={media} confirm={confirm} onClose={() => setLibraryOpen(false)} onCatalogChanged={refreshCatalog} onNewSong={() => setEditor({})} onEditSong={id => void run(() => editLibrarySong(id))} onAdd={live ? result => result.kind === 'song' ? addSong(result.song) : addMedia(result.media) : undefined}/></div>}

    {bibleOpen && <BibleDialog service={live?.service ?? null} onClose={() => setBibleOpen(false)} onAdd={async (item, show) => {
      const current = serviceRef.current;
      if (!current) throw new Error('Load a service first.');
      const after = show && program?.active_item_id && current.items.some(i => i.id === program.active_item_id) ? program.active_item_id : current.items.at(-1)?.id ?? null;
      await actions.insert(current.id, [item], after);
      if (show) await invoke('cue', { itemId: item.id, index: 0 });
    }}/>}
    {confirmDialog}
  </div></OutputConfigContext.Provider>;
}
export default App;
