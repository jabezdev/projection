import type { Block, Topic } from './helpTypes';

const textOf = (blocks: Block[]) => blocks.map(block => 'p' in block ? block.p : 'h' in block ? block.h : block.ul.join(' ')).join(' ');

export function searchTopics(query: string, topics: Topic[]): Topic[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (!words.length) return topics;
  const scored = topics.map(topic => {
    const title = topic.title.toLowerCase();
    const rest = `${topic.keywords} ${topic.group} ${textOf(topic.body)}`.toLowerCase();
    if (!words.every(word => title.includes(word) || rest.includes(word))) return null;
    return { topic, score: words.filter(word => title.includes(word)).length * 2 + words.filter(word => topic.keywords.includes(word)).length };
  });
  return scored.filter(entry => entry !== null).sort((a, b) => b.score - a.score).map(entry => entry.topic);
}

const SHORTCUT_WORDS = 'keyboard shortcuts keys hotkeys clicker';

export function shortcutsMatch(query: string): boolean {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  return words.every(word => SHORTCUT_WORDS.includes(word));
}
