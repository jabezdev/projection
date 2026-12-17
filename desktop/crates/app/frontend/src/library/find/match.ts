import { allowedEdits, within } from './fold.ts';
import type { Index } from './index.ts';

export type Strength = 3 | 2 | 1;
export type Matcher = { words: Map<string, Strength>; docs: Set<number> };

export function matcherFor(token: string, index: Index): Matcher {
  const words = new Map<string, Strength>();
  const docs = new Set<number>();
  const edits = allowedEdits(token.length);
  for (const [word, posting] of index.vocab) {
    let strength: Strength | 0 = 0;
    if (word === token) strength = 3;
    else if (word.startsWith(token)) strength = 2;
    else if (edits && (within(token, word, edits) || (token.length >= 4 && word.length > token.length && within(token, word.slice(0, token.length), edits)))) strength = 1;
    if (!strength) continue;
    words.set(word, strength);
    for (const list of [posting.title, posting.extra, posting.lyric]) for (const doc of list) docs.add(doc);
  }
  return { words, docs };
}
