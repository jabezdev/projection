import { useCallback } from 'react';
import { invoke } from '../api/tauri';
import { historyKey } from '../api/history';
import { useInputBindings, useKeyboardInput } from '../api/input';
import { useEngine, type DisplayMode, type LayerCommand } from '../api/useEngine';
import { layerCommand } from '../columns/outputs/layerCommand';
import type { SessionItem } from '../api/models';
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
import Notices from './Notices';
import Dialogs from './dialogs/Dialogs';
import { useDialogs } from './dialogs/useDialogs';
import { useCatalog } from './useCatalog';
import { useShortcuts } from './useShortcuts';
import type { Operator } from './operator';

export default function App() {
  const [outputConfig, setOutputConfig] = useOutputState('config', defaultOutputConfig);
  const { live, serviceRef, services, setServices, program, media, setMedia, error, setError, run, persist, adopt, saveQueue } = useEngine();
  const { panesRef, panesStyle, divider } = useColumns();
  const bindings = useInputBindings();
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
  useShortcuts({ run, quickSearch: dialogs.openQuickSearch, bible: () => dialogs.setBible(true) });

  const select = useCallback(async (item: SessionItem, index = 0) => { await invoke('cue', { itemId: item.id, index }); }, []);
  const cueFromRundown = (item: SessionItem, index = 0) => { requestAnimationFrame(() => scrollToCue(item.id, index)); return select(item, index); };
  const cueItem = useCallback((item: SessionItem, index = 0) => { void run(() => select(item, index)); }, [run, select]);
  const setDisplay = useCallback((value: DisplayMode) => void run(() => invoke('set_display', { display: value })), [run]);
  const sendLayer = useCallback((command: LayerCommand) => void run(() => layerCommand(command)), [run]);
  async function loadService(serviceId: string) {
    if (outputsShown && live && live.service.id !== serviceId && !(await confirm('The outputs are shown. Load another service? Its first item goes on air.', 'Load service'))) return false;
    await saveQueue.current; dialogs.setInsertion(null); await invoke('load_service', { serviceId });
    return true;
  }

  return <OutputConfigContext.Provider value={outputConfig}><div className="operator-shell" onKeyDown={event => {
    if (event.defaultPrevented || overlayOpen()) return;
    const key = historyKey(event);
    if (key) { event.preventDefault(); void run(() => actions.step(key === 'redo')); }
  }}>
    <Notices error={error} onDismissError={() => setError('')} onReviewSync={() => dialogs.setSettings({ tab: 'sync' })}/>
    <div ref={panesRef} className="operator-panes" style={panesStyle}>
      <RundownColumn live={live} pending={outputsLoading.projection} projectionShown={projectionShown} serviceRef={serviceRef} services={services} program={program} run={run} persist={persist} actions={actions}
        onInsert={(after, anchor) => void run(() => dialogs.openInsert(after, anchor))} onAddSection={dialogs.addSection}
        onOpenSettings={() => dialogs.setSettings({})} onOpenBible={() => dialogs.setBible(true)} onOpenThemes={() => dialogs.setThemes(true)} onPickTheme={dialogs.setThemePick}
        onLoadService={loadService} onEditService={itemId => void run(() => dialogs.openService(itemId))} onOpenLibrary={() => void run(dialogs.openLibrary)}
        onServicesChanged={catalog.refreshServices} confirm={confirm} onError={setError} onEditPart={dialogs.editPart} onCue={cueFromRundown}/>
      <ColumnDivider index={0} columns={divider}/>
      <LyricsColumn streamRef={streamRef} items={live?.items} program={program} onSelect={cueItem}/>
      <ColumnDivider index={1} columns={divider}/>
      <OutputsColumn display={program?.display || 'live'} cleared={program?.cleared} frozen={program?.frozen} canRestore={program?.can_restore}
        stage={program?.stage} loading={outputsLoading} activeItemId={program?.active_item_id} activeThemeId={live?.items.find(i => i.id === program?.active_item_id)?.theme_id}
        onPickTheme={dialogs.setThemePick} onDisplay={setDisplay} onLayer={sendLayer} onError={setError}/>
    </div>
    <Dialogs operator={operator} dialogs={dialogs} config={outputConfig} onConfig={setOutputConfig} bindings={bindings}/>
    {confirmDialog}
  </div></OutputConfigContext.Provider>;
}
