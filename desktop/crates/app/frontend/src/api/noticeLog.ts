import { useSyncExternalStore } from 'react';
import type { Issue } from './issues';

export type Notice = Issue & { at: number };

const LIMIT = 40;
let notices: Notice[] = [];
const listeners = new Set<() => void>();

export function recordNotice(issue: Issue, at = Date.now()) {
  const last = notices[0];
  if (last && last.title === issue.title && last.detail === issue.detail) return;
  notices = [{ ...issue, at }, ...notices].slice(0, LIMIT);
  listeners.forEach(listener => listener());
}

export function currentNotices() {
  return notices;
}

export function clearNotices() {
  notices = [];
  listeners.forEach(listener => listener());
}

export function noticesText(list: Notice[]) {
  return list.map(notice => `${new Date(notice.at).toLocaleTimeString()}  ${notice.title}\n    ${notice.detail}`).join('\n');
}

export function useNotices() {
  return useSyncExternalStore(listener => { listeners.add(listener); return () => { listeners.delete(listener); }; }, () => notices);
}
