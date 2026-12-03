import { Icon } from '../../ui/Icons';
import ActionMenu from '../../ui/ActionMenu';
import type { ServiceTemplate } from '../../api/models';
import type { History } from '../../api/history';
import type { sectionsOf } from '../../service/templates';

type Props = {
  lastId: string | null;
  sections: ReturnType<typeof sectionsOf>;
  itemCount: number;
  templates: ServiceTemplate[];
  busy: boolean;
  history: History;
  onInsert: (after: string | null, anchor: HTMLElement) => void;
  onAddSection: (after: string | null) => void;
  onLoadTemplates: () => void;
  onAddPart: (template: ServiceTemplate, partId: string) => void;
  onStep: (redo: boolean) => void;
  onCollapse: (ids: string[], collapsed: boolean) => void;
  onRemoveEmpty: () => void;
};

export default function RundownToolbar({ lastId, sections, itemCount, templates, busy, history, onInsert, onAddSection, onLoadTemplates, onAddPart, onStep, onCollapse, onRemoveEmpty }: Props) {
  const present = new Set(sections.map(section => section.header.title));
  const missingParts = templates.flatMap(template => template.parts.filter(part => !present.has(part.title)).map(part => ({ template, part })));
  const sectionIds = sections.map(section => section.header.id);
  return <div className="rundown-toolbar">
    <h2 className="schedule-heading">Schedule <small>{itemCount}</small></h2>
    <div className="rundown-build"><button className="rundown-add" data-rundown-insert="" disabled={busy} onClick={event => onInsert(lastId, event.currentTarget)}><Icon name="plus"/>Add item</button>
    </div>
    <div className="rundown-history">
      <ActionMenu label="Schedule options" disabled={busy} onOpen={onLoadTemplates}>
        <button role="menuitem" onClick={() => onAddSection(lastId)}><Icon name="plus"/>New section</button>
        {missingParts.length > 0 && <div role="group" aria-label="Template parts">{missingParts.map(({ template, part }) => <button key={`${template.id}|${part.id}`} role="menuitem" onClick={() => onAddPart(template, part.id)}><span>{part.title}<small>{template.name}</small></span></button>)}</div>}
        <div role="group" aria-label="History">
          <button role="menuitem" disabled={!history.undo} onClick={() => onStep(false)}><Icon name="undo"/>Undo {history.undo}</button>
          <button role="menuitem" disabled={!history.redo} onClick={() => onStep(true)}><Icon name="redo"/>Redo {history.redo}</button>
        </div>
        <button role="menuitem" disabled={!sections.length} onClick={() => onCollapse(sectionIds, true)}>Collapse all sections</button>
        <button role="menuitem" disabled={!sections.length} onClick={() => onCollapse(sectionIds, false)}>Expand all sections</button>
        <button role="menuitem" disabled={!sections.some(section => section.end === section.start + 1)} onClick={onRemoveEmpty}>Remove empty sections</button>
      </ActionMenu>
    </div>
  </div>;
}
