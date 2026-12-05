import { useState } from 'react';
import { Btn, Muted, Row, Select, Slider } from '../../kit';
import { Frame, LineBtn, Title, useLive } from '../_slide-cards/frame';
import { item, slides } from './text';

export const title = 'Loop player';
export const idea = 'Bold: a text item can play itself, for announcements before the service. A small player sits under the title (play, seconds per slide, loop), the row on air shows how long it has left, and clicking any row still takes over by hand.';

export default function Variant() {
  const live = useLive(1);
  const [playing, setPlaying] = useState(true);
  return <Frame>
    <Title>{item.title}</Title>
    <Row center gap={6} style={{ padding: '6px 12px', borderBottom: '1.5px solid var(--ink)' }}>
      <Btn small on={playing} onClick={() => setPlaying(!playing)}>{playing ? '❚❚ Playing' : '▶ Play'}</Btn>
      <Muted>every</Muted><Select options={['5 s', '8 s', '12 s', '20 s']} value="8 s"/><Btn small on>Loop</Btn>
      <span className="wf-grow"/><Muted>{playing ? 'stops when you cue anything else' : 'paused'}</Muted>
    </Row>
    {slides.map((text, i) => <div key={i}>
      <LineBtn code={i + 1} tally={live.tally(i)} onClick={() => { live.cue(i); setPlaying(false); }}>{text}</LineBtn>
      {live.at === i && playing && <div style={{ padding: '0 8px 4px 48px' }}><Slider value={60} label={<Muted>3 s left</Muted>}/></div>}
    </div>)}
  </Frame>;
}
