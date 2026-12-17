import { useEffect, useMemo, useRef, useState, type DragEvent, type MutableRefObject } from 'react';
import { useHandlers } from '../../ui/useHandlers';
import { Icon } from '../../ui/Icons';
import { invoke } from '../../api/tauri';
import type { LiveService, MediaFile, Service, ServiceTemplate, SessionItem } from '../../api/models';
import type { ProgramState } from '../../api/useEngine';
import type { useServiceActions } from '../../service/useServiceActions';
import { sectionsOf } from '../../service/templates';
import ServiceMenu from './service-menu/ServiceMenu';
import RundownToolbar from './RundownToolbar';
import RundownGroup from './RundownGroup';
import RundownEmpty from './RundownEmpty';
import InsertGap from './InsertGap';
import SessionFooter from './SessionFooter';
import SyncButton from './status/SyncButton';
import QuickPanel, { type Target } from './quick/QuickPanel';
import { withWords, type Part } from './quick/quickEdit';
import RemoveSectionDialog, { type Removal } from './RemoveSectionDialog';
import { useCollapsed } from './useCollapsed';
import { useRundownDrag } from './useRundownDrag';
import { usePaneWidth } from './usePaneWidth';
import { useScrolling } from './useScrolling';
import { cueStatus, groupRundown } from './rundown';
import { runCommand } from '../../api/running';
import PaceStrip from './status/PaceStrip';
import { usePace, useRunPlan } from './useRunPlan';

type Props = {
  live: LiveService | null;
  pending?: boolean;
  projectionShown: boolean;
  serviceRef: MutableRefObject<Service | null>;
  services: Service[];
  media: MediaFile[];
  program: ProgramState | null;
  run: (work: () => Promise<unknown>) => Promise<void>;
  persist: (service: Service) => Promise<void>;
  actions: ReturnType<typeof useServiceActions>;
  onInsert: (after: string | null, anchor: HTMLElement) => void;
  onAddSection: (after: string | null) => void;
  onOpenSettings: (tab?: string) => void;
  onOpenSearch: () => void;
  onOpenBible: () => void;
  onOpenThemes: () => void;
  onLoadService: (serviceId: string) => Promise<boolean>;
  onEditService: (itemId?: string) => void;
  onOpenLibrary: () => void;
  onPrint: () => void;
  onQuickText: () => void;
  onServicesChanged: () => Promise<void>;
  confirm: (message: string, action: string) => Promise<boolean>;
  onError: (message: string) => void;
  onCue: (item: SessionItem, index?: number) => Promise<unknown>;
};

const anchorFor = (root: HTMLElement | null, id: string | null | undefined) => [...(root?.querySelectorAll<HTMLElement>('[data-rundown-item]') ?? [])].find(element => element.dataset.rundownItem === id);

