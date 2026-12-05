import { Img, Muted, tallyClass } from '../../kit';
import { Frame, Title, useLive } from '../_slide-cards/frame';
import { deck, deckTitle } from './deck';

export const title = 'Rows with slide titles';
export const idea = 'One row per slide: thumbnail, number, and the slide’s title read from the PowerPoint or PDF (or the file name for pictures), plus the speaker note. You find “Point 2” by name, like a lyric line.';

export default function Variant() {
  const live = useLive(2);
  return <Frame>
    <Title right={<Muted>{deck.length} slides, from sermon.pptx</Muted>}>{deckTitle}</Title>
    {deck.slice(0, 10).map((name, i) => <button key={i} className={`wf-list-item${tallyClass(live.tally(i))}`} style={{ marginTop: 0, borderWidth: '0 0 1px 0' }} onClick={() => live.cue(i)}>
      <b style={{ width: 24 }}>{i + 1}</b><Img w={80}/><span className="wf-grow">{name}</span>{i % 3 === 1 && <Muted>note: pause here</Muted>}
    </button>)}
    <div style={{ padding: 8 }}><Muted>… 14 more rows</Muted></div>
  </Frame>;
}
