import { Img, Muted, Row } from '../../kit';
import { Frame, Keep, Title, useLive } from '../_slide-cards/frame';
import { deck, deckTitle } from './deck';

export const title = 'Filmstrip';
export const idea = 'The whole deck is one row of small thumbnails that scrolls sideways and keeps the slide on air in view. A 40-slide deck is as tall as a 4-slide one.';

export default function Variant() {
  const live = useLive(2);
  return <Frame>
    <Title right={<Muted>slide {(live.at ?? 0) + 1} of {deck.length}, scroll sideways</Muted>}>{deckTitle}</Title>
    <Row gap={6} scroll style={{ padding: '10px 12px' }}>{deck.map((_, i) => <Keep key={i} w={130}><Img label={i + 1} tally={live.tally(i)} onClick={() => live.cue(i)}/></Keep>)}</Row>
  </Frame>;
}
