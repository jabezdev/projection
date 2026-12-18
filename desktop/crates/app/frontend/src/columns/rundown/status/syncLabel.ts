import type { SyncStatus } from '../../../api/models';
import type { IconName } from '../../../ui/Icons';
import { t, tp, locale } from '../../../i18n';

export type SyncTone = 'off' | 'ok' | 'busy' | 'warn' | 'error';

export function syncLabel(status: SyncStatus | null): { text: string; detail: string; tone: SyncTone; icon: IconName } {
  if (!status?.paired || status.state === 'off') return { text: t("Sync is off"), detail: t("This computer keeps its library and services to itself."), tone: 'off', icon: 'cloud-off' };
  if (status.state === 'error') return { text: t("Sync stopped"), detail: status.error || t("Something went wrong while syncing."), tone: 'error', icon: 'cloud-alert' };
  if (status.conflicts) return { text: t("Sync needs you"), detail: tp(status.conflicts, "{n} change was made here and online at the same time.", "{n} changes were made here and online at the same time."), tone: 'warn', icon: 'cloud-alert' };
  if (status.offline || status.state === 'offline') return { text: t("Working offline"), detail: t("Changes are kept here and sent when you are back online."), tone: 'warn', icon: 'cloud-off' };
  if (status.state === 'syncing' || status.uploads || status.downloads) return { text: t("Syncing"), detail: t("Sending and receiving changes."), tone: 'busy', icon: 'cloud-sync' };
  if (status.pending) return { text: t("Waiting to sync"), detail: tp(status.pending, "{n} change not sent yet.", "{n} changes not sent yet."), tone: 'busy', icon: 'cloud' };
  return { text: t("Up to date"), detail: t("Everything here matches the cloud."), tone: 'ok', icon: 'cloud-check' };
}

export const stamp = (ms?: number) => ms ? new Date(ms).toLocaleString(locale(), { weekday: 'short', hour: 'numeric', minute: '2-digit' }) : t("Never");
