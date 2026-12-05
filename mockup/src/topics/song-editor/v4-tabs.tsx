import { useState } from 'react';
import { Btn, Col, Field, Muted, Row, Spacer, Tabs } from '../../kit';
import { Arrangement, BackgroundPick, Credits, EditorBar, Frame, Graphics, LyricCard, PartPalette, Preview, useSong } from './shell';
import { backgrounds } from '../../data/library';

export const title = 'Tabs: one job each';
export const idea = 'Split the editor into tabs (Words, Order, Look, Graphics, Details) so each page does one job with a big preview always on the right. Less on screen at once; new songs walk the tabs left to right.';

export default function Variant() {
  const s = useSong();
  const [tab, setTab] = useState('Words');
  return <Frame>
    <EditorBar s={s}/>
    <Tabs tabs={['Words', 'Order', 'Look', 'Graphics', 'Details']} active={tab} onChange={setTab}/>
    <Row grow gap={14}>
      <Col grow scroll gap={8}>
        {tab === 'Words' && <><Row center gap={6}><Muted>A blank line starts a new slide</Muted><Spacer/><PartPalette s={s}/></Row>{s.parts.map(p => <LyricCard key={p.code} s={s} part={p}/>)}</>}
        {tab === 'Order' && <>
          <Muted>The order the parts are sung in. Click a part to preview it; drag to move.</Muted>
          <Arrangement s={s} big/>
          <Row gap={4}><Btn small>Reset to written order</Btn><Btn small>Add chorus after every verse</Btn></Row>
        </>}
        {tab === 'Look' && <>
          <BackgroundPick s={s}/>
          <Row wrap gap={8}>{backgrounds.map(b => <Btn key={b} on={s.background === b} onClick={() => s.setBackground(b)}>{b}</Btn>)}</Row>
          <Muted>Text style comes from Settings → Projection. Override for this song:</Muted>
          <Row gap={4}><Btn small>Size</Btn><Btn small>Position</Btn><Btn small>Lines per slide</Btn></Row>
        </>}
        {tab === 'Graphics' && <Graphics s={s}/>}
        {tab === 'Details' && <><Field label="Title" value={s.song.title}/><Credits/><Muted>Used in 2 services. Last used 30 Nov.</Muted></>}
      </Col>
      <Col w={520} gap={8}>
        <Preview s={s}/>
        <Row wrap gap={2}>{s.order.map((c, i) => <Btn key={i} small tally={s.at.code === c && 'sel'} onClick={() => s.look(c)}>{c}</Btn>)}</Row>
        <Muted>Preview steps through the song in sung order.</Muted>
      </Col>
    </Row>
  </Frame>;
}
