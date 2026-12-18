import { useState } from 'react';
import Modal from '../../ui/modal/Modal';
import { Icon } from '../../ui/Icons';
import { SlidePreview } from '../../song/SlidePreview';
import { withChanges } from '../../output/looks';
import type { OutputConfig } from '../../output/outputState';
import LookFields from './LookFields';
import type { Looks } from './useLooks';
import { t } from '../../i18n';

const SAMPLE = 'Your love never fails\nYour mercy remains';

type Props = { looks: Looks; id: string | null; startFrom?: OutputConfig; sample?: string; background?: string; onClose: (savedId?: string) => void };

export default function LookEditor({ looks, id, startFrom, sample = SAMPLE, background = '', onClose }: Props) {
  const existing = id ? looks.looks.find(l => l.id === id) : undefined;
  const [name, setName] = useState(existing?.name ?? t("My look"));
  const [styled, setStyled] = useState<OutputConfig>(() => startFrom ?? withChanges(looks.config, existing?.changes));
  const [busy, setBusy] = useState(false);
  const save = async (asNew: boolean) => { setBusy(true); try { const look = await looks.saveStyled(asNew ? null : existing?.id ?? null, asNew && existing ? `${name} copy` : name, styled); onClose(look.id); } finally { setBusy(false); } };
  return <Modal onDismiss={() => { if (!busy) onClose(); }}>
    <section className="look-editor" role="dialog" aria-modal="true" aria-label={t("Look editor")}>
      <header className="look-editor-head">
        <h2>{existing ? t("Edit look") : t("New look")}</h2>
        <input aria-label={t("Look name")} value={name} onChange={e => setName(e.target.value)}/>
        <span className="grow"/>
        <button className="icon-button" aria-label={t("Close")} onClick={() => onClose()}><Icon name="close"/></button>
      </header>
      <p className="look-editor-hint">{existing ? t("Saving changes every song that uses this look, except settings a song changed for itself.") : t("New looks start from the one you were looking at.")}</p>
      <div className="look-editor-body">
        <div className="look-editor-preview"><SlidePreview text={sample} background={background} config={styled}/></div>
        <LookFields config={styled} onChange={patch => setStyled(s => ({ ...s, ...patch }))}/>
      </div>
      <footer className="look-editor-foot">
        {existing && <button disabled={busy || looks.defaultLook === existing.id} onClick={() => void looks.makeDefault(existing.id)}>{looks.defaultLook === existing.id ? t("Default look") : t("Make default")}</button>}
        {existing && <button className="danger-action" disabled={busy || looks.looks.length < 2} onClick={() => void looks.deleteLook(existing.id).then(() => onClose())}>{t("Delete")}</button>}
        <span className="grow"/>
        <button disabled={busy} onClick={() => onClose()}>{t("Cancel")}</button>
        {existing && <button disabled={busy} onClick={() => void save(true)}>{t("Save as new look")}</button>}
        <button className="primary-action" disabled={busy} onClick={() => void save(false)}>{existing ? t("Save look") : t("Create look")}</button>
      </footer>
    </section>
  </Modal>;
}
