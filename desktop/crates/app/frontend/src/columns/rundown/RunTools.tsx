import { memo } from 'react';
import { Icon } from '../../ui/Icons';
import ActionMenu from '../../ui/ActionMenu';
import type { RunHandlers } from './runHandlers';

type Props = { id: string; title?: string | null; section?: boolean; song?: boolean; busy: boolean; earlier: boolean; later: boolean; handlers: RunHandlers };

export default memo(function RunTools({ id, title, section = false, song = false, busy, earlier, later, handlers }: Props) {
  return <ActionMenu label={`Actions for ${title || 'item'}`} disabled={busy}>
    <button role="menuitem" onClick={() => handlers.edit(id)}><Icon name="edit"/>{section ? 'Section details' : 'Edit for this service'}</button>
    {song && <button role="menuitem" onClick={() => handlers.edit(id)}><Icon name="sparkle"/>Graphics for this service…</button>}
    <button role="menuitem" onClick={() => handlers.insertAfter(id)}><Icon name="plus"/>Insert after…</button>
    <button role="menuitem" disabled={!earlier} onClick={() => handlers.moveBy(id, -1)}><Icon name="up"/>Move earlier</button>
    <button role="menuitem" disabled={!later} onClick={() => handlers.moveBy(id, 1)}><Icon name="down"/>Move later</button>
    {!section && <button role="menuitem" onClick={() => handlers.duplicate(id)}><Icon name="copy"/>Duplicate</button>}
    <button role="menuitem" className="danger" onClick={() => handlers.remove(id)}><Icon name="trash"/>{section ? 'Remove section…' : 'Remove from service'}</button>
  </ActionMenu>;
});
