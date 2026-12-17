import { useEffect, useState } from 'react';
import { invoke } from '../../api/tauri';
import Modal from '../../ui/modal/Modal';

type Action = 'logs' | 'projection' | 'controls' | 'system';
type StartupNotice = { title: string; detail: string; next: string; action: Action | null };
type Props = { onSettings: (tab: string) => void; onError: (message: string) => void };

const ACTION_LABELS: Record<Action, string> = { logs: 'Open the log folder', projection: 'Open Projection settings', controls: 'Open Controls settings', system: 'Open System settings' };

export default function StartupNotices({ onSettings, onError }: Props) {
  const [notices, setNotices] = useState<StartupNotice[]>([]);
  useEffect(() => { void invoke<StartupNotice[] | undefined>('get_startup_warnings').then(list => setNotices(list ?? []), e => onError(String(e))); }, [onError]);
  if (!notices.length) return null;
  const close = () => setNotices([]);
  const act = (action: Action) => action === 'logs' ? void invoke('open_logs_folder').catch(e => onError(String(e))) : onSettings(action);
  return <Modal onDismiss={close}>
    <section className="compact-modal startup-notices" role="alertdialog" aria-modal="true" aria-labelledby="startup-notices-title">
      <header><h2 id="startup-notices-title">{notices.length === 1 ? 'Check this before you start' : `Check these ${notices.length} things before you start`}</h2></header>
      <ol>{notices.map(notice => <li key={notice.title + notice.detail}>
        <strong>{notice.title}</strong>
        <p>{notice.detail}</p>
        <p className="startup-notice-next"><span>What to do</span>{notice.next}</p>
        {notice.action && <button className="startup-notice-action" onClick={() => act(notice.action!)}>{ACTION_LABELS[notice.action]}</button>}
      </li>)}</ol>
      <div className="modal-actions"><button autoFocus className="primary-action" onClick={close}>Got it</button></div>
    </section>
  </Modal>;
}
