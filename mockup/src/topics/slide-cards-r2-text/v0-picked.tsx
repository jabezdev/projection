import { Frame, LineBtn, Title, useLive } from '../_slide-cards/frame';
import { item, slides } from '../slide-cards-r1-text/text';

export const title = 'Picked: current text';
export const idea = 'Round 1 baseline: numbered line-by-line rows, no toggle to screens.';

export default function Variant() {
  const live = useLive(1);
  return <Frame>
    <Title>{item.title}</Title>
    {slides.map((text, i) => <LineBtn key={i} code={i + 1} tally={live.tally(i)} onClick={() => live.cue(i)}>{text}</LineBtn>)}
  </Frame>;
}
