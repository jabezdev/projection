import type { ReactNode } from 'react';
import { Btn, Check, Col, Field, Grid, H, Img, Muted, Output, Pop, Row, Spacer, Tabs } from '../../kit';
import { entryTitle, entryUsedIn, slidesOf, type Entry } from '../../data/library';
import { Facts } from '../library/shell';
import { collections, tagsOf } from '../library-r2/shell';

export function Preview({ entry, cols = 2 }: { entry: Entry; cols?: number }) {
  if (entry.type === 'media') return <Col gap={4}><Img label={entry.media.missing ? 'MISSING FILE' : `${entry.media.kind} player`}/>{entry.media.kind !== 'Image' && <Row center gap={4}><Btn small>▶</Btn><div className="wf-grow" style={{ borderTop: '2px solid #111' }}/><Muted>{entry.media.length}</Muted></Row>}</Col>;
  return <Col gap={6}>{entry.song.order.map((code, i) => {
    const part = entry.song.parts.find(p => p.code === code)!;
    return <Row key={i} gap={6}><Muted>{code}</Muted><Grid cols={cols} gap={4} style={{ flex: 1 }}>{slidesOf(part).map((t, j) => <Output key={j} name={`${code}/${j + 1}`}><span style={{ fontSize: 9, whiteSpace: 'pre-line' }}>{t}</span></Output>)}</Grid></Row>;
  })}</Col>;
}

export function Info({ entry }: { entry: Entry }) {
  return <Col gap={6}>
    <Field label="Title" value={entryTitle(entry)}/>
    <Facts entry={entry}/>
    {entry.type === 'media' && <Row gap={4}><Btn small>Show in folder</Btn><Btn small>Replace file…</Btn></Row>}
  </Col>;
}

export function UsedIn({ entry }: { entry: Entry }) {
  const used = entryUsedIn(entry);
  return <Col gap={4}>{used.length ? used.map(s => <div key={s} className="wf-list-item"><span className="wf-grow">{s}</span><Btn small>Open ›</Btn></div>) : <Muted>Not used in any service yet.</Muted>}</Col>;
}

export const CollectionsTab = ({ entry }: { entry: Entry }) => <Col gap={4}>{collections.map(c => <Check key={c} label={c} on={tagsOf(entry).includes(c)}/>)}<Btn small>+ New collection</Btn></Col>;

export const baseTabs = (entry: Entry): Record<string, ReactNode> => ({
  Preview: <Preview entry={entry}/>, Info: <Info entry={entry}/>, 'Used in': <UsedIn entry={entry}/>, Collections: <CollectionsTab entry={entry}/>,
});

export function Inspector({ entry, pages, tab, setTab, onClose, w = 400, grow, head }: { entry: Entry; pages: Record<string, ReactNode>; tab: string; setTab: (t: string) => void; onClose?: () => void; w?: number; grow?: boolean; head?: ReactNode }) {
  const names = Object.keys(pages);
  const active = names.includes(tab) ? tab : names[0];
  return <Col w={grow ? undefined : w} grow={grow} gap={8} style={{ borderLeft: '1.5px solid #111', paddingLeft: 10 }}>
    <Row center gap={4}><H>{entryTitle(entry)}</H><Spacer/>{head}{onClose && <Btn small onClick={onClose}>✕</Btn>}</Row>
    <Tabs tabs={names} active={active} onChange={setTab}/>
    <Col grow scroll>{pages[active]}</Col>
    <Row gap={4}><Btn grow>+ Add to service</Btn>{entry.type === 'song' && <Btn grow>Edit song</Btn>}<Pop label="⋯" up right>{['Duplicate', 'Delete'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop></Row>
  </Col>;
}
