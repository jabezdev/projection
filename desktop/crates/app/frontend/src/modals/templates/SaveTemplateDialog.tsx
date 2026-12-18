import { useState } from 'react';
import type { Service, ServiceTemplate } from '../../api/models';
import Modal from '../../ui/modal/Modal';
import { t, tp } from '../../i18n';

type Props = { service: Service; templates: ServiceTemplate[]; onSave: (templateId: string | null, name: string, keepSongs: boolean) => Promise<void>; onClose: () => void };

export default function SaveTemplateDialog({ service, templates, onSave, onClose }: Props) {
  const [target, setTarget] = useState('');
  const [name, setName] = useState(service.title);
  const [keepSongs, setKeepSongs] = useState(false);
  const replacing = templates.find(template => template.id === target);
  const sections = service.items.filter(i => i.content.kind === 'header').length;
  return <Modal onDismiss={onClose}>
    <section className="compact-modal" role="dialog" aria-modal="true" aria-label={t("Save as template")}>
      <header>{t("Save as template")}</header>
      <div className="settings-fields new-service-fields">
        <label>{t("Save to")}<select value={target} onChange={e => { setTarget(e.target.value); const picked = templates.find(x => x.id === e.target.value); if (picked) setName(picked.name); }}>
          <option value="">{t("A new template")}</option>
          {templates.map(template => <option key={template.id} value={template.id}>{t("Replace “{name}”", { name: template.name })}</option>)}
        </select></label>
        <label>{t("Template name")}<input autoFocus value={name} onChange={e => setName(e.target.value)}/></label>
        <label className="setting-check wide"><input type="checkbox" checked={keepSongs} onChange={e => setKeepSongs(e.target.checked)}/>{t("Keep the songs too")}</label>
        <small className="wide">{tp(sections, "The section becomes a part, with its videos, slides and text.", "Each of the {n} sections becomes a part, with its videos, slides and text.")} {keepSongs ? t("Songs are kept as well.") : t("Songs are left out, since they change every week.")}{replacing ? ' ' + t("The parts of “{name}” are replaced.", { name: replacing.name }) : ''}</small>
      </div>
      <div className="modal-actions"><button onClick={onClose}>{t("Cancel")}</button><button className="primary-action" onClick={() => void onSave(target || null, name, keepSongs)}>{t("Save template")}</button></div>
    </section>
  </Modal>;
}
