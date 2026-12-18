import { memo } from 'react';
import { Icon } from '../../ui/Icons';
import ActionMenu from '../../ui/ActionMenu';
import type { RunHandlers } from './runHandlers';
import { t } from '../../i18n';

type Props = { id: string; title?: string | null; section?: boolean; song?: boolean; busy: boolean; earlier: boolean; later: boolean; handlers: RunHandlers };

export default memo(function RunTools({ id, title, section = false, song = false, busy, earlier, later, handlers }: Props) {
  return <ActionMenu label={t("Actions for {title}", { title: title || t("item") })} disabled={busy}>
    <button role="menuitem" onClick={() => handlers.edit(id)}><Icon name="edit"/>{section ? t("Section details") : t("Edit for this service")}</button>
    {song && <button role="menuitem" onClick={() => handlers.edit(id)}><Icon name="sparkle"/>{t("Graphics for this service…")}</button>}
    <button role="menuitem" onClick={() => handlers.insertAfter(id)}><Icon name="plus"/>{t("Insert after…")}</button>
    <button role="menuitem" disabled={!earlier} onClick={() => handlers.moveBy(id, -1)}><Icon name="up"/>{t("Move earlier")}</button>
    <button role="menuitem" disabled={!later} onClick={() => handlers.moveBy(id, 1)}><Icon name="down"/>{t("Move later")}</button>
    {!section && <button role="menuitem" onClick={() => handlers.duplicate(id)}><Icon name="copy"/>{t("Duplicate")}</button>}
    <button role="menuitem" className="danger" onClick={() => handlers.remove(id)}><Icon name="trash"/>{section ? t("Remove section…") : t("Remove from service")}</button>
  </ActionMenu>;
});
