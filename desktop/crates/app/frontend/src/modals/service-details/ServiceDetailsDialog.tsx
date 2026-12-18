import { useState } from 'react';
import { isPast, type Service } from '../../api/models';
import Modal from '../../ui/modal/Modal';
import AlertDialog from '../../ui/modal/AlertDialog';
import type { DetailsPatch } from '../../service/serviceDetails';
import { t } from '../../i18n';

type Patch = DetailsPatch;
type Props = { service: Service; onSave: (patch: Patch) => Promise<void>; onClose: () => void };

const localInput = (ms: number) => { const d = new Date(ms); d.setMinutes(d.getMinutes() - d.getTimezoneOffset()); return d.toISOString().slice(0, 16); };

export default function ServiceDetailsDialog({ service, onSave, onClose }: Props) {
  const [title, setTitle] = useState(service.title);
  const initialWhen = localInput(service.scheduledAtMs);
  const [when, setWhen] = useState(initialWhen);
  const [leader, setLeader] = useState(service.leader ?? '');
  const [notes, setNotes] = useState(service.notes ?? '');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [discarding, setDiscarding] = useState(false);
  const dirty = title !== service.title || when !== initialWhen || leader !== (service.leader ?? '') || notes !== (service.notes ?? '');
  function close() { if (busy) return; if (dirty) setDiscarding(true); else onClose(); }
  async function save() {
    if (busy) return;
    if (!dirty) { onClose(); return; }
    const scheduledAtMs = when === initialWhen ? service.scheduledAtMs : new Date(when).getTime();
    if (!title.trim()) { setError(t("Give the service a name.")); return; }
    if (!when || !Number.isFinite(scheduledAtMs)) { setError(t("Choose a date and time.")); return; }
    setBusy(true); setError('');
    try { await onSave({ title: title.trim(), scheduledAtMs, leader: leader.trim() || undefined, notes: notes.trim() ? notes : undefined }); }
    catch (e) { setError(String(e)); setBusy(false); }
  }
  return <Modal onDismiss={close} onKeyDown={e => {
    if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === 's') { e.preventDefault(); e.stopPropagation(); if (!discarding) void save(); }
  }}>
    <form className="compact-modal new-service-modal" role="dialog" aria-modal="true" aria-label={t("Service details")} aria-busy={busy} onSubmit={e => { e.preventDefault(); void save(); }}>
      <header>{t("Service details")}<button type="button" className="icon-button" aria-label={t("Close")} disabled={busy} onClick={close}>✕</button></header>
      {isPast(service) && <p className="field-hint">{t("Past service. Its song content stays pinned to the versions it used.")}</p>}
      {error && <p className="ui-error" role="alert">{error}</p>}
      <fieldset className="settings-fields new-service-fields service-details-fields" disabled={busy || discarding}>
        <label className="wide">{t("Name")}<input autoFocus value={title} onChange={e => { setTitle(e.target.value); setError(''); }}/></label>
        <label>{t("Date and time")}<input type="datetime-local" required value={when} onChange={e => { setWhen(e.target.value); setError(''); }}/></label>
        <label>{t("Leader")}<input value={leader} placeholder={t("Who leads the service")} onChange={e => setLeader(e.target.value)}/></label>
        <label className="wide">{t("Notes")}<textarea rows={5} value={notes} placeholder={t("Anything the team should know")} onChange={e => setNotes(e.target.value)}/></label>
      </fieldset>
      <div className="modal-actions"><button type="button" disabled={busy} onClick={close}>{t("Cancel")}</button><button className="primary-action" disabled={busy}>{busy ? t("Saving…") : t("Save")}</button></div>
    </form>
    {discarding && <AlertDialog label={t("Discard service details")} message={t("Discard your changes to the service details?")} onDismiss={() => setDiscarding(false)}>
      <button autoFocus onClick={() => setDiscarding(false)}>{t("Keep editing")}</button>
      <button className="primary-action" onClick={onClose}>{t("Discard")}</button>
    </AlertDialog>}
  </Modal>;
}
