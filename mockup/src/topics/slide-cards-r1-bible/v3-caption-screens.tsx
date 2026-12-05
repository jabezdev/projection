import { Grid, Muted, tallyClass } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { reference, slides, translation } from './verses';

export const title = 'Screens with caption';
export const idea = 'Each slide is drawn as it will be projected, with its caption line (Psalm 23:4a, KJV) at the bottom, so you can see a split verse and check the caption before it goes up.';

export default function Variant() {
  const live = useLive(3);
  return <Frame>
    <Title right={<Muted>{slides.length} slides</Muted>}>{reference}</Title>
    <Grid cols={3} gap={6} style={{ padding: 8 }}>
      {slides.map((s, i) => <button key={i} className={`wf-btn${tallyClass(live.tally(i))}`} onClick={() => live.cue(i)}
        style={{ aspectRatio: '16 / 9', flexDirection: 'column', justifyContent: 'space-between', whiteSpace: 'normal', fontSize: 10, padding: 6 }}>
        <span>{s.text}</span><b style={{ alignSelf: 'flex-end', fontSize: 9 }}>Psalm 23:{s.v} ({translation})</b>
      </button>)}
    </Grid>
    <div style={{ padding: '0 12px 8px' }}><Muted>4a and 4b: one verse split because it is too long for one slide.</Muted></div>
  </Frame>;
}
