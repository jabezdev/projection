import type { ReactNode } from 'react';
import { Icon } from '../../../ui/Icons';
import ActionMenu from '../../../ui/ActionMenu';
import type { SongFormat } from '../../../data/api';
import { titleOf, type Entry } from '../entries';

type Props = { entry: Entry; pages: Record<string, ReactNode>; tab: string; onTab: (tab: string) => void; busy: boolean; onClose: () => void; onAdd?: () => void; onEdit?: () => void; onExport?: (format: SongFormat) => void; onDelete: () => void };

export default function Inspector({ entry, pages, tab, onTab, busy, onClose, onAdd, onEdit, onExport, onDelete }: Props) {
  const names = Object.keys(pages);
  const active = names.includes(tab) ? tab : names[0];
  return <aside className="library-inspector" aria-label={`${titleOf(entry)} details`}>
    <header><h3>{titleOf(entry)}</h3><button className="icon-button" aria-label="Close details" onClick={onClose}><Icon name="close"/></button></header>
    <nav className="library-tabs" role="tablist">{names.map(name => <button key={name} role="tab" aria-selected={name === active} onClick={() => onTab(name)}>{name}</button>)}</nav>
    <div className="library-tab-body" role="tabpanel">{pages[active]}</div>
    <footer className="library-inspector-actions">
      {onAdd && <button className="primary-action" disabled={busy} onClick={onAdd}><Icon name="plus"/>Add to service</button>}
      {onEdit && <button disabled={busy} onClick={onEdit}><Icon name="edit"/>Edit song</button>}
      {onExport && <ActionMenu label="Export song" className="" trigger={<><Icon name="export"/>Export</>} disabled={busy}>
        <button role="menuitem" onClick={() => onExport('openlyrics')}>OpenLyrics (.xml)</button>
        <button role="menuitem" onClick={() => onExport('chordpro')}>ChordPro (.cho)</button>
        <button role="menuitem" onClick={() => onExport('text')}>Plain text (.txt)</button>
      </ActionMenu>}
      <button className="danger-action" disabled={busy} onClick={onDelete}><Icon name="trash"/>Delete</button>
    </footer>
  </aside>;
}
