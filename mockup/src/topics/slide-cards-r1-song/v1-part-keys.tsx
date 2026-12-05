import { Btn, Col, Muted, Row, tallyClass } from '../../kit';
import { Frame } from '../_slide-cards/frame';
import { graphicsAt, parts, song, steps, useSong } from './song';

export const title = 'Part keys and hanging codes';
export const idea = 'The header repeats the left column’s part keys (V1 C V2 C B C) so you can jump to a part. Below, no label rows: the part code hangs in a left gutter on the first line of each part, with a heavier rule where a part starts. Graphics sit at the right end of their line.';

export default function Variant() {
  const s = useSong();
  const inPart = (start: number, count: number) => s.at !== null && s.at >= start && s.at < start + count;
  return <Frame>
    <Col gap={6} style={{ padding: '8px 12px', borderBottom: '1.5px solid var(--ink)' }}>
      <Row center gap={8}><span className="wf-ph" style={{ width: 56, aspectRatio: '16 / 9' }}>♫</span><Col grow gap={0}><b style={{ fontSize: 15 }}>{song.title}</b><Muted>{song.slides.length} slides, 2 graphics</Muted></Col></Row>
      <Row gap={3}>{parts.map(p => <Btn key={p.start} small tally={inPart(p.start, p.count) && 'air'} title={p.name} onClick={() => s.cue(p.start)}>{p.code}</Btn>)}</Row>
    </Col>
    {parts.map(p => <Col key={p.start} gap={0} style={{ borderTop: '2.5px solid var(--ink)' }}>
      {steps(p.start, p.count).map((i, k) => <button key={i} className={`wf-list-item${tallyClass(s.tally(i))}`} onClick={() => s.cue(i)}
        style={{ marginTop: 0, borderWidth: '0 0 1px 0', alignItems: 'flex-start', padding: '6px 8px' }}>
        <b style={{ width: 40, flexShrink: 0 }}>{k === 0 ? p.code : ''}</b>
        <span className="wf-grow" style={{ whiteSpace: 'pre-line' }}>{song.slides[i].text}</span>
        {graphicsAt(i).map(g => <span key={g.id} className={`wf-btn is-small${s.graphic === g.id ? ' is-air' : ''}`} style={{ color: 'var(--ink)' }} onClick={e => { e.stopPropagation(); s.toggle(g.id); }}>✦ {g.label}</span>)}
      </button>)}
    </Col>)}
  </Frame>;
}
