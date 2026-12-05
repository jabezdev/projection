import { useState } from 'react';
import { Btn, Col, Muted, Row, Tabs } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor } from '../_song-editor-r6/shell';
import { CueCanvas, CueProps, CueRow, PhaseBar, Phases, Transport, useCues, usePreview, ZoomBar, Zoomed } from '../_song-editor-r6/cues';

export const title = 'Panel tabs: Cue, Animation';
export const idea = 'The right panel splits into two tabs. Cue holds the words, preset, place on screen and when it fires. Animation holds the In, Hold and Out effects with the player and phase bar on top, so you tune the motion and watch it in one place.';

export default function Variant() {
  const s = useSheet();
  const cx = useCues(s);
  const pv = usePreview(cx.c);
  const [zoom, setZoom] = useState('Slides');
  const [tab, setTab] = useState('Animation');
  return <Editor s={s} page="Graphics">
    <Row grow gap={12}>
      <Col w={290} gap={4} scroll>
        <Row center><b className="wf-grow">Cues</b><Btn small onClick={cx.add}>+ Cue</Btn></Row>
        {cx.order.map((c, i) => <CueRow key={c.id} cx={cx} c={c} n={i + 1}/>)}
      </Col>
      <CueCanvas s={s} cx={cx} w={600} scale={0.28} pv={pv}/>
      <Col grow gap={6}>
        <Tabs tabs={['Cue', 'Animation']} active={tab} onChange={setTab}/>
        <Col grow scroll gap={8}>
          {tab === 'Cue' ? <CueProps s={s} cx={cx} phases={false}/> : cx.c ? <>
            <Transport pv={pv}/>
            <PhaseBar c={cx.c} pv={pv} h={38}/>
            <Phases cx={cx}/>
          </> : <Muted>Select a cue.</Muted>}
        </Col>
      </Col>
    </Row>
    <Col gap={4} style={{ borderTop: '2px solid #111', paddingTop: 6 }}>
      <ZoomBar zoom={zoom} setZoom={setZoom} cx={cx}/>
      <Zoomed s={s} cx={cx} zoom={zoom} h={48}/>
    </Col>
  </Editor>;
}
