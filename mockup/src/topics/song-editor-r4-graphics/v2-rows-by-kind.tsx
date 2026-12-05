import { Btn, Col, Muted, Row } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor } from '../_song-editor-r4/shell';
import { Clip, clip, GfxCanvas, GfxProps, LyricsTrack, Track, useGfx, type Gfx } from '../_song-editor-r4/graphics';

export const title = 'Rows by kind';
export const idea = 'No tracks to manage: three fixed rows. Whole song (spans everything), On slides (clips stack automatically when they overlap, so several on one slide just pile up), and By hand (loose chips, not tied to any part). Change a graphic’s row from its “Shows” setting.';

function stack(list: Gfx[], ranges: (g: Gfx) => [number, number, boolean][]) {
  const rows: [Gfx, number, number, boolean][][] = [];
  list.forEach(g => ranges(g).forEach(([a, b, ghost]) => {
    const row = rows.find(r => r.every(([, x, y]) => b < x || a > y)) ?? (rows.push([]), rows[rows.length - 1]);
    row.push([g, a, b, ghost]);
  }));
  return rows;
}

export default function Variant() {
  const s = useSheet();
  const gx = useGfx(s);
  const by = (k: Gfx['kind']) => gx.list.filter(g => g.kind === k);
  const rows = stack(by('slides'), gx.ranges);
  return <Editor s={s} page={2}>
    <Row grow gap={12}>
      <GfxCanvas s={s} gx={gx} also={by('song')}/>
      <Col grow gap={8} scroll><GfxProps s={s} gx={gx}/></Col>
    </Row>
    <Col gap={2} style={{ borderTop: '2px solid #111', paddingTop: 6 }}>
      <Track s={s} label={<b>Whole song</b>}>{by('song').map(g => <Clip key={g.id} gx={gx} g={g} a={0} b={s.strip.length - 1}/>)}</Track>
      {rows.map((r, i) => <Track key={i} s={s} label={<b>{i === 0 ? 'On slides' : ''}</b>}>{r.map(([g, a, b, ghost]) => <Clip key={g.id + a} gx={gx} g={g} a={a} b={b} ghost={ghost}/>)}</Track>)}
      <Row gap={4}><Col w={96} style={{ justifyContent: 'center' }}><b style={{ fontSize: 11 }}>¶ Lyrics</b></Col><Col grow><LyricsTrack s={s} gx={gx}/></Col></Row>
      <Row center gap={4} style={{ paddingTop: 4 }}>
        <Col w={96}><b style={{ fontSize: 11 }}>By hand</b></Col>
        {by('hand').map(g => <div key={g.id} style={{ ...clip(gx.sel === g.id), height: 24 }} onClick={() => gx.select(g.id)}>✦ {g.label}</div>)}
        <Btn small onClick={() => gx.add({ kind: 'hand' })}>+ By hand</Btn>
        <Muted>Fired from the operator’s Graphics key whenever the moment comes.</Muted>
      </Row>
    </Col>
  </Editor>;
}
