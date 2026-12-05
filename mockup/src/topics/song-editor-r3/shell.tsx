import type { ReactNode } from 'react';
import { Btn, Col, Muted, Row, Spacer } from '../../kit';
import { BackgroundPick, Canvas, Order, SheetText, type Sheet } from '../song-editor-r2/shell';

export function SimpleParts({ s, marks }: { s: Sheet; marks?: boolean }) {
  return <Col w={130} gap={4}>
    <Muted>PARTS</Muted>
    {s.parts.map(p => <Btn key={p.code} small tally={s.at.code === p.code && 'sel'} onClick={() => s.look(p.code)}>{p.code}, {p.kind}{marks && s.cues.some(c => c.code === p.code) ? ' ✦' : ''}</Btn>)}
    <Muted>Found automatically. Click to jump; right-click to rename.</Muted>
  </Col>;
}

export function WordsPage({ s }: { s: Sheet }) {
  return <>
    <Order s={s}/>
    <Row grow gap={12}>
      <SimpleParts s={s}/>
      <SheetText s={s}/>
      <Col w={420} gap={8}>
        <Canvas s={s} size={16} hint={false} graphics={false}/>
        <Muted>Plain lyrics as they will look. Graphics are added on the next page.</Muted>
        <BackgroundPick/>
      </Col>
    </Row>
  </>;
}

export function PageBar({ pages, page, setPage, right }: { pages: string[]; page: string; setPage: (p: string) => void; right?: ReactNode }) {
  return <Row center gap={0} style={{ borderTop: '2px solid #111', paddingTop: 6 }}>
    <Spacer/>
    {pages.map((p, i) => <Btn key={p} big on={p === page} onClick={() => setPage(p)}>{i + 1}, {p}</Btn>)}
    <Spacer/>{right}
  </Row>;
}
