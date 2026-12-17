import { useState } from 'react';
import type { Issue } from '../../api/issues';
import { Icon } from '../../ui/Icons';
import { useSyncStatus } from '../../screens/settings/sync/useSyncStatus';
import { useUpdateReady } from './useUpdateReady';
import { useSlowScreens } from './useSlowScreens';

type Props = { issue: Issue | null; checkProblems: number; onDismissCheck: () => void; onCheck: () => void; onDismissIssue: () => void; onSettings: (tab: string) => void };
type Toast = { id: string; tone: 'error' | 'notice'; title: string; detail: string; action?: [string, () => void]; dismiss: () => void };

const plural = (count: number, one: string, many: string) => `${count} ${count === 1 ? one : many}`;

export default function Toasts({ issue, checkProblems, onDismissCheck, onCheck, onDismissIssue, onSettings }: Props) {
  const [updateReady, dismissUpdate] = useUpdateReady();
  const [slow, dismissSlow] = useSlowScreens();
  const [syncStatus] = useSyncStatus();
  const [seenConflicts, setSeenConflicts] = useState(0);
  const conflicts = syncStatus?.conflicts ?? 0;
  const toasts: Toast[] = [
    issue && { id: 'issue', tone: 'error' as const, ...issue, action: ['Copy', () => void navigator.clipboard.writeText(`${issue.title}\n${issue.detail}`)] as [string, () => void], dismiss: onDismissIssue },
    slow && { id: 'slow', tone: 'notice' as const, title: 'The screens are drawing slowly', detail: `${slow}. Use a still background, or turn off glow and shadow in Settings, Projection.`,
      action: ['Open', () => onSettings('projection')] as [string, () => void], dismiss: dismissSlow },
    checkProblems > 0 && { id: 'check', tone: 'notice' as const, title: `${plural(checkProblems, 'thing needs', 'things need')} attention before the service`,
      detail: 'The service check found something to look at. Nothing here stops you from going live.', action: ['Review', onCheck] as [string, () => void], dismiss: onDismissCheck },
    conflicts > 0 && conflicts !== seenConflicts && { id: 'sync', tone: 'notice' as const, title: `${plural(conflicts, 'change clashes', 'changes clash')} with the online copy`,
      detail: 'The same thing was changed on this computer and online at the same time. Choose which version to keep.',
      action: ['Review', () => onSettings('sync')] as [string, () => void], dismiss: () => setSeenConflicts(conflicts) },
    updateReady && { id: 'update', tone: 'notice' as const, title: `PALTO ${updateReady} is ready to install`,
      detail: 'Install it from Settings, System once the service is over.', action: ['Open', () => onSettings('system')] as [string, () => void], dismiss: dismissUpdate },
  ].filter(Boolean) as Toast[];
  if (!toasts.length) return null;
  return <div className="toasts">{toasts.map(toast => <div key={toast.id} className="toast" data-tone={toast.tone} role={toast.tone === 'error' ? 'alert' : 'status'}>
    <div className="toast-text"><strong>{toast.title}</strong><p>{toast.detail}</p></div>
    {toast.action && <button className="toast-action" onClick={toast.action[1]}>{toast.action[0]}</button>}
    <button className="toast-close" aria-label={`Dismiss: ${toast.title}`} onClick={toast.dismiss}><Icon name="close"/></button>
  </div>)}</div>;
}
