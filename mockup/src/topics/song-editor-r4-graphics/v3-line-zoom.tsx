import { useState } from 'react';
import { Btn, Col, Muted, Row, Segmented, Spacer } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor } from '../_song-editor-r4/shell';
import { Clip, clip, GfxCanvas, GfxProps, LyricsTrack, Track, useGfx } from '../_song-editor-r4/graphics';

export const title = 'Zoom to lines';
export const idea = 'The timeline zooms from slides down to lyric lines. Zoomed in, each graphic starts on the exact line it fires under, so two graphics on one slide can fire on different lines. The Whole song and By hand rows stay put at either zoom.';

export default function Variant() {
  const s = useSheet();
  const gx = useGfx(s);
  const [zoom, setZoom] = useState('Lines');
  const per = 2;
  const lines = s.strip.flatMap((x, i) => x.text.split('\n').map((t, l) => ({ i, l, t, code: x.code, slide: x.slide })));
  const slideGfx = gx.list.filter(g => g.kind === 'slides');
  const cols = { gridTemplateColumns: `repeat(${lines.length}, minmax(0, 1fr))`, gap: 2 };
  return <Editor s={s} page={2}>
    <Row grow gap={12}>
      <GfxCanvas s={s} gx={gx}/>
      <Col grow gap={8} scroll><GfxProps s={s} gx={gx}/>{gx.g?.kind === 'slides' && <Row center gap={4}><Muted>Fires on line</Muted><Segmented options={['1', '2']} value={String(gx.g.line + 1)} onChange={v => gx.patch(gx.g!.id, { line: Number(v) - 1 })}/></Row>}</Col>
    </Row>
    <Col gap={2} style={{ borderTop: '2px solid #111', paddingTop: 6 }}>
      <Row center gap={4}><Muted>Zoom</Muted><Segmented options={['Slides', 'Lines']} value={zoom} onChange={setZoom}/><Spacer/><Btn small onClick={() => gx.add()}>+ ✦ on this {zoom === 'Lines' ? 'line' : 'slide'}</Btn></Row>
      <Track s={s} label={<b>Whole song</b>}>{gx.list.filter(g => g.kind === 'song').map(g => <Clip key={g.id} gx={gx} g={g} a={0} b={s.strip.length - 1}/>)}</Track>
      {zoom === 'Slides'
        ? <>{[0, 1].map(lane => <Track key={lane} s={s} label={<b>{lane ? '' : 'Graphics'}</b>}>{slideGfx.filter(g => g.lane === lane).flatMap(g => gx.ranges(g).map(([a, b, ghost]) => <Clip key={g.id + a} gx={gx} g={g} a={a} b={b} ghost={ghost}/>))}</Track>)}
            <Row gap={4}><Col w={96}><b style={{ fontSize: 11 }}>¶ Lyrics</b></Col><Col grow><LyricsTrack s={s} gx={gx}/></Col></Row></>
        : <>{[0, 1].map(lane => <Row key={lane} gap={4} h={26}><Col w={96}><b style={{ fontSize: 11 }}>{lane ? '' : 'Graphics'}</b></Col>
            <div className="wf-grid wf-grow" style={cols}>{slideGfx.filter(g => g.lane === lane).flatMap(g => gx.ranges(g).map(([a, b, ghost]) =>
              <div key={g.id + a} style={{ ...clip(gx.sel === g.id, ghost), gridColumn: `${a * per + g.line + 1} / ${b * per + per + 1}`, gridRow: 1 }} onClick={() => { gx.select(g.id); gx.go(a); }}>▸ {g.label}</div>))}</div></Row>)}
            <Row gap={4} h={58}><Col w={96}><b style={{ fontSize: 11 }}>¶ Lines</b></Col>
              <div className="wf-grid wf-grow" style={cols}>{lines.map((x, k) => <div key={k} onClick={() => gx.go(x.i)} style={{ border: gx.at === x.i ? '2.5px solid #111' : '1px solid #111', borderLeftWidth: x.l === 0 ? 3 : 1, fontSize: 8, padding: 2, overflow: 'hidden', cursor: 'pointer' }}>{x.l === 0 && <b>{x.code},{x.slide + 1} </b>}{x.t}</div>)}</div></Row></>}
      <Row center gap={4} style={{ paddingTop: 4 }}><Col w={96}><b style={{ fontSize: 11 }}>By hand</b></Col>{gx.list.filter(g => g.kind === 'hand').map(g => <div key={g.id} style={{ ...clip(gx.sel === g.id), height: 22 }} onClick={() => gx.select(g.id)}>✦ {g.label}</div>)}</Row>
    </Col>
  </Editor>;
}
