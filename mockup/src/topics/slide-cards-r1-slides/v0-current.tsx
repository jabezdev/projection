import { Grid, Img } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { deck, deckTitle } from './deck';

export const title = 'Current group';
export const idea = 'Today: a grid of tiles at least 220 px wide (three to a row here) with a number badge on each. All 24 slides are always shown, so a long deck is a very tall block.';

export default function Variant() {
  const live = useLive(2);
  return <Frame>
    <Title>{deckTitle}</Title>
    <Grid cols={3} gap={10} style={{ padding: '12px 16px' }}>{deck.map((_, i) => <Img key={i} label={i + 1} tally={live.tally(i)} onClick={() => live.cue(i)}/>)}</Grid>
  </Frame>;
}
