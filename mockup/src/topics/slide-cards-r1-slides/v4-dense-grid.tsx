import { useState } from 'react';
import { Btn, Field, Grid, Img, Muted, Row, Segmented } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { deck, deckTitle } from './deck';

export const title = 'Sized grid that folds';
export const idea = 'A grid you size yourself (S, M, L). Long decks show the rows around the slide on air and fold the rest behind “Show all 24”. A “Go to” box takes a slide number when the preacher calls one out.';

export default function Variant() {
  const live = useLive(9);
  const [size, setSize] = useState('S');
  const [all, setAll] = useState(false);
  const cols = { S: 6, M: 4, L: 3 }[size] ?? 6;
  const row = Math.floor((live.at ?? 0) / cols);
  const shown = deck.map((_, i) => i).filter(i => all || Math.abs(Math.floor(i / cols) - row) <= 1);
  return <Frame>
    <Title right={<Row center gap={4}><Muted>Go to</Muted><div style={{ width: 50 }}><Field placeholder="#"/></div><Segmented options={['S', 'M', 'L']} value={size} onChange={setSize}/></Row>}>{deckTitle}</Title>
    <Grid cols={cols} gap={4} style={{ padding: '8px 12px' }}>{shown.map(i => <Img key={i} label={i + 1} tally={live.tally(i)} onClick={() => live.cue(i)}/>)}</Grid>
    <Row style={{ padding: '0 12px 8px' }}><Btn small onClick={() => setAll(!all)}>{all ? 'Fold' : `Show all ${deck.length}`}</Btn></Row>
  </Frame>;
}
