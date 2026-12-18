import type { Look, OutputConfig } from './outputState';

export const LOOK_KEYS = [
  'font', 'size', 'weight', 'italic', 'caps', 'color', 'align', 'vertical', 'marginX', 'marginY', 'lineHeight', 'letterSpacing',
  'border', 'borderColor', 'boxColor', 'boxOpacity', 'transition', 'transitionKind', 'transitionEasing', 'transitionDirection',
  'textShadow', 'shadowSize', 'shadowOffsetX', 'shadowOffsetY', 'shadowColor', 'shadowOpacity', 'textOutline', 'outlineWidth',
  'outlineColor', 'textGlow', 'glowSize', 'glowColor', 'glowOpacity',
  'verseNumbers', 'verseNumberColor', 'redLetter', 'redLetterColor', 'referencePosition', 'showTranslationName', 'versesPerSlide',
] as const satisfies readonly (keyof OutputConfig)[];

function decode(old: unknown, raw: string) {
  if (typeof old === 'boolean') return raw === 'true';
  if (typeof old === 'number') { const n = Number(raw); return Number.isFinite(n) ? n : old; }
  return raw;
}

export function withChanges(config: OutputConfig, changes: Record<string, string> | undefined): OutputConfig {
  if (!changes) return config;
  const next: Record<string, unknown> = { ...config };
  for (const key of LOOK_KEYS) if (key in changes) next[key] = decode(config[key], changes[key]);
  return next as OutputConfig;
}

export function changesFrom(config: OutputConfig, base: OutputConfig): Record<string, string> {
  return Object.fromEntries(LOOK_KEYS.filter(key => config[key] !== base[key]).map(key => [key, String(config[key])]));
}

export const bibleLook = (config: OutputConfig, id: string | undefined): Look | undefined => id ? config.bibleLooks?.find(l => l.id === id) : undefined;
export const withBibleLook = (config: OutputConfig, id: string | undefined) => withChanges(config, bibleLook(config, id)?.changes);

export const lookOf = (config: OutputConfig, id: string | undefined): Look | undefined => (id ? config.looks?.find(l => l.id === id) : undefined) ?? config.looks?.find(l => l.id === config.defaultLook);
export const withDefaultLook = (config: OutputConfig) => withChanges(config, lookOf(config, undefined)?.changes);
export const scriptureConfig = (config: OutputConfig, look: string | undefined) => bibleLook(config, look) ? withBibleLook(config, look) : withDefaultLook(config);
export const withSongLook = (config: OutputConfig, look: { id?: string; changes?: Record<string, string> } | undefined) => withChanges(withChanges(config, lookOf(config, look?.id)?.changes), look?.changes);
