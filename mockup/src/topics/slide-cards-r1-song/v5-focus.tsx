import { Btn, Col, Muted, Row, Tag, tallyClass } from '../../kit';
import { Frame, LineBtn, Title } from '../_slide-cards/frame';
import { graphicsAt, parts, song, steps, useSong } from './song';

export const title = 'Open around live';
export const idea = 'Only the part on air and the part after it are open. Every other part is one line (code, first words, slide count); clicking it puts its first slide on air and it opens. Good for long songs, but the rest of the words are hidden until you get there.';

export default function Variant() {
  const s = useSong();
  const live = parts.findIndex(p => s.at !== null && s.at >= p.start && s.at < p.start + p.count);
  return <Frame>
    <Title right={<Muted>open: live part and the next</Muted>}>{song.title}</Title>
    {parts.map((p, n) => n === live || n === live + 1
      ? <Col key={p.start} gap={0} style={{ border: n === live ? '2.5px solid var(--ink)' : '2px dashed var(--ink)', margin: '4px 6px' }}>
        <Row center gap={6} style={{ padding: '4px 8px' }}><Tag>{p.code}</Tag><b className="wf-grow">{p.name}</b><Muted>{n === live ? 'on air' : 'next'}</Muted></Row>
        {steps(p.start, p.count).map(i => <Col key={i} gap={0}>
          <LineBtn code={i + 1} tally={s.tally(i)} onClick={() => s.cue(i)}>{song.slides[i].text}</LineBtn>
          {graphicsAt(i).map(g => <Row key={g.id} style={{ padding: '2px 0 2px 46px' }}><Btn small on={s.graphic === g.id} onClick={() => s.toggle(g.id)}>✦ {g.label}</Btn></Row>)}
        </Col>)}
      </Col>
      : <button key={p.start} className={`wf-list-item${tallyClass(null)}`} style={{ marginTop: 0, borderWidth: '0 0 1px 0' }} onClick={() => s.cue(p.start)}>
        <b style={{ width: 32 }}>{p.code}</b><span className="wf-grow">{song.slides[p.start].text.split('\n')[0]}…</span>
        <Muted>{p.count} slide{p.count > 1 ? 's' : ''}</Muted>{graphicsAt(p.start).length > 0 && <Tag round>✦</Tag>}
      </button>)}
  </Frame>;
}
