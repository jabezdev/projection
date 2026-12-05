import { useState } from 'react';
import { Btn, Col, List, Muted } from '../../kit';
import { entries, type Entry } from '../../data/library';

export const types: [string, (e: Entry) => boolean][] = [
  ['All', () => true],
  ['Songs', e => e.type === 'song'],
  ['Videos', e => e.type === 'media' && e.media.kind === 'Video'],
  ['Images', e => e.type === 'media' && e.media.kind === 'Image'],
  ['Audio', e => e.type === 'media' && e.media.kind === 'Audio'],
];
export const smart: [string, (e: Entry) => boolean][] = [
  ['Recently used', e => (e.type === 'song' ? e.song.usedIn : e.media.usedIn).length > 0],
  ['Not used in 6 months', e => e.type === 'song' && (e.song.lastUsed === 'Never' || e.song.lastUsed === '2 Mar')],
  ['Missing files', e => e.type === 'media' && !!e.media.missing],
];
export const collections = ['Background', 'Countdown', 'Praise', 'Worship', 'Pads'];
export const tagged = (tag: string) => (e: Entry) => (e.type === 'song' ? e.song.tags : e.media.tags).includes(tag);
export const tagsOf = (e: Entry) => e.type === 'song' ? e.song.tags : e.media.tags;

export function useView(start = 'All') {
  const [view, setView] = useState(start);
  const test = [...types, ...smart].find(([n]) => n === view)?.[1] ?? tagged(view);
  return { view, setView, test };
}
export type View = ReturnType<typeof useView>;

const n = (t: (e: Entry) => boolean) => <Muted>{entries.filter(t).length}</Muted>;

export function Sidebar({ v, w = 210, collectionsLabel = 'COLLECTIONS', hint = 'Drag tiles onto a collection to file them.' }: { v: View; w?: number; collectionsLabel?: string; hint?: string }) {
  const group = (list: [string, (e: Entry) => boolean][]) => <List items={list.map(([name, t]) => <><span className="wf-grow">{name}</span>{n(t)}</>)} active={list.findIndex(([x]) => x === v.view)} onPick={i => v.setView(list[i][0])}/>;
  return <Col w={w} gap={6} scroll>
    <Muted>LIBRARY</Muted>{group(types)}
    <Muted>SMART LISTS</Muted>{group(smart)}
    <Muted>{collectionsLabel}</Muted>
    <List items={collections.map(c => <><span className="wf-grow">▪ {c}</span>{n(tagged(c))}</>)} active={collections.indexOf(v.view)} onPick={i => v.setView(collections[i])}/>
    <Btn small>+ New collection</Btn>
    <Muted>{hint}</Muted>
  </Col>;
}
