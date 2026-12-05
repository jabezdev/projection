import { Frame, LineBtn, Title, useLive } from '../_slide-cards/frame';
import { reference, slides } from './verses';

export const title = 'Current Bible';
export const idea = 'Today: the same rows as text slides. The verse number is part of the text and the row number counts slides, so a split verse shows as two rows with nothing tying them together.';

export default function Variant() {
  const live = useLive(0);
  return <Frame>
    <Title>{reference}</Title>
    {slides.map((s, i) => <LineBtn key={i} code={i + 1} tally={live.tally(i)} onClick={() => live.cue(i)}>{s.v.replace(/[ab]$/, '')} {s.text}</LineBtn>)}
  </Frame>;
}
