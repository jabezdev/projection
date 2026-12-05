import { useState } from 'react';
import { Btn, Col, Muted, Output, Row, Spacer, Tabs } from '../../kit';
import { BackgroundPick, Canvas, Frame, GraphicProps, useSheet, type Sheet } from '../song-editor-r2/shell';
import { WordsPage } from './shell';

export const title = 'Graphics on a timeline';
export const idea = 'Page tabs at the top. The Graphics page borrows Resolve’s timeline: a Lyrics track of every slide in sung order, and a Graphics track above it where each ✦ clip sits over the slide it fires on, as long as its auto-out. Click a gap in the Graphics track to add one.';

function Timeline({ s }: { s: Sheet }) {
  return <Col gap={2} style={{ borderTop: '2px solid #111', paddingTop: 4 }}>
    <Row center gap={4}><Muted>V1 PC C V2 PC C B C</Muted><Spacer/><Muted>Zoom</Muted><Btn small>−</Btn><Btn small>+</Btn></Row>
    {(['Graphics', 'Lyrics'] as const).map(track => <Row key={track} gap={2} h={track === 'Lyrics' ? 62 : 34}>
      <Col w={70} style={{ justifyContent: 'center' }}><b style={{ fontSize: 11 }}>{track === 'Graphics' ? '✦ Graphics' : '¶ Lyrics'}</b></Col>
      {s.strip.map((x, i) => {
        const cue = s.cueAt(x.code, x.slide);
        const here = s.at.code === x.code && s.at.slide === x.slide;
        if (track === 'Lyrics') return <div key={i} style={{ flex: '1 1 0', minWidth: 0, cursor: 'pointer' }} className={here ? 'is-sel' : undefined} onClick={() => s.look(x.code, x.slide)}><Output name={`${x.code}/${x.slide + 1}`}><span style={{ fontSize: 7 }}>{x.text.split('\n')[0]}</span></Output></div>;
        return <div key={i} style={{ flex: '1 1 0', minWidth: 0, border: cue ? '2px solid #111' : '1px dashed #bbb', background: cue && s.sel === cue.id ? '#111' : undefined, color: cue && s.sel === cue.id ? '#fff' : undefined, display: 'grid', placeItems: 'center', fontSize: 10, cursor: 'pointer' }}
          onClick={() => { s.look(x.code, x.slide); if (!cue) s.add(); }}>{cue ? `✦ ${cue.label}${cue.out ? ` ${cue.out}s` : ''}` : '+'}</div>;
      })}
    </Row>)}
  </Col>;
}

export default function Variant() {
  const s = useSheet();
  const [page, setPage] = useState('1, Words');
  return <Frame s={s} extra={<Tabs tabs={['1, Words', '2, Graphics']} active={page} onChange={setPage}/>}>
    {page === '1, Words' ? <WordsPage s={s}/> : <>
      <div className="wf-row wf-grow" style={{ gap: 12 }}>
        <Col grow><Canvas s={s} size={26}/></Col>
        <Col w={320} gap={8}><GraphicProps s={s}/><BackgroundPick/></Col>
      </div>
      <Timeline s={s}/>
    </>}
  </Frame>;
}
