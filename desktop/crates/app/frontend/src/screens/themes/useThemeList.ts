import { useEffect, useRef, useState } from 'react';
import type { Theme } from '../../api/motion';
import { listThemes } from '../../api/themes';

const EVENT = 'palto-themes-changed';
let shared: Theme[] = [];
let pending: Promise<Theme[]> | null = null;
const fetchThemes = () => pending ??= listThemes().then(list => { shared = list; return list; }).finally(() => { pending = null; });

export const isStageLayout = (theme: Theme) => theme.layout?.kind === 'stage';

export function themesChanged() { window.dispatchEvent(new Event(EVENT)); }

export function useThemeList(onError?: (message: string) => void) {
  const [themes, setThemes] = useState<Theme[]>(shared);
  const report = useRef(onError);
  useEffect(() => { report.current = onError; });
  useEffect(() => {
    let alive = true;
    const load = () => void fetchThemes().then(list => { if (alive) setThemes(list); }).catch(e => report.current?.(String(e)));
    load();
    window.addEventListener(EVENT, load);
    return () => { alive = false; window.removeEventListener(EVENT, load); };
  }, []);
  return themes;
}
