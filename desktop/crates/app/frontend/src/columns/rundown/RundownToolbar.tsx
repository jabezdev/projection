import { Icon } from '../../ui/Icons';
import ActionMenu from '../../ui/ActionMenu';
import type { ServiceTemplate } from '../../api/models';
import type { History } from '../../api/history';
import type { sectionsOf } from '../../service/templates';

type Props = {
  lastId: string | null;
  sections: ReturnType<typeof sectionsOf>;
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
  onQuickText: () => void;
  canReset: boolean;
  onResetProgress: () => void;
};

export default function RundownToolbar({ lastId, sections, templates, busy, history, onInsert, onAddSection, onLoadTemplates, onAddPart, onStep, onCollapse, onRemoveEmpty, onQuickText, canReset, onResetProgress }: Props) {
  const present = new Set(sections.map(section => section.header.title));
  const missingParts = templates.flatMap(template => template.parts.filter(part => !present.has(part.title)).map(part => ({ template, part })));
  const sectionIds = sections.map(section => section.header.id);
  return <div className="rundown-toolbar">
    <div className="rundown-build"><button className="rundown-add" data-rundown-insert="" aria-label="Add item" title="Add an item at the end" disabled={busy} onClick={event => onInsert(lastId, event.currentTarget)}><Icon name="plus"/><span>Add item</span></button>
    </div>
    <div className="rundown-history">
      <button className="icon-button" aria-label="Undo" title={history.undo ? `Undo ${history.undo} (Ctrl+Z)` : 'Nothing to undo'} disabled={busy || !history.undo} onClick={() => onStep(false)}><Icon name="undo"/></button>
      <button className="icon-button" aria-label="Redo" title={history.redo ? `Redo ${history.redo} (Ctrl+Shift+Z)` : 'Nothing to redo'} disabled={busy || !history.redo} onClick={() => onStep(true)}><Icon name="redo"/></button>
      <ActionMenu label="Schedule options" disabled={busy} onOpen={onLoadTemplates}>
        <button role="menuitem" onClick={() => onAddSection(lastId)}><Icon name="plus"/>New section</button>
        <button role="menuitem" title="Ctrl+T" onClick={onQuickText}><Icon name="text"/>Quick text…</button>
        <button role="menuitem" disabled={!canReset} onClick={onResetProgress}><Icon name="undo"/>Reset shown marks</button>
        {missingParts.length > 0 && <div role="group" aria-label="Template parts">{missingParts.map(({ template, part }) => <button key={`${template.id}|${part.id}`} role="menuitem" onClick={() => onAddPart(template, part.id)}><span>{part.title}<small>{template.name}</small></span></button>)}</div>}
        <button role="menuitem" disabled={!sections.length} onClick={() => onCollapse(sectionIds, true)}>Collapse all sections</button>
        <button role="menuitem" disabled={!sections.length} onClick={() => onCollapse(sectionIds, false)}>Expand all sections</button>
        <button role="menuitem" disabled={!sections.some(section => section.end === section.start + 1)} onClick={onRemoveEmpty}>Remove empty sections</button>
      </ActionMenu>
    </div>
  </div>;
}
