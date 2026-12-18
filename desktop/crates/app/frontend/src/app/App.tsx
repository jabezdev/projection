import { useCallback, useLayoutEffect, useRef } from 'react';
import { invoke } from '../api/tauri';
import { historyKey } from '../api/history';
import { useInputBindings, useKeyboardInput } from '../api/input';
import { useMusic } from '../api/playback';
import { MusicContext } from '../api/musicContext';
import { useEngine, type DisplayMode, type LayerCommand } from '../api/useEngine';
import { layerCommand } from '../columns/outputs/layerCommand';
import type { ServiceItem, SessionItem } from '../api/models';
import { defaultOutputConfig, useOutputState } from '../output/outputState';
import { OutputConfigContext } from '../output/preview';
import { useOutputsLoading, useOutputsShown } from '../output/useOutputs';
import { useServiceActions } from '../service/useServiceActions';
import { useConfirm } from '../modals/confirm/ConfirmDialog';
import { overlayOpen } from '../ui/overlayOpen';
import { useColumns } from '../columns/useColumns';
import ColumnDivider from '../columns/ColumnDivider';
import RundownColumn from '../columns/rundown/RundownColumn';
import LyricsColumn from '../columns/lyrics/LyricsColumn';
import { useLyricScroll } from '../columns/lyrics/useLyricScroll';
import OutputsColumn from '../columns/outputs/OutputsColumn';
import StartupNotices from './attention/StartupNotices';
import Toasts from './attention/Toasts';
import OnAirAnnouncer from './attention/OnAirAnnouncer';
import Dialogs from './dialogs/Dialogs';
import { useDialogs } from './dialogs/useDialogs';
import { useCatalog } from './useCatalog';
import { useShortcuts } from './useShortcuts';
import { useFirstRun } from '../modals/setup/useFirstRun';
import { useZoomKeys } from '../ui/display/useZoomKeys';
import type { Operator } from './operator';

export default function App() {
  const [outputConfig, setOutputConfig] = useOutputState('config', defaultOutputConfig);
  const { live, serviceRef, services, setServices, program, media, setMedia, issue, setError, run, persist, adopt, saveQueue } = useEngine();
  const { panesRef, panesStyle, divider } = useColumns();
  const bindings = useInputBindings();
  const music = useMusic();
  useKeyboardInput(bindings, setError);
  const outputsShown = useOutputsShown();
  const projectionShown = useOutputsShown('projection');
  const outputsLoading = useOutputsLoading();
  const [confirmDialog, confirm] = useConfirm();
  const catalog = useCatalog(setMedia, setServices);
  const actions = useServiceActions({ live, serviceRef, saveQueue, persist, adopt, activeItemId: program?.active_item_id, outputsShown, confirm });
  const operator: Operator = { live, program, serviceRef, saveQueue, media, outputsShown, run, actions, confirm, catalog };
  const dialogs = useDialogs(operator);
  const { streamRef, scrollToCue } = useLyricScroll();
  useZoomKeys();
  const { setHelp, setSetup } = dialogs;
  useShortcuts({ run, quickSearch: dialogs.openQuickSearch, bible: () => dialogs.setBible(true), help: () => setHelp({}) });
  useFirstRun(useCallback(() => setSetup(true), [setSetup]));

  const select = useCallback(async (item: SessionItem, index = 0) => { await invoke('cue', { itemId: item.id, index }); }, []);
  const cueFromRundown = (item: SessionItem, index = 0) => { requestAnimationFrame(() => scrollToCue(item.id, index)); return select(item, index); };
  const cueItem = useCallback((item: SessionItem, index = 0) => { void run(() => select(item, index)); }, [run, select]);
  const editRef = useRef<(itemId: string, change: (source: ServiceItem) => ServiceItem) => void>(() => {});
  useLayoutEffect(() => {
    editRef.current = (itemId, change) => void run(async () => {
      const service = serviceRef.current;
      const source = service?.items.find(i => i.id === itemId);
      if (service && source) await actions.saveItem(service.id, change(source), source);
    });
  });
  const editItem = useCallback((itemId: string, change: (source: ServiceItem) => ServiceItem) => editRef.current(itemId, change), []);
  const setDisplay = useCallback((value: DisplayMode) => void run(() => invoke('set_display', { display: value })), [run]);
  const sendLayer = useCallback((command: LayerCommand) => void run(() => layerCommand(command)), [run]);
  async function loadService(serviceId: string) {
    if (outputsShown && live && live.service.id !== serviceId && !(await confirm('The outputs are shown. Load another service? Its first item goes on air.', 'Load service'))) return false;
    await saveQueue.current; dialogs.setInsertion(null); await invoke('load_service', { serviceId });
    return true;
  }

  return <OutputConfigContext.Provider value={outputConfig}><MusicContext.Provider value={music}><div className="operator-shell" onKeyDown={event => {
    if (event.defaultPrevented || overlayOpen()) return;
    const key = historyKey(event);
    if (key) { event.preventDefault(); void run(() => actions.step(key === 'redo')); }
  }}>
    <div ref={panesRef} className="operator-panes" style={panesStyle} role="main" aria-label="PALTO control window">
      <RundownColumn live={live} pending={outputsLoading.projection} projectionShown={projectionShown} serviceRef={serviceRef} services={services} media={media} program={program} run={run} persist={persist} actions={actions}
        onInsert={(after, anchor) => void run(() => dialogs.openInsert(after, anchor))} onAddSection={dialogs.addSection}
        onOpenSettings={tab => dialogs.setSettings({ tab })} onOpenHelp={() => setHelp({})} onOpenSearch={() => void run(dialogs.openQuickSearch)} onOpenBible={() => dialogs.setBible(true)} onOpenThemes={() => dialogs.setThemes(true)}
        onLoadService={loadService} onEditService={itemId => void run(() => dialogs.openService(itemId))} onOpenLibrary={() => void run(dialogs.openLibrary)}
        onServicesChanged={catalog.refreshServices} confirm={confirm} onError={setError} onCue={cueFromRundown}/>
      <ColumnDivider index={0} columns={divider}/>
      <LyricsColumn streamRef={streamRef} items={live?.items} program={program} onSelect={cueItem} onEdit={editItem} onError={setError}/>
      <ColumnDivider index={1} columns={divider}/>
      <OutputsColumn display={program?.display || 'live'} cleared={program?.cleared} frozen={program?.frozen}
        stage={program?.stage} loading={outputsLoading} items={live?.items} media={media}
        onDisplay={setDisplay} onLayer={sendLayer} onError={setError}/>
    </div>
    <OnAirAnnouncer live={live} program={program}/>
    <StartupNotices onSettings={tab => dialogs.setSettings({ tab })} onError={setError}/>
    <Dialogs operator={operator} dialogs={dialogs} config={outputConfig} onConfig={setOutputConfig} bindings={bindings}/>
    <Toasts issue={issue} onDismissIssue={() => setError('')} onSettings={tab => dialogs.setSettings({ tab })}/>
    {confirmDialog}
  </div></MusicContext.Provider></OutputConfigContext.Provider>;
}
