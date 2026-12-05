import { useState } from 'react';
import { Btn, Col, Muted, Row, Tabs, Tag } from '../../kit';
import { BackgroundPick, Canvas, Frame, GraphicProps, useSheet } from '../song-editor-r2/shell';
import { WordsPage } from './shell';

export const title = 'Graphics as layers';
export const idea = 'The Graphics page works like a layer stack: the Lyrics layer is locked at the bottom (edit it on page 1), the background under it, and each ✦ graphic is a layer on top. On the left, the slides are listed by part, with ✦ where a graphic fires.';

export default function Variant() {
  const s = useSheet();
  const [page, setPage] = useState('2, Graphics');
  const cue = s.cueAt(s.at.code, s.at.slide);
  return <Frame s={s} extra={<Tabs tabs={['1, Words', '2, Graphics']} active={page} onChange={setPage}/>}>
    {page === '1, Words' ? <WordsPage s={s}/> : <Row grow gap={12}>
      <Col w={190} gap={4} scroll>
        <Muted>SLIDES BY PART</Muted>
        {s.parts.map(p => <Col key={p.code} gap={2}>
          <Row center gap={4}><Tag>{p.code}</Tag><b>{p.kind}</b></Row>
          {p.slides.map((t, i) => <div key={i} className={`wf-list-item${s.at.code === p.code && s.at.slide === i ? ' is-sel' : ''}`} onClick={() => s.look(p.code, i)}>
            <span className="wf-grow" style={{ fontSize: 11 }}>{t.split('\n')[0]}</span>{s.cueAt(p.code, i) && <b>✦</b>}
          </div>)}
        </Col>)}
      </Col>
      <Col grow><Canvas s={s} size={28}/></Col>
      <Col w={300} gap={8}>
        <b>Layers on {s.at.code},{s.at.slide + 1}</b>
        <Col gap={0}>
          {cue && <div className={`wf-list-item${s.sel === cue.id ? ' is-sel' : ''}`} onClick={() => s.setSel(cue.id)}>✦ <b className="wf-grow">{cue.label}</b><Muted>{cue.look}</Muted><span>◉</span></div>}
          <div className="wf-list-item"><span className="wf-grow">¶ Lyrics</span><Muted>locked, page 1</Muted></div>
          <div className="wf-list-item"><span className="wf-grow">▦ Background</span><Muted>Sunrise loop</Muted></div>
        </Col>
        <Btn small onClick={s.add} disabled={!!cue}>+ ✦ Graphic layer</Btn>
        <GraphicProps s={s}/>
        <BackgroundPick/>
      </Col>
    </Row>}
  </Frame>;
}
