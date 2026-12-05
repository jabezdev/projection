import { Frame, LineBtn, Title, useLive } from '../_slide-cards/frame';
import { item, slides } from './text';

export const title = 'Current text';
export const idea = 'Today: the same as a song without part labels. A title bar, then one numbered row per slide with all its lines.';

export default function Variant() {
  const live = useLive(1);
  return <Frame>
    <Title>{item.title}</Title>
    {slides.map((text, i) => <LineBtn key={i} code={i + 1} tally={live.tally(i)} onClick={() => live.cue(i)}>{text}</LineBtn>)}
  </Frame>;
}
