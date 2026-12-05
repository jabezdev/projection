import type { SyncStatus } from '../../../api/models';
import type { IconName } from '../../../ui/Icons';

export type SyncTone = 'off' | 'ok' | 'busy' | 'warn' | 'error';

export function syncLabel(status: SyncStatus | null): { text: string; detail: string; tone: SyncTone; icon: IconName } {
  if (!status?.paired || status.state === 'off') return { text: 'Sync is off', detail: 'This computer keeps its library and services to itself.', tone: 'off', icon: 'cloud-off' };
  if (status.state === 'error') return { text: 'Sync stopped', detail: status.error || 'Something went wrong while syncing.', tone: 'error', icon: 'cloud-alert' };
  if (status.conflicts) return { text: 'Sync needs you', detail: `${status.conflicts} change${status.conflicts > 1 ? 's were' : ' was'} made here and online at the same time.`, tone: 'warn', icon: 'cloud-alert' };
  if (status.offline || status.state === 'offline') return { text: 'Working offline', detail: 'Changes are kept here and sent when you are back online.', tone: 'warn', icon: 'cloud-off' };
  if (status.state === 'syncing' || status.uploads || status.downloads) return { text: 'Syncing', detail: 'Sending and receiving changes.', tone: 'busy', icon: 'cloud-sync' };
  if (status.pending) return { text: 'Waiting to sync', detail: `${status.pending} change${status.pending > 1 ? 's' : ''} not sent yet.`, tone: 'busy', icon: 'cloud' };
  return { text: 'Up to date', detail: 'Everything here matches the cloud.', tone: 'ok', icon: 'cloud-check' };
}

export const stamp = (ms?: number) => ms ? new Date(ms).toLocaleString(undefined, { weekday: 'short', hour: 'numeric', minute: '2-digit' }) : 'Never';
