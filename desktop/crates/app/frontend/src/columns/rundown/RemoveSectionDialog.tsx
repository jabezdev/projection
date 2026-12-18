import AlertDialog from '../../ui/modal/AlertDialog';
import { t, tp } from '../../i18n';

export type Removal = { id: string; title: string; count: number };
type Props = { removal: Removal; onClose: () => void; onRemove: (withItems: boolean) => void };

export default function RemoveSectionDialog({ removal, onClose, onRemove }: Props) {
  return <AlertDialog label={t("Remove section")} message={tp(removal.count, "Remove “{title}”? It contains {n} item.", "Remove “{title}”? It contains {n} items.", { title: removal.title })} onDismiss={onClose}>
    <button autoFocus onClick={onClose}>{t("Cancel")}</button>
    <button onClick={() => { onClose(); onRemove(false); }}>{t("Only the heading")}</button>
    <button className="primary-action" onClick={() => { onClose(); onRemove(true); }}>{t("Section and items")}</button>
  </AlertDialog>;
}
