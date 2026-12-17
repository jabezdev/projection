import { keyName, keyPrefersFlats, parseKey, shiftKey } from './chordMath';
import type { ServiceItem } from '../api/models';

export function stepKey(key: string | undefined, semitones: number): string | undefined {
  const parsed = parseKey(key);
  if (!parsed) return undefined;
  const moved = shiftKey(parsed, semitones);
  return keyName(moved, keyPrefersFlats(moved));
}

export function withKey(source: ServiceItem, key: string | undefined, libraryKey: string | undefined): ServiceItem {
  if (source.content.kind !== 'song') return source;
  return { ...source, content: { ...source.content, key: key && key !== libraryKey ? key : undefined } };
}
