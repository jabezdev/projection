export type LanguageInfo = { code: string; name: string; english: string; dir: 'ltr' | 'rtl'; locale: string };

export const LANGUAGES: LanguageInfo[] = [
  { code: 'en', name: 'English', english: 'English', dir: 'ltr', locale: 'en' },
  { code: 'tl', name: 'Tagalog', english: 'Tagalog', dir: 'ltr', locale: 'fil' },
];

export const DEFAULT_LANGUAGE = 'en';

export const languageInfo = (code: string) => LANGUAGES.find(language => language.code === code) ?? LANGUAGES[0];

export function detectLanguage(preferred: readonly string[]) {
  for (const tag of preferred) {
    const base = tag.toLowerCase().split('-')[0];
    const base2 = base === 'fil' ? 'tl' : base;
    if (LANGUAGES.some(language => language.code === base2)) return base2;
  }
  return DEFAULT_LANGUAGE;
}
