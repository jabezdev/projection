import { useState } from 'react';
import { Btn, Muted, Row } from '../../kit';
import { Frame, LineBtn, Title, useLive } from '../_slide-cards/frame';
import { item, slides } from './text';

export const title = 'Shown marks';
export const idea = 'Rows like today, but each slide remembers that it has been shown (✓ and the time), and the title has “Next not shown”, so the operator can go through announcements in any order without missing one.';

export default function Variant() {
  const live = useLive(1);
  const [shown, setShown] = useState<Record<number, string>>({ 0: '9:52', 1: '9:53' });
  const cue = (i: number) => { live.cue(i); setShown(s => ({ ...s, [i]: s[i] ?? '9:58' })); };
  const left = slides.findIndex((_, i) => !shown[i]);
  return <Frame>
    <Title right={<Row gap={4}><Muted>{Object.keys(shown).length} of {slides.length} shown</Muted><Btn small disabled={left < 0} onClick={() => cue(left)}>Next not shown</Btn><Btn small onClick={() => setShown({})}>Reset</Btn></Row>}>{item.title}</Title>
    {slides.map((text, i) => <LineBtn key={i} code={shown[i] ? `✓ ${shown[i]}` : i + 1} codeWidth={56} tally={live.tally(i)} onClick={() => cue(i)}>{text}</LineBtn>)}
  </Frame>;
}
