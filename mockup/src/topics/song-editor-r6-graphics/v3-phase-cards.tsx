import { useState } from 'react';
import { Btn, Col, Grid, Muted, Output, Row, Segmented, Tag } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor } from '../_song-editor-r6/shell';
import { CueCanvas, CueProps, CueRow, holdFxs, inFxs, outFxs, Transport, useCues, usePreview, ZoomBar, Zoomed, type Cue, type Phase } from '../_song-editor-r6/cues';

export const title = 'In, Hold, Out cards';
export const idea = 'Bold: the animation gets its own row of three cards under the slide, In, Hold and Out, each with a grid of effect thumbnails (like Keynote builds) and its length. The player sits above them and the playing card lights up.';

function Card({ c, pv, phase, title, fxs, value, dur, onFx, onDur, durs }: { c: Cue; pv: ReturnType<typeof usePreview>; phase: Phase; title: string; fxs: string[]; value: string; dur: string; onFx: (f: string) => void; onDur: (d: string) => void; durs: string[] }) {
  return <Col grow gap={4} style={{ border: pv.phase === phase ? '3px solid #111' : '1.5px solid #111', padding: 6 }}>
    <Row center gap={4}><b className="wf-grow">{title}</b><Tag>{value}</Tag><Btn small onClick={() => pv.jump(phase)}>▶</Btn></Row>
    <Grid cols={4} gap={3}>{fxs.map(f => <div key={f} onClick={() => onFx(f)} style={{ cursor: 'pointer', outline: f === value ? '2px solid #111' : undefined }}>
      <Output name=""><span style={{ fontSize: 8 }}>{f}</span></Output>
    </div>)}</Grid>
    <Row center gap={4}><Muted>Length</Muted><Segmented options={durs} value={dur} onChange={onDur}/></Row>
    {phase === 'hold' && <Muted>{c.hold ? `Stays ${c.hold}s, then goes out.` : 'Stays until the slide changes or the operator takes it out.'}</Muted>}
  </Col>;
}

export default function Variant() {
  const s = useSheet();
  const cx = useCues(s);
  const pv = usePreview(cx.c);
  const [zoom, setZoom] = useState('Lines');
  const c = cx.c;
  const set = (p: Partial<Cue>) => c && cx.patch(c.id, p);
  return <Editor s={s} page="Graphics">
    <Row grow gap={12}>
      <Col w={260} gap={4} scroll>
        <Row center><b className="wf-grow">Cues</b><Btn small onClick={cx.add}>+ Cue</Btn></Row>
        {cx.order.map((x, i) => <CueRow key={x.id} cx={cx} c={x} n={i + 1}/>)}
      </Col>
      <Col grow gap={6}>
        <Row gap={10}>
          <Col gap={4}><CueCanvas s={s} cx={cx} w={440} scale={0.2} pv={pv}/>{c && <Transport pv={pv}/>}</Col>
          <Col grow scroll style={{ maxHeight: 300 }}><CueProps s={s} cx={cx} phases={false}/></Col>
        </Row>
        {c && <Row gap={6}>
          <Card c={c} pv={pv} phase="in" title="1  In" fxs={inFxs} value={c.inFx} dur={String(c.inDur)} durs={['0.3', '0.6', '1']} onFx={f => set({ inFx: f })} onDur={d => set({ inDur: Number(d) })}/>
          <Card c={c} pv={pv} phase="hold" title="2  Hold" fxs={holdFxs} value={c.holdFx} dur={c.hold ? String(c.hold) : 'Until next'} durs={['Until next', '4', '6', '8']} onFx={f => set({ holdFx: f })} onDur={d => set({ hold: d === 'Until next' ? 0 : Number(d) })}/>
          <Card c={c} pv={pv} phase="out" title="3  Out" fxs={outFxs} value={c.outFx} dur={String(c.outDur)} durs={['0.3', '0.6', '1']} onFx={f => set({ outFx: f })} onDur={d => set({ outDur: Number(d) })}/>
        </Row>}
      </Col>
    </Row>
    <Col gap={4} style={{ borderTop: '2px solid #111', paddingTop: 6 }}>
      <ZoomBar zoom={zoom} setZoom={setZoom} cx={cx}/>
      <Zoomed s={s} cx={cx} zoom={zoom} h={44}/>
    </Col>
  </Editor>;
}
