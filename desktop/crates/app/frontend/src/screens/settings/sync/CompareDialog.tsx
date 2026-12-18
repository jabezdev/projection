import Modal from '../../../ui/modal/Modal';
import type { Conflict } from '../../../api/models';
import { t } from '../../../i18n';

export default function CompareDialog({ conflict, onKeep, onClose }: { conflict: Conflict; onKeep: (mine: boolean) => void; onClose: () => void }) {
  return <Modal onDismiss={onClose}>
    <section className="compact-modal compare-modal" role="dialog" aria-modal="true" aria-label={t("Compare changes")}>
      <header>{conflict.title}</header>
      <p className="field-hint">{t("{label}. It was changed online while it was also changed here. For now both use the online version.", { label: conflict.label })}</p>
      <div className="compare-columns">
        <div><h3>{t("Here")}</h3><Shown value={conflict.mine}/></div>
        <div><h3>{t("Online")}</h3><Shown value={conflict.theirs}/></div>
      </div>
      <div className="modal-actions"><button onClick={onClose}>{t("Decide later")}</button><button onClick={() => onKeep(false)}>{t("Keep online")}</button><button className="primary-action" autoFocus onClick={() => onKeep(true)}>{t("Keep mine")}</button></div>
    </section>
  </Modal>;
}

function Shown({ value }: { value: unknown }) {
  if (value === null || value === undefined || value === '') return <p className="compare-value is-empty">{t("Empty")}</p>;
  if (typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean') return <p className="compare-value">{String(value)}</p>;
  const lyrics = typeof value === 'object' && value && 'lyrics' in value ? String((value as { lyrics: unknown }).lyrics) : null;
  return <pre className="compare-value">{lyrics ?? JSON.stringify(value, null, 2)}</pre>;
}
