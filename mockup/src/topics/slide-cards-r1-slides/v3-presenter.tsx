import { Col, Img, Muted, Row } from '../../kit';
import { Frame, Keep, Title, useLive } from '../_slide-cards/frame';
import { deck, deckTitle } from './deck';

export const title = 'Presenter view';
export const idea = 'Bold: while the deck is live its card turns into a presenter view, a big current slide and the next one beside it, with the strip of all slides under them. When it is not live it shrinks back to the strip.';

export default function Variant() {
  const live = useLive(2);
  const at = live.at ?? 0;
  return <Frame>
    <Title right={<Muted>slide {at + 1} of {deck.length}</Muted>}>{deckTitle}</Title>
    <Row gap={10} style={{ padding: '10px 12px' }}>
      <Col grow={2} gap={2}><Muted>On air</Muted><Img label={`${at + 1}. ${deck[at]}`} tally="air"/></Col>
      <Col grow gap={2}><Muted>Next</Muted><Img label={`${at + 2}. ${deck[at + 1] ?? ''}`} tally="next" onClick={() => live.cue(at + 1)}/></Col>
    </Row>
    <Row gap={4} scroll style={{ padding: '0 12px 10px' }}>{deck.map((_, i) => <Keep key={i} w={70}><Img label={i + 1} tally={live.tally(i)} onClick={() => live.cue(i)}/></Keep>)}</Row>
  </Frame>;
}
