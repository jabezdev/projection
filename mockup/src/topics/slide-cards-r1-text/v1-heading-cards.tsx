import { Grid, Muted, tallyClass } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { head, item, rest, slides } from './text';

export const title = 'Heading cards';
export const idea = 'Each slide is a card, two to a row: its first line in bold as a heading, the rest smaller. You find “Outreach” by its heading instead of reading every row.';

export default function Variant() {
  const live = useLive(1);
  return <Frame>
    <Title right={<Muted>{slides.length} slides</Muted>}>Aa {item.title}</Title>
    <Grid cols={2} gap={6} style={{ padding: 8 }}>
      {slides.map((text, i) => <button key={i} className={`wf-btn${tallyClass(live.tally(i))}`} onClick={() => live.cue(i)}
        style={{ flexDirection: 'column', alignItems: 'flex-start', justifyContent: 'flex-start', whiteSpace: 'pre-line', textAlign: 'left', padding: 8, minHeight: 64 }}>
        <span style={{ fontSize: 10 }}>{i + 1}</span><b style={{ fontSize: 15 }}>{head(text)}</b><span>{rest(text)}</span>
      </button>)}
    </Grid>
  </Frame>;
}
