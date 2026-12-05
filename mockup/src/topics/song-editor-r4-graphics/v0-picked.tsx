import { useState } from 'react';
import { Btn, Col, Muted, Row, Segmented, Spacer, Tabs } from '../../kit';
import { backgrounds } from '../../data/library';
import { BackgroundPick, Canvas, Filmstrip, Frame, GraphicProps, useSheet } from '../song-editor-r2/shell';
import { SimpleParts, WordsPage } from '../song-editor-r3/shell';

export const title = 'Picked: three pages';
export const idea = 'Three pages in working order, like Resolve’s Cut → Color → Fusion: Words, then Look (background and this song’s text overrides), then Graphics. Each page has one job and a “Next” button; any page can be opened directly.';

const pages = ['1, Words', '2, Look', '3, Graphics'];

export default function Variant() {
  const s = useSheet();
  const [page, setPage] = useState(pages[2]);
  const i = pages.indexOf(page);
  return <Frame s={s} extra={<Tabs tabs={pages} active={page} onChange={setPage}/>}>
    {i === 0 && <WordsPage s={s}/>}
    {i === 1 && <Row grow gap={12}>
      <Col w={300} gap={8}>
        <BackgroundPick/>
        <Row wrap gap={4}>{backgrounds.map(b => <Btn key={b} small on={b === 'Sunrise loop'}>{b}</Btn>)}</Row>
        <Muted>Text style comes from Settings → Projection. For this song only:</Muted>
        <Row center gap={4}><Muted>Size</Muted><Segmented options={['S', 'M', 'L']} value="M" onChange={() => {}}/></Row>
        <Row center gap={4}><Muted>Position</Muted><Segmented options={['Top', 'Middle', 'Lower']} value="Middle" onChange={() => {}}/></Row>
      </Col>
      <Col grow><Canvas s={s} size={26} hint={false} graphics={false}/></Col>
    </Row>}
    {i === 2 && <>
      <div className="wf-row wf-grow" style={{ gap: 12 }}>
        <SimpleParts s={s} marks/>
        <Col grow><Canvas s={s} size={28}/></Col>
        <Col w={300} gap={8}><GraphicProps s={s}/></Col>
      </div>
      <Filmstrip s={s}/>
    </>}
    <Row gap={6}>{i > 0 && <Btn onClick={() => setPage(pages[i - 1])}>‹ {pages[i - 1]}</Btn>}<Spacer/>{i < 2 && <Btn on onClick={() => setPage(pages[i + 1])}>Next: {pages[i + 1]} ›</Btn>}</Row>
  </Frame>;
}
