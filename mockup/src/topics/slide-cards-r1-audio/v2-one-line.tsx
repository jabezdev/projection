import { Muted, Tag, tallyClass } from '../../kit';
import { Frame, Pair } from '../_slide-cards/frame';

export const title = 'One line';
export const idea = 'The smallest card: a single line like a lyric row, “♪ Offering music, 3:42, loops”, click to play or stop. While it plays the row says so and shows the time; everything else is in the right-column Audio panel.';

export default function Variant() {
  return <Frame><Pair render={(live, flip) =>
    <button className={`wf-list-item${tallyClass(live && 'air')}`} style={{ marginTop: 0, borderWidth: '0 0 1px 0', padding: '8px 12px' }} onClick={flip}>
      <b>♪</b><span className="wf-grow">Offering music</span>{live ? <b>playing 1:12 / 3:42</b> : <Muted>3:42</Muted>}<Tag>Loops</Tag><span>{live ? '■' : '▶'}</span>
    </button>}/></Frame>;
}