export default function RundownColumn({ live, pending, projectionShown, serviceRef, services, media, program, run, persist, actions, onInsert, onAddSection, onOpenSettings, onOpenSearch, onOpenBible, onOpenThemes, onLoadService, onEditService, onOpenLibrary, onPrint, onQuickText, onServicesChanged, confirm, onError, onCue }: Props) {
  const [collapsed, setCollapsed] = useCollapsed();
  const [removing, setRemoving] = useState<Removal | null>(null);
  const [templates, setTemplates] = useState<ServiceTemplate[]>([]);
  const [picked, setPicked] = useState<Target | null>(null);
  const [quickOpen, setQuickOpen] = useState(true);
  const pane = useRef<HTMLElement>(null);
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => { void invoke<ServiceTemplate[]>('list_templates').then(setTemplates, () => {}); }, [live?.service.id]);
  usePaneWidth(pane);
  useScrolling(list);
  const items = live?.service.items ?? [];
  const sections = sectionsOf(items);
  const groups = groupRundown(live?.items ?? []);
  const sources = new Map(items.map(item => [item.id, item]));
  const target = picked && live?.items.some(item => item.id === picked.itemId) ? picked : null;
  const status = useMemo(() => cueStatus(projectionShown, !!pending, program?.display, !!program?.frozen), [projectionShown, pending, program?.display, program?.frozen]);
  const drag = useRundownDrag(groups, sections);
  const { slots, bySlot } = useRunPlan(live);
  const pace = usePace(slots, program?.active_item_id, program?.active_since_ms, projectionShown);
  const shownIds = useMemo(() => new Set(program?.shown_item_ids ?? []), [program?.shown_item_ids]);
  const lastShown = program?.shown_item_ids?.at(-1) ?? null;
  const leftOffId = lastShown && lastShown !== program?.active_item_id ? lastShown : null;
  const { dragged, drop, draggedSection } = drag;

  function remove(id: string) {
    const current = serviceRef.current;
    const section = current && sectionsOf(current.items).find(section => section.header.id === id);
    if (section && section.end > section.start + 1) setRemoving({ id, title: section.header.title || 'Section', count: section.end - section.start - 1 });
    else void run(() => actions.remove(id));
  }
  function sourceOf(id: string) {
    const service = serviceRef.current;
    const source = service?.items.find(item => item.id === id);
    if (!service || !source) throw new Error('This item changed. Try again.');
    return { service, source };
  }
  const applyWords = (item: SessionItem, part: Part, text: string) => run(async () => {
    const { service, source } = sourceOf(item.id);
    await actions.saveItem(service.id, await withWords(source, item, part, text), source);
  });
  function moveTarget(id: string, direction: -1 | 1, currentItems = items, headers = currentItems === items ? sections : sectionsOf(currentItems)) {
    const index = currentItems.findIndex(item => item.id === id);
    const sectionIndex = headers.findIndex(section => section.header.id === id);
    return currentItems[index]?.content.kind === 'header' ? headers[sectionIndex + direction]?.header : currentItems[index + direction];
  }
  function moveBy(id: string, direction: -1 | 1) {
    const target = moveTarget(id, direction, serviceRef.current?.items ?? []);
    if (target) void run(() => actions.move(id, target.id, direction < 0));
  }
  const handlers = useHandlers({
    cue: (item: SessionItem, index?: number) => void run(() => onCue(item, index)),
    edit: (id: string) => onEditService(id),
    select: (itemId: string, index: number) => { setPicked({ itemId, index }); setQuickOpen(true); },
    setBackground: (id: string, background: string | undefined) => void run(async () => {
      const { service, source } = sourceOf(id);
      const next = { ...source, background };
      if (background === undefined) delete next.background;
      await actions.saveItem(service.id, next, source);
    }),
    insertAfter: (id: string) => {
      const anchor = anchorFor(list.current, id);
      if (anchor) onInsert(id, anchor);
    },
    moveBy,
    duplicate: (id: string) => void run(() => actions.duplicate(id)),
    remove,
    dragStart: (id: string, event: DragEvent) => { drag.setDragged(id); event.dataTransfer.setData('text/plain', id); event.dataTransfer.effectAllowed = 'move'; },
    dragEnd: drag.finish,
    dragOver: (id: string, event: DragEvent<HTMLElement>) => { if (!dragged) return; event.preventDefault(); event.stopPropagation(); drag.dropAt(drag.destination(id, event)); },
    drop: (id: string, event: DragEvent<HTMLElement>) => {
      event.preventDefault(); event.stopPropagation();
      const target = drag.destination(id, event);
      if (dragged && target) void run(() => actions.move(dragged, target.id, target.before));
      drag.finish();
    },
  });
  const gap = (after: string | null, itemOnly = false) => <InsertGap dragging={!!dragged} disabled={actions.busy || !!dragged} itemOnly={itemOnly}
    onInsert={anchor => onInsert(after, anchor)} onSection={() => onAddSection(after)}
    label={after ? `Insert after ${live?.items.find(item => item.id === after)?.title || 'this item'}` : 'Insert at the top'}/>;

  return <section ref={pane} className="session-pane rundown-pane" aria-label="Service rundown">
    <header className="rundown-head">
      <ServiceMenu live={live} services={services} persist={persist} onLoad={onLoadService} onEdit={() => onEditService()} onPrint={onPrint} onListChanged={onServicesChanged} confirm={confirm} onError={onError}
        tools={<><SyncButton onSettings={() => onOpenSettings('sync')}/><button className="header-status" aria-label="Open settings" title="Settings" onClick={() => onOpenSettings()}><Icon name="settings"/></button></>}
        actions={live && <RundownToolbar lastId={items.at(-1)?.id ?? null} sections={sections} templates={templates} busy={actions.busy} history={actions.history}
          onInsert={onInsert} onAddSection={onAddSection} onLoadTemplates={() => void run(async () => setTemplates(await invoke<ServiceTemplate[]>('list_templates')))}
          onAddPart={(template, partId) => void run(() => actions.addPart(template, partId))} onStep={redo => void run(() => actions.step(redo))}
          onCollapse={setCollapsed} onRemoveEmpty={() => void run(actions.removeEmpty)} onQuickText={onQuickText}
          canReset={!!program?.shown_item_ids?.length} onResetProgress={() => void run(() => runCommand({ type: 'reset_progress' }))}/>}/>
    </header>
    <div className="rundown-scroll-frame">
      <div tabIndex={0} ref={list} className="pane-scroll run-list" aria-label="Service items"
        onDragOver={event => { if (dragged) event.preventDefault(); }}
        onDrop={event => { event.preventDefault(); if (dragged && drop) void run(() => actions.move(dragged, drop.id, drop.before)); drag.finish(); }}
        onDragLeave={event => { if (!(event.relatedTarget instanceof Node) || !event.currentTarget.contains(event.relatedTarget)) drag.setDrop(null); }}>
        {(!live || !items.length) && <RundownEmpty loaded={!!live} onInsert={anchor => onInsert(null, anchor)}/>}
        {live && items.length > 0 && gap(null)}
        {groups.map(group => <RundownGroup key={group.section?.id ?? 'loose'} group={group} hidden={group.section ? collapsed.has(group.section.id) : false}
          program={program} status={status} busy={actions.busy} sources={sources} media={media} target={target} drag={drag} handlers={handlers}
          canMove={(id, direction) => !!moveTarget(id, direction)} gap={gap} onToggle={hide => group.section && setCollapsed(group.section.id, hide)} onInsert={onInsert}
          plan={bySlot} shown={shownIds} leftOffId={leftOffId}/>)}
      </div>
    </div>
    {dragged && <div className="rundown-drag-notice" role="status">{draggedSection ? `Moving section and ${draggedSection.end - draggedSection.start - 1} items together` : 'Drop between items to reorder'}</div>}
    {actions.notice && <div className="schedule-notice" role="status"><span>{actions.notice}</span>{actions.history.undo && <button disabled={actions.busy} onClick={() => void run(() => actions.step(false))}>Undo</button>}</div>}
    {slots && pace && <PaceStrip pace={pace} slots={slots}/>}
    <SessionFooter onOpenLibrary={onOpenLibrary} onOpenBible={onOpenBible} onOpenThemes={onOpenThemes} onOpenSearch={onOpenSearch}/>
    {live && quickOpen && <QuickPanel live={live} program={program} target={target} onTarget={setPicked} onApply={applyWords} onCue={(item, index) => handlers.cue(item, index)} onEdit={onEditService} onClose={() => { setPicked(null); setQuickOpen(false); }}/>}
    {removing && <RemoveSectionDialog removal={removing} onClose={() => setRemoving(null)} onRemove={withItems => void run(() => withItems ? actions.remove(removing.id, true) : actions.remove(removing.id))}/>}
  </section>;
}
