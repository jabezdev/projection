import { useState } from 'react';
import { Col, Img, Muted, Row, Segmented } from '../../kit';
import { AirTag, Frame, Pair, Title } from '../_slide-cards/frame';

export const title = 'Full, corner or beside';
export const idea = 'Bold: choose how the capture sits on the projection: full screen, a corner box over the lyrics, or side by side with them. A small drawing of the screen shows the result before you click.';

function Layout({ mode }: { mode: string }) {
  const box = mode === 'Full' ? { inset: 4 } : mode === 'Corner' ? { right: 4, bottom: 4, width: '38%', height: '38%' } : { left: 4, top: 4, bottom: 4, width: '55%' };
  return <div style={{ position: 'relative', width: 200, aspectRatio: '16 / 9', border: '3px solid var(--ink)' }}>
    {mode !== 'Full' && <div style={{ position: 'absolute', right: 8, top: 10, width: mode === 'Corner' ? '80%' : '35%' }}><Muted>lyrics here</Muted></div>}
    <div style={{ position: 'absolute', ...box, border: '2px solid var(--ink)', display: 'grid', placeItems: 'center' }}><Muted>capture</Muted></div>
  </div>;
}

function Card({ live, flip }: { live: boolean; flip: () => void }) {
  const [mode, setMode] = useState('Corner');
  return <>
    <Title right={<AirTag live={live}/>}>Zoom call</Title>
    <Row gap={12} style={{ padding: '10px 12px' }}>
      <div style={{ width: 200 }}><Img tally={live && 'air'} label="▣ live" onClick={flip}/></div>
      <Col gap={6}><Segmented options={['Full', 'Corner', 'Beside']} value={mode} onChange={setMode}/><Layout mode={mode}/></Col>
    </Row>
  </>;
}

export default function Variant() {
  return <Frame><Pair render={(live, flip) => <Card live={live} flip={flip}/>}/></Frame>;
}
