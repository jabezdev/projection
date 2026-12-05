import { Grid, Muted, tallyClass } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { item, slides } from './text';

export const title = 'Screens';
export const idea = 'Every slide drawn as a small 16:9 screen with the words placed as they will be projected, three to a row with a number in the corner. What you click is what goes up.';

export default function Variant() {
  const live = useLive(1);
  return <Frame>
    <Title right={<Muted>as projected</Muted>}>{item.title}</Title>
    <Grid cols={3} gap={6} style={{ padding: 8 }}>
      {slides.map((text, i) => <button key={i} className={`wf-btn${tallyClass(live.tally(i))}`} onClick={() => live.cue(i)}
        style={{ aspectRatio: '16 / 9', flexDirection: 'column', whiteSpace: 'pre-line', position: 'relative', fontSize: 12 }}>
        <span style={{ position: 'absolute', top: 2, left: 4, fontSize: 10 }}>{i + 1}</span>{text}
      </button>)}
    </Grid>
  </Frame>;
}
