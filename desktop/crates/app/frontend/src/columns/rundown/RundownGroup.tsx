import type { ReactNode } from 'react';
import { Icon } from '../../ui/Icons';
import type { ServiceItem } from '../../api/models';
import type { ProgramState } from '../../api/useEngine';
import RundownItem from './RundownItem';
import RunTools from './RunTools';
import { dragPropsFor, type RunHandlers } from './runHandlers';
import type { cueStatus, RundownGroup as Group } from './rundown';
import type { useRundownDrag } from './useRundownDrag';

type Props = {
  group: Group;
  hidden: boolean;
  program: ProgramState | null;
  status: ReturnType<typeof cueStatus>;
  busy: boolean;
  sources: Map<string, ServiceItem>;
  numbers: Map<string, number>;
  drag: ReturnType<typeof useRundownDrag>;
  handlers: RunHandlers;
  canMove: (id: string, direction: -1 | 1) => boolean;
  gap: (after: string | null) => ReactNode;
  onToggle: (collapsed: boolean) => void;
  onInsert: (after: string, anchor: HTMLElement) => void;
};

export default function RundownGroup({ group, hidden, program, status, busy, sources, numbers, drag, handlers, canMove, gap, onToggle, onInsert }: Props) {
  const section = group.section;
  const activeId = program?.active_item_id;
  const holdsCurrent = group.items.some(item => item.id === activeId);
  const end = group.items.at(-1)?.id ?? section?.id ?? null;
  const sectionDrag = section && dragPropsFor(section.id, busy, handlers);
  return <div className={`run-group${section ? ' has-section' : ''}${drag.dragged === section?.id ? ' is-dragging-section' : ''}${drag.sectionDropClass(section?.id)}`}>
    {section && sectionDrag && <><header className={`run-section${drag.dropClass(section.id)}`} data-rundown-item={section.id} data-current-anchor={hidden && holdsCurrent || undefined}
      onDragOver={sectionDrag.onDragOver} onDrop={sectionDrag.onDrop}>
      <button className="icon-button run-grip" aria-label={`Reorder section ${section.title} and its ${group.items.length} items`} title={`Move this section and its ${group.items.length} items together`} {...sectionDrag}><Icon name="grip"/></button>
      <button className="run-section-toggle" aria-expanded={!hidden} onClick={() => onToggle(!hidden)}><Icon name="chevron"/><span>{section.title || 'Untitled section'}</span><small>{group.items.length}</small></button>
      {hidden && holdsCurrent && <span className={`run-state is-${status.tone}`} title={status.description}>{status.label}</span>}
      <RunTools id={section.id} title={section.title} section busy={busy} earlier={canMove(section.id, -1)} later={canMove(section.id, 1)} handlers={handlers}/>
    </header>{gap(hidden ? end : section.id)}</>}
    {!hidden && <div className="run-items">{group.items.map(item => <div key={item.id}>
      <RundownItem item={item} source={sources.get(item.id)} number={numbers.get(item.id) ?? 0} active={item.id === activeId} next={item.id === program?.next_item_id} busy={busy} status={status}
        step={item.id === activeId ? program?.active_step_index : null} dragging={drag.dragged === item.id} dropClass={drag.dropClass(item.id)}
        earlier={canMove(item.id, -1)} later={canMove(item.id, 1)} handlers={handlers}/>{gap(item.id)}
    </div>)}</div>}
    {section && !hidden && !group.items.length && <button className="rundown-empty-section" data-rundown-insert="" disabled={busy} onClick={event => onInsert(section.id, event.currentTarget)}><Icon name="plus"/>Add to this section</button>}
  </div>;
}
