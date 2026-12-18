import { useEffect, useState } from 'react';
import { invoke } from '../../api/tauri';
import Modal from '../../ui/modal/Modal';
import { t, tp } from '../../i18n';

type Action = 'logs' | 'projection' | 'controls';
type StartupNotice = { title: string; detail: string; next: string; action: Action | null };
type Props = { onSettings: (tab: string) => void; onError: (message: string) => void };

const ACTION_LABELS: Record<Action, string> = { logs: t("Open the log folder"), projection: t("Open Projection settings"), controls: t("Open Controls settings") };

export default function StartupNotices({ onSettings, onError }: Props) {
  const [notices, setNotices] = useState<StartupNotice[]>([]);
  useEffect(() => { void invoke<StartupNotice[] | undefined>('get_startup_warnings').then(list => setNotices(list ?? []), e => onError(String(e))); }, [onError]);
  if (!notices.length) return null;
  const close = () => setNotices([]);
  const act = (action: Action) => action === 'logs' ? void invoke('open_logs_folder').catch(e => onError(String(e))) : onSettings(action);
  return <Modal onDismiss={close}>
    <section className="compact-modal startup-notices" role="alertdialog" aria-modal="true" aria-labelledby="startup-notices-title">
      <header><h2 id="startup-notices-title">{tp(notices.length, "Check this before you start", "Check these {n} things before you start")}</h2></header>
      <ol>{notices.map(notice => <li key={notice.title + notice.detail}>
        <strong>{notice.title}</strong>
        <p>{notice.detail}</p>
        <p className="startup-notice-next"><span>{t("What to do")}</span>{notice.next}</p>
        {notice.action && <button className="startup-notice-action" onClick={() => act(notice.action!)}>{ACTION_LABELS[notice.action]}</button>}
      </li>)}</ol>
      <div className="modal-actions"><button autoFocus className="primary-action" onClick={close}>{t("Got it")}</button></div>
    </section>
  </Modal>;
}
