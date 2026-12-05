import { Grid, Img } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { deck, deckTitle } from '../slide-cards-r1-slides/deck';

export const title = 'Picked: current group';
export const idea = 'Round 1 baseline: fixed 3-column grid of all 24 slides with no resize control and no slide sections.';

export default function Variant() {
  const live = useLive(2);
  return <Frame>
    <Title>{deckTitle}</Title>
    <Grid cols={3} gap={10} style={{ padding: '12px 16px' }}>{deck.map((_, i) => <Img key={i} label={i + 1} tally={live.tally(i)} onClick={() => live.cue(i)}/>)}</Grid>
  </Frame>;
}
