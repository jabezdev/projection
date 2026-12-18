import type { ReactNode } from 'react';
import { Icon } from '../../ui/Icons';
import type { MediaFile, ServiceItem } from '../../api/models';
import type { Target } from './quick/QuickPanel';
import type { ProgramState } from '../../api/useEngine';
import RundownItem from './RundownItem';
import RunTools from './RunTools';
import { dragPropsFor, type RunHandlers } from './runHandlers';
import type { cueStatus, RundownGroup as Group } from './rundown';
import type { useRundownDrag } from './useRundownDrag';
import { t } from '../../i18n';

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
};

export default function RundownGroup({ group, hidden, program, status, busy, sources, media, target, drag, handlers, canMove, gap, onToggle, onInsert }: Props) {
  const section = group.section;
  const activeId = program?.active_item_id;
  const holdsCurrent = group.items.some(item => item.id === activeId);
  const end = group.items.at(-1)?.id ?? section?.id ?? null;
  const sectionDrag = section && dragPropsFor(section.id, busy, handlers);
  return <div className={`run-group${section ? ' has-section' : ''}${drag.dragged === section?.id ? ' is-dragging-section' : ''}${drag.sectionDropClass(section?.id)}`}>
    {section && sectionDrag && <><header className={`run-section${drag.dropClass(section.id)}`} data-rundown-item={section.id}
      onDragOver={sectionDrag.onDragOver} onDrop={sectionDrag.onDrop}>
      <button className="icon-button run-grip" aria-label={t("Reorder section {title} and its {length} items", { title: section.title, length: group.items.length })} title={t("Move this section and its {length} items together", { length: group.items.length })} {...sectionDrag}><Icon name="grip"/></button>
      <button className="run-section-toggle" aria-expanded={!hidden} onClick={() => onToggle(!hidden)}><span>{section.title || t("Untitled section")}</span></button>
      {hidden && holdsCurrent && status.tone !== 'cued' && <span className={`run-state is-${status.tone}`} title={status.description}>{status.label}</span>}
      <RunTools id={section.id} title={section.title} section busy={busy} earlier={canMove(section.id, -1)} later={canMove(section.id, 1)} handlers={handlers}/>
      <button className="icon-button run-section-chevron" aria-label={(hidden ? t("Expand {title}", { title: section.title || t("section") }) : t("Collapse {title}", { title: section.title || t("section") }))} title={hidden ? t("Expand section") : t("Collapse section")} aria-expanded={!hidden} onClick={() => onToggle(!hidden)}><Icon name="chevron"/></button>
    </header>{gap(hidden ? end : section.id, !hidden && group.items.length > 0)}</>}
    {!hidden && <div className="run-items">{group.items.map((item, index) => <div key={item.id}>
      <RundownItem item={item} source={sources.get(item.id)} media={media} selected={target?.itemId === item.id ? target.index : null} active={item.id === activeId} busy={busy} status={status}
        step={item.id === activeId ? program?.active_step_index : null} dragging={drag.dragged === item.id} dropClass={drag.dropClass(item.id)}
        earlier={canMove(item.id, -1)} later={canMove(item.id, 1)} handlers={handlers}/>{gap(item.id, !!section && index < group.items.length - 1)}
    </div>)}</div>}
    {section && !hidden && !group.items.length && <button className="rundown-empty-section" data-rundown-insert="" disabled={busy} onClick={event => onInsert(section.id, event.currentTarget)}><Icon name="plus"/>{t("Add to this section")}</button>}
  </div>;
}
