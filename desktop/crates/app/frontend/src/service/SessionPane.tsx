import { useEffect, useMemo, useRef, useState, type DragEvent, type MutableRefObject } from 'react';
import { Icon } from '../ui/Icons';
import ActionMenu from '../ui/ActionMenu';
import { useHandlers } from '../ui/useHandlers';
import { invoke } from '../api/tauri';
import type { LiveService, Service, ServiceTemplate, SessionItem } from '../api/models';
import type { ProgramState } from '../api/useEngine';
import ServiceMenu from './ServiceMenu';
import HistoryButtons from '../ui/HistoryButtons';
import { useCollapsed } from './useCollapsed';
import { sectionsOf } from './templates';
import type { useServiceActions } from './useServiceActions';
import type { PartEdit } from '../song/PartEditor';
import RundownItem from './RundownItem';
import RunTools from './RunTools';
import { dragPropsFor } from './runHandlers';
import { cueStatus, groupRundown } from './rundown';
import './rundown.css';

type Props = {
  live: LiveService | null;
  pending?: boolean;
  projectionShown: boolean;
  serviceRef: MutableRefObject<Service | null>;
  services: Service[];
  program: ProgramState | null;
  run: (work: () => Promise<unknown>) => Promise<void>;
  persist: (service: Service) => Promise<void>;
  actions: ReturnType<typeof useServiceActions>;
  onInsert: (after: string | null, anchor: HTMLElement) => void;
  onAddSection: (after: string | null) => void;
  onOpenSettings: () => void;
  onOpenBible: () => void;
  onLoadService: (serviceId: string) => Promise<boolean>;
  onEditService: (itemId?: string) => void;
  onOpenLibrary: () => void;
  onServicesChanged: () => Promise<void>;
  confirm: (message: string, action: string) => Promise<boolean>;
  onError: (message: string) => void;
  onEditPart: (part: PartEdit) => void;
  onCue: (item: SessionItem, index?: number) => Promise<unknown>;
};

