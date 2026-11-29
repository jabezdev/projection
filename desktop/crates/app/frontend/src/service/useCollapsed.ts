import { useCallback, useState } from 'react';

const KEY = 'palto.collapsedSections';

function read(): Set<string> {
  try { return new Set(JSON.parse(window.localStorage.getItem(KEY) ?? '[]') as string[]); } catch { return new Set(); }
}

export function useCollapsed(): [Set<string>, (id: string | string[], collapsed: boolean) => void] {
  const [ids, setIds] = useState(read);
  const set = useCallback((id: string | string[], collapsed: boolean) => setIds(current => {
    const next = new Set(current);
    for (const key of typeof id === 'string' ? [id] : id) {
      if (collapsed) next.add(key); else next.delete(key);
    }
    try { window.localStorage.setItem(KEY, JSON.stringify([...next].slice(-500))); } catch { return next; }
    return next;
  }), []);
  return [ids, set];
}
