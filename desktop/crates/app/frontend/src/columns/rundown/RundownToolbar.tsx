import { Icon } from '../../ui/Icons';
import ActionMenu from '../../ui/ActionMenu';
import type { ServiceTemplate } from '../../api/models';
import type { History } from '../../api/history';
import type { sectionsOf } from '../../service/templates';
import { t } from '../../i18n';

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
};

export default function RundownToolbar({ lastId, sections, templates, busy, history, onInsert, onAddSection, onLoadTemplates, onAddPart, onStep, onCollapse, onRemoveEmpty }: Props) {
  const present = new Set(sections.map(section => section.header.title));
  const missingParts = templates.flatMap(template => template.parts.filter(part => !present.has(part.title)).map(part => ({ template, part })));
  const sectionIds = sections.map(section => section.header.id);
  return <div className="rundown-toolbar">
    <div className="rundown-build"><button className="rundown-add" data-rundown-insert="" aria-label={t("Add item")} title={t("Add an item at the end")} disabled={busy} onClick={event => onInsert(lastId, event.currentTarget)}><Icon name="plus"/><span>{t("Add item")}</span></button>
    </div>
    <div className="rundown-history">
      <button className="icon-button" aria-label={t("Undo")} title={history.undo ? t("Undo {undo} (Ctrl+Z)", { undo: history.undo }) : t("Nothing to undo")} disabled={busy || !history.undo} onClick={() => onStep(false)}><Icon name="undo"/></button>
      <button className="icon-button" aria-label={t("Redo")} title={history.redo ? t("Redo {redo} (Ctrl+Shift+Z)", { redo: history.redo }) : t("Nothing to redo")} disabled={busy || !history.redo} onClick={() => onStep(true)}><Icon name="redo"/></button>
      <ActionMenu label={t("Schedule options")} disabled={busy} onOpen={onLoadTemplates}>
        <button role="menuitem" onClick={() => onAddSection(lastId)}><Icon name="plus"/>{t("New section")}</button>
        {missingParts.length > 0 && <div role="group" aria-label={t("Template parts")}>{missingParts.map(({ template, part }) => <button key={`${template.id}|${part.id}`} role="menuitem" onClick={() => onAddPart(template, part.id)}><span>{part.title}<small>{template.name}</small></span></button>)}</div>}
        <button role="menuitem" disabled={!sections.length} onClick={() => onCollapse(sectionIds, true)}>{t("Collapse all sections")}</button>
        <button role="menuitem" disabled={!sections.length} onClick={() => onCollapse(sectionIds, false)}>{t("Expand all sections")}</button>
        <button role="menuitem" disabled={!sections.some(section => section.end === section.start + 1)} onClick={onRemoveEmpty}>{t("Remove empty sections")}</button>
      </ActionMenu>
    </div>
  </div>;
}