export default function SessionPane({ live, pending, projectionShown, serviceRef, services, program, run, persist, actions, onInsert, onAddSection, onOpenSettings, onOpenBible, onLoadService, onEditService, onOpenLibrary, onServicesChanged, confirm, onError, onEditPart, onCue }: Props) {
  const [collapsed, setCollapsed] = useCollapsed();
  const [dragged, setDragged] = useState<string | null>(null);
  const [drop, setDrop] = useState<{ id: string; before: boolean } | null>(null);
  const [removing, setRemoving] = useState<{ id: string; title: string; count: number } | null>(null);
  const [templates, setTemplates] = useState<ServiceTemplate[]>([]);
  const [currentVisible, setCurrentVisible] = useState(true);
  const pane = useRef<HTMLElement>(null);
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => { void invoke<ServiceTemplate[]>('list_templates').then(setTemplates, () => {}); }, [live?.service.id]);
  useEffect(() => {
    const element = pane.current;
    if (!element) return;
    const observer = new ResizeObserver(([entry]) => {
      element.dataset.compact = String(entry.contentRect.width < 340);
      element.dataset.narrow = String(entry.contentRect.width < 250);
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  const activeId = program?.active_item_id;
  const items = live?.service.items ?? [];
  const sections = sectionsOf(items);
  const groups = groupRundown(live?.items ?? []);
  const sources = new Map(items.map(item => [item.id, item]));
  const numbers = new Map(items.filter(item => item.content.kind !== 'header').map((item, index) => [item.id, index + 1]));
  const status = useMemo(() => cueStatus(projectionShown, !!pending, program?.display), [projectionShown, pending, program?.display]);
  const activeItem = live?.items.find(item => item.id === activeId);
  const present = new Set(sections.map(section => section.header.title));
  const missingParts = templates.flatMap(template => template.parts.filter(part => !present.has(part.title)).map(part => ({ template, part })));
  const draggedSection = sections.find(section => section.header.id === dragged);
  useEffect(() => {
    const root = list.current;
    const current = root?.querySelector<HTMLElement>('[data-current-anchor]');
    if (!root || !current) return;
    const observer = new IntersectionObserver(([entry]) => setCurrentVisible(entry.isIntersecting && entry.intersectionRatio >= .8), { root, threshold: [0, .8, 1] });
    observer.observe(current);
    return () => observer.disconnect();
  }, [activeId, live, collapsed]);

  function jumpToCurrent() {
    const group = groups.find(group => group.items.some(item => item.id === activeId));
    if (group?.section) setCollapsed(group.section.id, false);
    requestAnimationFrame(() => {
      const current = [...(list.current?.querySelectorAll<HTMLElement>('[data-rundown-item]') ?? [])].find(element => element.dataset.rundownItem === activeId);
      current?.scrollIntoView({ block: 'center', behavior: 'smooth' });
    });
  }
  function destination(id: string, event: DragEvent<HTMLElement>) {
    if (!dragged) return null;
    if (draggedSection) {
      const group = groups.find(group => group.section?.id === id || group.items.some(item => item.id === id));
      if (!group?.section || group.section.id === dragged) return null;
      const box = event.currentTarget.closest('.run-group')!.getBoundingClientRect();
      return { id: group.section.id, before: event.clientY < box.top + box.height / 2 };
    }
    if (dragged === id) return null;
    const box = event.currentTarget.getBoundingClientRect();
    return { id, before: event.clientY < box.top + box.height / 2 };
  }
  const finishDrag = () => { setDragged(null); setDrop(null); };
  const dropAt = (next: { id: string; before: boolean } | null) => setDrop(old => old?.id === next?.id && old?.before === next?.before ? old : next);
  const dropClass = (id: string) => !draggedSection && drop?.id === id ? (drop.before ? ' drop-above' : ' drop-below') : '';
  const gap = (after: string | null) => <div className={`schedule-gap${dragged ? ' is-dragging' : ''}`}><button data-rundown-insert="" disabled={actions.busy || !!dragged} aria-label={after ? `Insert after ${live?.items.find(item => item.id === after)?.title || 'this item'}` : 'Insert at the top'} onClick={event => onInsert(after, event.currentTarget)}><Icon name="plus"/><span>Insert here</span></button></div>;
  function remove(id: string) {
    const current = serviceRef.current;
    const section = current && sectionsOf(current.items).find(section => section.header.id === id);
    if (section && section.end > section.start + 1) setRemoving({ id, title: section.header.title || 'Section', count: section.end - section.start - 1 });
    else void run(() => actions.remove(id));
  }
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
    editPart: (part: PartEdit) => onEditPart(part),
    insertAfter: (id: string) => {
      const anchor = [...(list.current?.querySelectorAll<HTMLElement>('[data-rundown-item]') ?? [])].find(element => element.dataset.rundownItem === id);
      if (anchor) onInsert(id, anchor);
    },
    moveBy,
    duplicate: (id: string) => void run(() => actions.duplicate(id)),
    remove,
    dragStart: (id: string, event: DragEvent) => { setDragged(id); event.dataTransfer.setData('text/plain', id); event.dataTransfer.effectAllowed = 'move'; },
    dragEnd: finishDrag,
    dragOver: (id: string, event: DragEvent<HTMLElement>) => { if (!dragged) return; event.preventDefault(); event.stopPropagation(); dropAt(destination(id, event)); },
    drop: (id: string, event: DragEvent<HTMLElement>) => {
      event.preventDefault(); event.stopPropagation();
      const target = destination(id, event);
      if (dragged && target) void run(() => actions.move(dragged, target.id, target.before));
      finishDrag();
    },
  });
  const sectionDrag = (id: string) => dragPropsFor(id, actions.busy, handlers);

  return <section ref={pane} className="session-pane rundown-pane" aria-label="Service rundown">
    <ServiceMenu live={live} services={services} persist={persist} onLoad={onLoadService} onEdit={() => onEditService()} onListChanged={onServicesChanged} confirm={confirm} onError={onError}/>
    {live &&
      <div className="rundown-toolbar">
        <div className="rundown-build"><button className="rundown-add" data-rundown-insert="" disabled={actions.busy} onClick={event => onInsert(items.at(-1)?.id ?? null, event.currentTarget)}><Icon name="plus"/>Add item</button>
          <ActionMenu label="Add a section or template part" disabled={actions.busy} onOpen={() => void run(async () => setTemplates(await invoke<ServiceTemplate[]>('list_templates')))} className="rundown-section-add" trigger={<><Icon name="template"/><span>Section</span><Icon name="chevron"/></>}>
            <button role="menuitem" onClick={() => onAddSection(items.at(-1)?.id ?? null)}><Icon name="plus"/>New section</button>
            {missingParts.length > 0 && <div role="group" aria-label="Template parts">{missingParts.map(({ template, part }) => <button key={`${template.id}|${part.id}`} role="menuitem" onClick={() => void run(() => actions.addPart(template, part.id))}><span>{part.title}<small>{template.name}</small></span></button>)}</div>}
          </ActionMenu>
        </div>
        <small className="rundown-count">{numbers.size} items</small>
        <div className="rundown-history"><HistoryButtons history={actions.history} busy={actions.busy} onStep={redo => void run(() => actions.step(redo))}/>
          <ActionMenu label="Rundown options" disabled={actions.busy}>
            <button role="menuitem" disabled={!sections.length} onClick={() => setCollapsed(sections.map(section => section.header.id), true)}>Collapse all sections</button>
            <button role="menuitem" disabled={!sections.length} onClick={() => setCollapsed(sections.map(section => section.header.id), false)}>Expand all sections</button>
            <button role="menuitem" disabled={!sections.some(section => section.end === section.start + 1)} onClick={() => void run(actions.removeEmpty)}>Remove empty sections</button>
          </ActionMenu>
        </div>
      </div>
    }
    <div ref={list} className="pane-scroll run-list" aria-label="Service items"
      onDragOver={event => { if (dragged) event.preventDefault(); }}
      onDrop={event => { event.preventDefault(); if (dragged && drop) void run(() => actions.move(dragged, drop.id, drop.before)); finishDrag(); }}
      onDragLeave={event => { if (!(event.relatedTarget instanceof Node) || !event.currentTarget.contains(event.relatedTarget)) setDrop(null); }}>
      {!live && <div className="rundown-empty"><Icon name="template"/><h3>Start with a service</h3><p>Choose one above or create a service from a template.</p></div>}
      {live && !items.length && <div className="rundown-empty"><Icon name="plus"/><h3>Build your service</h3><p>Add songs, media, Bible passages, and text in the order you’ll need them.</p><button data-rundown-insert="" onClick={event => onInsert(null, event.currentTarget)}>Add your first item<Icon name="right"/></button></div>}
      {live && items.length > 0 && gap(null)}
      {groups.map(group => {
        const section = group.section;
        const hidden = section ? collapsed.has(section.id) : false;
        const holdsCurrent = group.items.some(item => item.id === activeId);
        const end = group.items.at(-1)?.id ?? section?.id ?? null;
        const sectionDrop = draggedSection && drop?.id === section?.id ? (drop?.before ? ' is-drop-before' : ' is-drop-after') : '';
        return <div className={`run-group${section ? ' has-section' : ''}${dragged === section?.id ? ' is-dragging-section' : ''}${sectionDrop}`} key={section?.id ?? 'loose'}>
          {section && <><header className={`run-section${dropClass(section.id)}`} data-rundown-item={section.id} data-current-anchor={hidden && holdsCurrent || undefined}
            onDragOver={sectionDrag(section.id).onDragOver} onDrop={sectionDrag(section.id).onDrop}>
            <button className="icon-button run-grip" aria-label={`Reorder section ${section.title} and its ${group.items.length} items`} title={`Move this section and its ${group.items.length} items together`} {...sectionDrag(section.id)}><Icon name="grip"/></button>
            <button className="run-section-toggle" aria-expanded={!hidden} onClick={() => setCollapsed(section.id, !hidden)}><Icon name="chevron"/><span>{section.title || 'Untitled section'}</span><small>{group.items.length}</small></button>
            {hidden && holdsCurrent && <span className={`run-state is-${status.tone}`} title={status.description}>{status.label}</span>}
            <RunTools id={section.id} title={section.title} section busy={actions.busy} earlier={!!moveTarget(section.id, -1)} later={!!moveTarget(section.id, 1)} handlers={handlers}/>
          </header>{gap(hidden ? end : section.id)}</>}
          {!hidden && <div className="run-items">{group.items.map(item => <div key={item.id}>
            <RundownItem item={item} source={sources.get(item.id)} number={numbers.get(item.id) ?? 0} active={item.id === activeId} next={item.id === program?.next_item_id} busy={actions.busy} status={status}
              step={item.id === activeId ? program?.active_step_index : null} dragging={dragged === item.id} dropClass={dropClass(item.id)}
              earlier={!!moveTarget(item.id, -1)} later={!!moveTarget(item.id, 1)} handlers={handlers}/>{gap(item.id)}
          </div>)}</div>}
          {section && !hidden && !group.items.length && <button className="rundown-empty-section" data-rundown-insert="" disabled={actions.busy} onClick={event => onInsert(section.id, event.currentTarget)}><Icon name="plus"/>Add to this section</button>}
        </div>;
      })}
    </div>
    {dragged && <div className="rundown-drag-notice" role="status">{draggedSection ? `Moving section and ${draggedSection.end - draggedSection.start - 1} items together` : 'Drop between items to reorder'}</div>}
    {activeItem && !currentVisible && !dragged && <button className="rundown-jump" aria-label="Jump to current" title="Jump to current" onClick={jumpToCurrent}><Icon name="right"/><strong>{activeItem.title?.replaceAll(' · ', ' / ') || 'Current item'}</strong><span className={`run-state is-${status.tone}`}>{status.label}</span></button>}
    {actions.notice && <div className="schedule-notice" role="status"><span>{actions.notice}</span>{actions.history.undo && <button disabled={actions.busy} onClick={() => void run(() => actions.step(false))}>Undo</button>}</div>}
    <footer className="session-foot"><button onClick={onOpenLibrary} aria-label="Open library" title="Open the library"><Icon name="library"/><span>Library</span></button><button onClick={onOpenBible} aria-label="Open Bible" title="Look up a verse and show it (Ctrl+B)"><Icon name="bible"/><span>Bible</span></button><span className="grow"/><button className="session-settings" onClick={onOpenSettings} aria-label="Open settings" title="Settings"><Icon name="settings"/></button></footer>
    {removing && <div className="modal-backdrop" onMouseDown={event => { if (event.target === event.currentTarget) setRemoving(null); }} onKeyDown={event => { if (event.key === 'Escape') { event.stopPropagation(); setRemoving(null); } }}><section className="compact-modal confirm-modal" role="alertdialog" aria-modal="true" aria-label="Remove section"><p>Remove “{removing.title}”? It contains {removing.count} item{removing.count === 1 ? '' : 's'}.</p><div className="modal-actions"><button autoFocus onClick={() => setRemoving(null)}>Cancel</button><button onClick={() => { setRemoving(null); void run(() => actions.remove(removing.id)); }}>Only the heading</button><button className="primary-action" onClick={() => { setRemoving(null); void run(() => actions.remove(removing.id, true)); }}>Section and items</button></div></section></div>}
  </section>;
}
