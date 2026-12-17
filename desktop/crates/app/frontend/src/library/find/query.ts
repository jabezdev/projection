import type { Doc, Index, Unit } from './index.ts';
import { compact, wordsOf } from './fold.ts';
import { matcherFor, type Matcher } from './match.ts';

export type Hit = { sectionId: string; slide: number; text: string };
export type Scored = { doc: Doc; score: number; hit?: Hit };

const CODE_QUERY = /^\p{L}*\d+\p{L}?$/u;

function best(words: Iterable<string>, matcher: Matcher): number {
  let top = 0;
  for (const word of words) { const strength = matcher.words.get(word); if (strength && strength > top) { top = strength; if (top === 3) break; } }
  return top;
}

function fieldScore(doc: Doc, matcher: Matcher): number {
  const title = best(doc.titleWords, matcher);
  if (title) return 40 * title + 20;
  const extra = best(doc.extraWords, matcher);
  if (extra) return 20 * extra + 10;
  let lyric = 0;
  for (const unit of doc.units) { lyric = Math.max(lyric, best(unit.words, matcher)); if (lyric === 3) break; }
  return lyric * 7;
}

function lineText(unit: Unit, matchers: Matcher[]): string {
  let chosen = unit.lines[0];
  let top = -1;
  for (const line of unit.lines) {
    const words = wordsOf(line);
    const count = matchers.filter(m => best(words, m)).length;
    if (count > top) { top = count; chosen = line; }
  }
  return chosen;
}

function hitOf(doc: Doc, matchers: Matcher[], phrase: string): Hit | undefined {
  let chosen: Unit | undefined;
  let top = 0;
  for (const unit of doc.units) {
    let count = matchers.filter(m => best(unit.words, m)).length;
    if (count && unit.folded.includes(phrase)) count += matchers.length + 1;
    if (count > top) { top = count; chosen = unit; }
  }
  return chosen ? { sectionId: chosen.sectionId, slide: chosen.slide, text: lineText(chosen, matchers) } : undefined;
}

export function runQuery(query: string, index: Index): Scored[] {
  const tokens = wordsOf(query);
  if (!tokens.length) return index.docs.map(doc => ({ doc, score: 0 }));
  const phrase = tokens.join(' ');
  const joined = compact(query);
  const codeQuery = CODE_QUERY.test(joined);
  const matchers = tokens.map(token => matcherFor(token, index));
  const smallest = matchers.reduce((a, b) => a.docs.size <= b.docs.size ? a : b);
  const out: Scored[] = [];
  for (const id of smallest.docs) {
    const doc = index.docs[id];
    let score = 0;
    if (!matchers.every(matcher => { const value = fieldScore(doc, matcher); score += value; return value > 0; })) continue;
    if (doc.titleFolded === phrase) score += 400;
    else if (doc.titleFolded.startsWith(phrase)) score += 200;
    else if (doc.titleFolded.includes(phrase)) score += 100;
    if (codeQuery && doc.codes.includes(joined)) score += 600;
    const inTitle = matchers.every(m => best(doc.titleWords, m));
    out.push({ doc, score, hit: doc.units.length && !inTitle ? hitOf(doc, matchers, phrase) : undefined });
  }
  return out;
}
