import { useState } from 'react';
import { Btn, Col, Row, tallyClass } from '../../kit';
import { Frame, LineBtn, PartLabel, Title } from '../_slide-cards/frame';
import { graphicsAt, parts, song, steps, useSong } from './song';

export const title = 'Repeats fold up';
export const idea = 'Bold: a part is printed in full the first time only. Each repeat (Chorus again) is one short row with a key per slide, so the song is half as tall. A repeat opens by itself while it is on air, or with ▸.';

export default function Variant() {
  const s = useSong();
  const [open, setOpen] = useState<number[]>([]);
  return <Frame>
    <Title>{song.title}</Title>
    {parts.map((p, n) => {
      const repeat = parts.findIndex(q => q.code === p.code) < n;
      const here = s.at !== null && s.at >= p.start && s.at < p.start + p.count;
      const full = !repeat || here || open.includes(p.start);
      const lines = steps(p.start, p.count).map(i => <Col key={i} gap={0}>
        <LineBtn code={i + 1} tally={s.tally(i)} onClick={() => s.cue(i)}>{song.slides[i].text}</LineBtn>
        {graphicsAt(i).map(g => <Row key={g.id} style={{ padding: '2px 0 2px 46px' }}><Btn small on={s.graphic === g.id} onClick={() => s.toggle(g.id)}>✦ {g.label}</Btn></Row>)}
      </Col>);
      if (!repeat) return <Col key={p.start} gap={0}><PartLabel>{p.name}</PartLabel>{lines}</Col>;
      return <Col key={p.start} gap={0}>
        <Row center gap={6} style={{ padding: '4px 8px', borderLeft: '4px dashed var(--ink)', borderBottom: '1px solid var(--ink)' }}>
          <b className="wf-grow">↻ {p.name} again</b>
          {!full && steps(p.start, p.count).map(i => <button key={i} className={`wf-btn is-small${tallyClass(s.tally(i))}`} onClick={() => s.cue(i)}>{i + 1}</button>)}
          {!here && <Btn small onClick={() => setOpen(o => o.includes(p.start) ? o.filter(x => x !== p.start) : [...o, p.start])}>{full ? '▾' : '▸'}</Btn>}
        </Row>
        {full && lines}
      </Col>;
    })}
  </Frame>;
}
