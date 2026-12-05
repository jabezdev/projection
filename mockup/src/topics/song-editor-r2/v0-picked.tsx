import { useState } from 'react';
import { Btn, Col, Field, Muted, Note, Pop, Row, Spacer, Tag } from '../../kit';
import { Arrangement, BackgroundPick, Credits, EditorBar, Frame, Graphics, Preview, useSong } from '../song-editor/shell';

export const title = 'Picked: one text sheet';
export const idea = 'The whole song is one plain text box with [Verse 1] style headings, so pasting from a lyrics site or PDF just works. Parts and slide breaks are read from the text; a gutter shows what it found.';

export default function Variant() {
  const s = useSong();
  const [text, setText] = useState(() => s.parts.map(p => `[${p.name}]\n${p.lyrics}`).join('\n\n'));
  const found = text.split('\n').filter(l => /^\[.+\]$/.test(l.trim()));
  return <Frame>
    <EditorBar s={s} extra={<Pop label="Paste & tidy ▾" right>{['Split long lines', 'Two lines per slide', 'Remove chords', 'Title Case headings'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop>}/>
    <Row grow gap={12}>
      <Col w={110} gap={4}>
        <Muted>FOUND</Muted>
        {found.map((h, i) => <Btn key={i} small onClick={() => s.look(s.parts[i]?.code ?? 'V1')}>{s.parts[i]?.code ?? '?'}, {h.slice(1, -1)}</Btn>)}
        <Muted>Click to jump.</Muted>
      </Col>
      <Col grow gap={4}>
        <Row center gap={6}><b>Lyrics</b><Muted>[Heading] starts a part, blank line starts a slide, ## forces a break</Muted></Row>
        <Field grow area={28} value={text} onChange={setText}/>
        <Row gap={4}>{['[Verse]', '[Chorus]', '[Pre-chorus]', '[Bridge]', '[Tag]'].map(h => <Btn key={h} small onClick={() => setText(`${text}\n\n${h}\n`)}>{h}</Btn>)}<Spacer/><Muted>{found.length} parts, Ctrl+Enter splits a slide</Muted></Row>
      </Col>
      <Col w={400} scroll gap={8}>
        <Preview s={s}/>
        <Col gap={2}><Row center><Muted>Order</Muted><Spacer/><Tag>typed: V1 C V2 C B C</Tag></Row><Arrangement s={s}/></Col>
        <Field label="Or type the order" value={s.order.join(' ')}/>
        <BackgroundPick s={s}/>
        <Graphics s={s} compact/>
        <Pop label="Credits ▾">{<Credits/>}</Pop>
        <Note>Good for paste-and-go. Part colours and names come from the headings.</Note>
      </Col>
    </Row>
  </Frame>;
}
