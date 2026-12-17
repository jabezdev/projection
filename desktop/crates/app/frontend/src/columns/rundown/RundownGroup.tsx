import type { ReactNode } from 'react';
import { Icon } from '../../ui/Icons';
import type { MediaFile, ServiceItem } from '../../api/models';
import type { Target } from './quick/QuickPanel';
import type { ProgramState } from '../../api/useEngine';
import RundownItem from './RundownItem';
import RunTools from './RunTools';
import { dragPropsFor, type RunHandlers } from './runHandlers';
import type { cueStatus, RundownGroup as Group } from './rundown';
import { clockText, type Slot } from '../../service/timing';
import type { useRundownDrag } from './useRundownDrag';

type Props = {
  group: Group;
  hidden: boolean;
  program: ProgramState | null;
  status: ReturnType<typeof cueStatus>;
  busy: boolean;
  sources: Map<string, ServiceItem>;
  media: MediaFile[];
  target: Target | null;
  drag: ReturnType<typeof useRundownDrag>;
  handlers: RunHandlers;
  canMove: (id: string, direction: -1 | 1) => boolean;
  gap: (after: string | null, itemOnly?: boolean) => ReactNode;
  onToggle: (collapsed: boolean) => void;
  onInsert: (after: string, anchor: HTMLElement) => void;
  plan: Map<string, Slot> | null;
  shown: ReadonlySet<string>;
  leftOffId: string | null;
};

export default function RundownGroup({ group, hidden, program, status, busy, sources, media, target, drag, handlers, canMove, gap, onToggle, onInsert, plan, shown, leftOffId }: Props) {
  const section = group.section;
  const activeId = program?.active_item_id;
  const holdsCurrent = group.items.some(item => item.id === activeId);
  const end = group.items.at(-1)?.id ?? section?.id ?? null;
  const sectionSlot = section && plan?.get(section.id);
  const sectionDrag = section && dragPropsFor(section.id, busy, handlers);
  return <div className={`run-group${section ? ' has-section' : ''}${drag.dragged === section?.id ? ' is-dragging-section' : ''}${drag.sectionDropClass(section?.id)}`}>
    {section && sectionDrag && <><header className={`run-section${drag.dropClass(section.id)}`} data-rundown-item={section.id}
      onDragOver={sectionDrag.onDragOver} onDrop={sectionDrag.onDrop}>
      <button className="icon-button run-grip" aria-label={`Reorder section ${section.title} and its ${group.items.length} items`} title={`Move this section and its ${group.items.length} items together`} {...sectionDrag}><Icon name="grip"/></button>
      <button className="run-section-toggle" aria-expanded={!hidden} onClick={() => onToggle(!hidden)}><span>{section.title || 'Untitled section'}</span>{sectionSlot && <small className="run-section-time">{clockText(sectionSlot.startMs)}</small>}</button>
      {hidden && holdsCurrent && status.tone !== 'cued' && <span className={`run-state is-${status.tone}`} title={status.description}>{status.label}</span>}
      <RunTools id={section.id} title={section.title} section busy={busy} earlier={canMove(section.id, -1)} later={canMove(section.id, 1)} handlers={handlers}/>
      <button className="icon-button run-section-chevron" aria-label={`${hidden ? 'Expand' : 'Collapse'} ${section.title || 'section'}`} title={hidden ? 'Expand section' : 'Collapse section'} aria-expanded={!hidden} onClick={() => onToggle(!hidden)}><Icon name="chevron"/></button>
    </header>{gap(hidden ? end : section.id, !hidden && group.items.length > 0)}</>}
    {!hidden && <div className="run-items">{group.items.map((item, index) => <div key={item.id}>
      <RundownItem item={item} source={sources.get(item.id)} media={media} selected={target?.itemId === item.id ? target.index : null} active={item.id === activeId} busy={busy} status={status}
        step={item.id === activeId ? program?.active_step_index : null} dragging={drag.dragged === item.id} dropClass={drag.dropClass(item.id)}
        earlier={canMove(item.id, -1)} later={canMove(item.id, 1)} handlers={handlers}
        slot={plan?.get(item.id)} shown={shown.has(item.id)} leftOff={leftOffId === item.id}/>{gap(item.id, !!section && index < group.items.length - 1)}
    </div>)}</div>}
    {section && !hidden && !group.items.length && <button className="rundown-empty-section" data-rundown-insert="" disabled={busy} onClick={event => onInsert(section.id, event.currentTarget)}><Icon name="plus"/>Add to this section</button>}
  </div>;
}
