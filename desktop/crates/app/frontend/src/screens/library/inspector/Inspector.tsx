import type { ReactNode } from 'react';
import { Icon } from '../../../ui/Icons';
import { titleOf, type Entry } from '../entries';
import { t } from '../../../i18n';

type Props = { entry: Entry; pages: Record<string, ReactNode>; tab: string; onTab: (tab: string) => void; busy: boolean; onClose: () => void; onAdd?: () => void; onEdit?: () => void; onDelete: () => void };

export default function Inspector({ entry, pages, tab, onTab, busy, onClose, onAdd, onEdit, onDelete }: Props) {
  const names = Object.keys(pages);
  const active = names.includes(tab) ? tab : names[0];
  return <aside className="library-inspector" aria-label={t("{v} details", { v: titleOf(entry) })}>
    <header><h3>{titleOf(entry)}</h3><button className="icon-button" aria-label={t("Close details")} onClick={onClose}><Icon name="close"/></button></header>
    <nav className="library-tabs" role="tablist">{names.map(name => <button key={name} role="tab" aria-selected={name === active} onClick={() => onTab(name)}>{name}</button>)}</nav>
    <div className="library-tab-body" role="tabpanel">{pages[active]}</div>
    <footer className="library-inspector-actions">
      {onAdd && <button className="primary-action" disabled={busy} onClick={onAdd}><Icon name="plus"/>{t("Add to service")}</button>}
      {onEdit && <button disabled={busy} onClick={onEdit}><Icon name="edit"/>{t("Edit song")}</button>}
      <button className="danger-action" disabled={busy} onClick={onDelete}><Icon name="trash"/>{t("Delete")}</button>
    </footer>
  </aside>;
}
