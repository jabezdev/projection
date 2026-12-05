import type { ComponentType } from 'react';
import { areaNames } from './areas';

export type TopicMeta = { title: string; question: string; size?: [number, number]; order?: number; area?: string; round?: number; part?: string; final?: boolean };
export type Variant = { id: string; title: string; idea: string; Component: ComponentType };
export type Topic = TopicMeta & { id: string; size: [number, number]; area: string; round: number; part: string; variants: Variant[] };
export type Round = { area: string; round: number; topics: Topic[] };
export type Area = { id: string; title: string; rounds: Round[] };

type VariantModule = { default: ComponentType; title?: string; idea?: string };

const topicModules = import.meta.glob<{ default: TopicMeta }>('../topics/*/topic.ts', { eager: true });
const variantModules = import.meta.glob<VariantModule>('../topics/*/v*.tsx', { eager: true });

const folder = (path: string) => path.split('/').at(-2)!;
const file = (path: string) => path.split('/').at(-1)!.replace(/\.tsx$/, '');
const natural = (a: string, b: string) => a.localeCompare(b, undefined, { numeric: true });
const pretty = (id: string) => id.replace(/-/g, ' ').replace(/^./, c => c.toUpperCase());

function placeOf(id: string, meta: TopicMeta) {
  const [, base = id, round = '1', part = ''] = id.match(/^(.*?)-r(\d+)(?:-(.+))?$/) ?? [];
  return { area: meta.area ?? base, round: meta.round ?? Number(round), part: meta.part ?? (part && pretty(part)) };
}

const all: Topic[] = Object.entries(topicModules).map(([path, mod]) => {
  const id = folder(path);
  const variants = Object.entries(variantModules)
    .filter(([variantPath]) => folder(variantPath) === id)
    .sort(([a], [b]) => natural(file(a), file(b)))
    .map(([variantPath, v]) => ({ id: file(variantPath), title: v.title ?? file(variantPath), idea: v.idea ?? '', Component: v.default }));
  return { ...mod.default, ...placeOf(id, mod.default), id, size: mod.default.size ?? [1440, 810], variants };
});

const areaOrder = (id: string) => areaNames[id]?.order ?? 99;

export const areas: Area[] = [...new Set(all.map(t => t.area))]
  .sort((a, b) => areaOrder(a) - areaOrder(b) || natural(a, b))
  .map(area => {
    const mine = all.filter(t => t.area === area);
    const rounds = [...new Set(mine.map(t => t.round))].sort((a, b) => a - b).map(round => ({
      area, round,
      topics: mine.filter(t => t.round === round).sort((a, b) => (a.order ?? 99) - (b.order ?? 99) || natural(a.id, b.id)),
    }));
    return { id: area, title: areaNames[area]?.title ?? rounds[0].topics[0].title, rounds };
  });

export const topics: Topic[] = areas.flatMap(a => a.rounds.flatMap(r => r.topics));

export const roundOf = (topic: Topic) => areas.find(a => a.id === topic.area)!.rounds.find(r => r.round === topic.round)!;
export const areaOf = (topic: Topic) => areas.find(a => a.id === topic.area)!;
