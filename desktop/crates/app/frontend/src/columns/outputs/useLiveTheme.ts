import { useEffect, useState } from 'react';
import type { Theme } from '../../api/motion';
import { listThemes } from '../../api/themes';

export function useLiveTheme(themeId: string | null) {
  const [themes, setThemes] = useState<Record<string, Theme>>({});
  useEffect(() => {
    if (!themeId) return;
    void listThemes().then(list => setThemes(Object.fromEntries(list.map(t => [t.id, t])))).catch(() => {});
  }, [themeId]);
  return themeId ? themes[themeId] ?? null : null;
}
