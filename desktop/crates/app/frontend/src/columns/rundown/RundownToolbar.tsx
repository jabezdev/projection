import { Icon } from '../../ui/Icons';
import ActionMenu from '../../ui/ActionMenu';
import HistoryButtons from '../../ui/HistoryButtons';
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
    <div className="rundown-build"><button className="rundown-add" data-rundown-insert="" disabled={busy} onClick={event => onInsert(lastId, event.currentTarget)}><Icon name="plus"/>Add item</button>
      <ActionMenu label="Add a section or template part" disabled={busy} onOpen={onLoadTemplates} className="rundown-section-add" trigger={<><Icon name="template"/><span>Section</span><Icon name="chevron"/></>}>
        <button role="menuitem" onClick={() => onAddSection(lastId)}><Icon name="plus"/>New section</button>
        {missingParts.length > 0 && <div role="group" aria-label="Template parts">{missingParts.map(({ template, part }) => <button key={`${template.id}|${part.id}`} role="menuitem" onClick={() => onAddPart(template, part.id)}><span>{part.title}<small>{template.name}</small></span></button>)}</div>}
      </ActionMenu>
    </div>
    <small className="rundown-count">{itemCount} items</small>
    <div className="rundown-history"><HistoryButtons history={history} busy={busy} onStep={onStep}/>
      <ActionMenu label="Rundown options" disabled={busy}>
        <button role="menuitem" disabled={!sections.length} onClick={() => onCollapse(sectionIds, true)}>Collapse all sections</button>
        <button role="menuitem" disabled={!sections.length} onClick={() => onCollapse(sectionIds, false)}>Expand all sections</button>
        <button role="menuitem" disabled={!sections.some(section => section.end === section.start + 1)} onClick={onRemoveEmpty}>Remove empty sections</button>
      </ActionMenu>
    </div>
  </div>;
}
