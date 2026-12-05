import { Muted, Row } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { reference, slides, translation } from './verses';

export const title = 'Read as a paragraph';
export const idea = 'Bold: the passage reads like a Bible page, one running paragraph with small verse numbers. Each verse is a clickable span, the one on air is inverted, the next is underlined dashed, and a ¶ marks where a slide breaks.';

export default function Variant() {
  const live = useLive(2);
  return <Frame>
    <Title right={<Muted>{translation}</Muted>}>{reference}</Title>
    <p style={{ padding: '10px 16px', fontSize: 15, lineHeight: 1.9, margin: 0 }}>
      {slides.map((s, i) => {
        const t = live.tally(i);
        return <span key={i} onClick={() => live.cue(i)} className={t === 'air' ? 'is-air' : ''}
          style={{ cursor: 'pointer', padding: '1px 2px', borderBottom: t === 'next' ? '2px dashed var(--ink)' : undefined }}>
          <sup><b>{s.v}</b></sup> {s.text}{i < slides.length - 1 && <b> ¶ </b>}
        </span>;
      })}
    </p>
    <Row style={{ padding: '0 16px 10px' }}><Muted>Click a verse to show it. ¶ = slide break.</Muted></Row>
  </Frame>;
}
