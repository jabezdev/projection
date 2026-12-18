import { DEFAULT_LANGUAGE, detectLanguage, languageInfo } from './languages';
import { installCatalog, type Catalog } from './translate';

const KEY = 'palto.language';

const loaders: Record<string, () => Promise<{ default: Catalog }>> = {
  tl: () => import('./catalogs/tl'),
};

let current = DEFAULT_LANGUAGE;

const stored = () => { try { return localStorage.getItem(KEY); } catch { return null; } };

export async function startLanguage() {
  const info = languageInfo(stored() ?? detectLanguage(navigator.languages ?? [navigator.language]));
  const load = loaders[info.code];
  installCatalog(load ? (await load()).default : {}, info.locale);
  current = info.code;
  document.documentElement.lang = info.code;
  document.documentElement.dir = info.dir;
}

export function setLanguage(code: string) {
  try { localStorage.setItem(KEY, languageInfo(code).code); } catch {}
  window.location.reload();
}

export const language = () => current;
export const locale = () => languageInfo(current).locale;
