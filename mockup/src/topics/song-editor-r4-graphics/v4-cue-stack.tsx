import { Btn, Col, Muted, Note, Row, Segmented, Spacer, Tag } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor } from '../_song-editor-r4/shell';
import { GfxCanvas, GfxProps, LyricsTrack, useGfx, type Gfx } from '../_song-editor-r4/graphics';

export const title = 'Graphics as a cue list';
export const idea = 'Bold: graphics are their own numbered list, in the order they happen, like a lighting cue stack. Each cue either follows a slide (“with C,1, every chorus”), covers the whole song, or waits for the operator. Cues tied to nothing still get a place in the order, so “Next graphic” always knows what comes next.';

const trigger = (g: Gfx, s: ReturnType<typeof useSheet>) => g.kind === 'song' ? 'whole song' : g.kind === 'hand' ? `by hand, after ${s.strip[g.from]?.code}/${(s.strip[g.from]?.slide ?? 0) + 1}` : `with ${s.strip[g.from]?.code}/${(s.strip[g.from]?.slide ?? 0) + 1}${g.to > g.from ? ` → ${s.strip[g.to]?.code}/${(s.strip[g.to]?.slide ?? 0) + 1}` : ''}${g.every ? ', every time' : ''}`;

export default function Variant() {
  const s = useSheet();
  const gx = useGfx(s);
  const cues = [...gx.list].sort((a, b) => (a.kind === 'song' ? -1 : a.from) - (b.kind === 'song' ? -1 : b.from));
  return <Editor s={s} page={2}>
    <Row grow gap={12}>
      <Col w={400} gap={4} scroll>
        <Row center><b className="wf-grow">Graphic cues</b><Btn small onClick={() => gx.add({ kind: 'hand' })}>+ Cue</Btn></Row>
        {cues.map((g, i) => <div key={g.id} className={`wf-list-item${gx.sel === g.id ? ' is-sel' : ''}`} onClick={() => { gx.select(g.id); if (g.kind !== 'song') gx.go(g.from); }}>
          <b>{g.kind === 'song' ? '—' : i}</b><span>⠿</span><Col grow gap={0}><b>✦ {g.label}</b><span className="wf-muted">{trigger(g, s)}</span></Col>
          <Tag>{g.kind === 'hand' ? 'GO' : g.kind === 'song' ? 'song' : 'auto'}</Tag>
        </div>)}
        <Muted>Drag to reorder. “auto” cues fire with their slide; “GO” cues wait for the operator’s Next graphic key.</Muted>
      </Col>
      <Col grow gap={6}>
        <GfxCanvas s={s} gx={gx} w={560} scale={0.26}/>
        {gx.g && <Row center gap={4}><Muted>Trigger</Muted><Segmented options={['With slide', 'Whole song', 'By hand (GO)']} value={{ slides: 'With slide', song: 'Whole song', hand: 'By hand (GO)' }[gx.g.kind]} onChange={v => gx.patch(gx.g!.id, { kind: v === 'With slide' ? 'slides' : v === 'Whole song' ? 'song' : 'hand' })}/><Spacer/><Btn small>Pick slide on timeline</Btn></Row>}
      </Col>
      <Col w={290} gap={8} scroll><GfxProps s={s} gx={gx} anchor={false}/></Col>
    </Row>
    <Col gap={2} style={{ borderTop: '2px solid #111', paddingTop: 6 }}>
      <div className="wf-grid" style={{ gridTemplateColumns: `repeat(${s.strip.length}, minmax(0, 1fr))`, gap: 2, marginLeft: 0 }}>
        {s.strip.map((_, i) => <div key={i} style={{ fontSize: 10, minHeight: 20 }}>{gx.list.filter(g => g.kind !== 'song' && gx.ranges(g).some(([a]) => a === i) || (g.kind === 'hand' && g.from === i)).map(g => <div key={g.id} onClick={() => gx.select(g.id)} style={{ cursor: 'pointer', fontWeight: gx.sel === g.id ? 800 : 400 }}>{g.kind === 'hand' ? '◆ GO ' : '▼ '}{g.label}</div>)}</div>)}
      </div>
      <LyricsTrack s={s} gx={gx}/>
      <Note>▼ fires with the slide. ◆ is a GO cue: it sits after a slide only as a reminder of where it usually happens.</Note>
    </Col>
  </Editor>;
}
