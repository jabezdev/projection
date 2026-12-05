import { useState } from 'react';
import { Btn, Col, Muted, Row, Spacer } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor } from '../_song-editor-r4/shell';
import { Clip, GfxCanvas, GfxProps, LyricsTrack, Track, useGfx } from '../_song-editor-r4/graphics';

export const title = 'Tracks like Resolve';
export const idea = 'Stacked graphics tracks (G1, G2, G3…) over the Lyrics track, like video tracks in Resolve. Two graphics on one slide just sit on different tracks; a clip can stretch over several slides or the whole song. Graphics fired by hand wait in a bin beside the timeline.';

export default function Variant() {
  const s = useSheet();
  const gx = useGfx(s);
  const [lanes, setLanes] = useState(3);
  const hand = gx.list.filter(g => g.kind === 'hand');
  return <Editor s={s} page={2}>
    <Row grow gap={12}>
      <GfxCanvas s={s} gx={gx}/>
      <Col grow gap={8} scroll><GfxProps s={s} gx={gx} anchor={false}/><Muted>Drag a clip’s edges to cover more slides. Drag it to the top of the timeline to cover the whole song. Drag it into the bin to fire it by hand.</Muted></Col>
    </Row>
    <Row gap={8} style={{ borderTop: '2px solid #111', paddingTop: 6 }}>
      <Col w={150} gap={3}>
        <Row center><b className="wf-grow">By hand</b><Btn small onClick={() => gx.add({ kind: 'hand' })}>+</Btn></Row>
        {hand.map(g => <div key={g.id} className={`wf-list-item${gx.sel === g.id ? ' is-sel' : ''}`} onClick={() => gx.select(g.id)}>✦ {g.label}</div>)}
        <Muted>Not tied to a slide. The operator fires these from the Graphics key.</Muted>
      </Col>
      <Col grow gap={2}>
        <Row center gap={4}><Muted>Sung order: {s.order.join(' ')}</Muted><Spacer/><Btn small onClick={() => setLanes(lanes + 1)}>+ Track</Btn><Muted>Zoom</Muted><Btn small>−</Btn><Btn small>+</Btn></Row>
        {Array.from({ length: lanes }, (_, i) => lanes - 1 - i).map(lane => <Track key={lane} s={s} label={<b>G{lane + 1}{lane === 2 ? ', whole song' : ''}</b>}>
          {gx.list.filter(g => g.lane === lane && g.kind !== 'hand').flatMap(g => gx.ranges(g).map(([a, b, ghost]) => <Clip key={g.id + a} gx={gx} g={g} a={a} b={b} ghost={ghost}/>))}
        </Track>)}
        <Row gap={4}><Col w={96} style={{ justifyContent: 'center' }}><b style={{ fontSize: 11 }}>¶ Lyrics</b></Col><Col grow><LyricsTrack s={s} gx={gx}/></Col></Row>
        <Muted>↻ = the same graphic repeating each time that part is sung. Editing any copy edits all of them.</Muted>
      </Col>
    </Row>
  </Editor>;
}
