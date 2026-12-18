import { useState } from 'react';
import type { Issue } from '../../api/issues';
import { Icon } from '../../ui/Icons';
import { useSyncStatus } from '../../screens/settings/sync/useSyncStatus';
import { useUpdateReady } from './useUpdateReady';
import { t, tp } from '../../i18n';

type Props = { issue: Issue | null; onDismissIssue: () => void; onSettings: (tab: string) => void };
type Toast = { id: string; tone: 'error' | 'notice'; title: string; detail: string; action?: [string, () => void]; dismiss: () => void };


export default function Toasts({ issue, onDismissIssue, onSettings }: Props) {
  const [updateReady, dismissUpdate] = useUpdateReady();
  const [syncStatus] = useSyncStatus();
  const [seenConflicts, setSeenConflicts] = useState(0);
  const conflicts = syncStatus?.conflicts ?? 0;
  const toasts: Toast[] = [
    issue && { id: 'issue', tone: 'error' as const, ...issue, dismiss: onDismissIssue },
    conflicts > 0 && conflicts !== seenConflicts && { id: 'sync', tone: 'notice' as const, title: tp(conflicts, "{n} change clashes with the online copy", "{n} changes clash with the online copy"),
      detail: t("The same thing was changed on this computer and online at the same time. Choose which version to keep."),
      action: [t("Review"), () => onSettings('sync')] as [string, () => void], dismiss: () => setSeenConflicts(conflicts) },
    updateReady && { id: 'update', tone: 'notice' as const, title: t("PALTO {version} is ready to install", { version: updateReady }),
      detail: t("Install it from Settings, System once the service is over."), action: [t("Open"), () => onSettings('system')] as [string, () => void], dismiss: dismissUpdate },
  ].filter(Boolean) as Toast[];
  if (!toasts.length) return null;
  return <div className="toasts">{toasts.map(toast => <div key={toast.id} className="toast" data-tone={toast.tone} role={toast.tone === 'error' ? 'alert' : 'status'}>
    <div className="toast-text"><strong>{toast.title}</strong><p>{toast.detail}</p></div>
    {toast.action && <button className="toast-action" onClick={toast.action[1]}>{toast.action[0]}</button>}
    <button className="toast-close" aria-label={t("Dismiss: {title}", { title: toast.title })} onClick={toast.dismiss}><Icon name="close"/></button>
  </div>)}</div>;
}
