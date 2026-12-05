import { useState } from 'react';
import { Btn, Col, Field, Img, Muted, Output, Row, Spacer, Tag, type Tally } from '../../kit';
import { count, entries, entryId, entryKind, entryTitle, entryUsedIn, filters, firstLine, matches, type Entry, type Filter } from '../../data/library';

export function useLibrary(start: string | null = 'morning') {
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState<Filter>('All');
  const [selected, setSelected] = useState<string | null>(start);
  const list = entries.filter(e => matches(e, filter, query));
  const current = entries.find(e => entryId(e) === selected) ?? null;
  return { query, setQuery, filter, setFilter, selected, setSelected, list, current, pick: (e: Entry) => setSelected(entryId(e)) };
}
export type Library = ReturnType<typeof useLibrary>;

export function Thumb({ entry, tally, onClick, h }: { entry: Entry; tally?: Tally; onClick?: () => void; h?: number }) {
  if (entry.type === 'media') return <Img label={entry.media.missing ? `${entry.media.kind}, MISSING` : entry.media.kind} tally={tally} onClick={onClick} h={h}/>;
  return <div onClick={onClick} style={{ cursor: onClick ? 'pointer' : undefined, height: h }} className={tally === 'sel' ? 'is-sel' : undefined}>
    <Output name="Song"><span style={{ fontSize: 11 }}>{firstLine(entry.song)}</span></Output>
  </div>;
}

export function Tile({ lib, entry }: { lib: Library; entry: Entry }) {
  const sel = lib.selected === entryId(entry);
  return <Col gap={2}>
    <Thumb entry={entry} tally={sel && 'sel'} onClick={() => lib.setSelected(sel ? null : entryId(entry))}/>
    <b>{entryTitle(entry)}</b>
    <Muted>{entry.type === 'song' ? `Song (${entry.song.order.join(' ')})` : entry.media.kind}</Muted>
  </Col>;
}

export function FilterChips({ lib }: { lib: Library }) {
  return <Row gap={2}>{filters.map(f => <Btn key={f} small on={lib.filter === f} onClick={() => lib.setFilter(f)}>{f} <Muted>{count(f)}</Muted></Btn>)}</Row>;
}

export function Search({ lib, placeholder = 'Search titles and lyrics…' }: { lib: Library; placeholder?: string }) {
  return <Field grow placeholder={placeholder} value={lib.query} onChange={lib.setQuery}/>;
}

export const ImportButtons = () => <><Btn>+ New song</Btn><Btn>Import files…</Btn><Btn>Import OpenLyrics…</Btn></>;

export function MissingBanner() {
  return <Row center gap={6} style={{ border: '1.5px dashed #777', padding: '4px 8px' }}>
    <span className="wf-grow">1 file is missing (moved, or on another computer).</span><Btn small>Find them in a folder…</Btn>
  </Row>;
}

export function Facts({ entry }: { entry: Entry }) {
  const used = entryUsedIn(entry);
  const rows: [string, string][] = entry.type === 'song'
    ? [['Type', 'Song'], ['Authors', entry.song.authors], ['CCLI', entry.song.ccli || '—'], ['Copyright', entry.song.copyright || '—'], ['Arrangement', entry.song.order.join(' ')]]
    : [['Type', entry.media.kind], ['File', entry.media.missing ? 'Missing' : entry.media.file], ...(entry.media.length ? [['Length', entry.media.length] as [string, string]] : [])];
  return <Col gap={2}>
    {[...rows, ['Used in', used.length ? used.join(', ') : 'No services'] as [string, string]].map(([k, v]) => <Row key={k} gap={6}><Muted>{k}</Muted><Spacer/><span style={{ textAlign: 'right' }}>{v}</span></Row>)}
  </Col>;
}

export function Details({ entry, onEdit, w = 300 }: { entry: Entry; onEdit?: () => void; w?: number }) {
  return <Col gap={8} w={w} style={{ borderLeft: '1.5px solid #111', paddingLeft: 10 }}>
    <Thumb entry={entry}/>
    {entry.type === 'media' ? <Field label="Title" value={entry.media.title}/> : <b>{entry.song.title}</b>}
    <Facts entry={entry}/>
    <Spacer/>
    <Btn>+ Add to service</Btn>
    {entry.type === 'song' && <Btn onClick={onEdit}>Edit library song</Btn>}
    <Btn>Delete</Btn>
  </Col>;
}

export const kindTag = (entry: Entry) => <Tag>{entryKind(entry)}</Tag>;
