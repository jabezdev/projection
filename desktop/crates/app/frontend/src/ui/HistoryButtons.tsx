import { Icon } from './Icons';
import type { History } from '../api/history';
import { t } from '../i18n';

type Props = { history: History; busy?: boolean; blocked?: string; onStep: (redo: boolean) => void };

export default function HistoryButtons({ history, busy, blocked, onStep }: Props) {
  const title = (verb: string, label: string | undefined, keys: string) => blocked ?? (label ? (verb === 'Undo' ? t("Undo: {label} ({keys})", { label, keys }) : t("Redo: {label} ({keys})", { label, keys })) : (verb === 'Undo' ? t("Nothing to undo") : t("Nothing to redo")));
  return <span className="history-buttons">
    <button className="icon-button" aria-label={history.undo ? t("Undo {undo}", { undo: history.undo }) : t("Undo")} title={title(t("Undo"), history.undo, 'Ctrl+Z')} disabled={busy || !!blocked || !history.undo} onClick={() => onStep(false)}><Icon name="undo"/></button>
    <button className="icon-button" aria-label={history.redo ? t("Redo {redo}", { redo: history.redo }) : t("Redo")} title={title(t("Redo"), history.redo, 'Ctrl+Shift+Z')} disabled={busy || !!blocked || !history.redo} onClick={() => onStep(true)}><Icon name="redo"/></button>
  </span>;
}
