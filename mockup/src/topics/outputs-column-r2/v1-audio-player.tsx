import { Btn, Col, Row, Slider, Tag } from '../../kit';
import { useOperator } from '../../data/operator';
import Shell from './shell';

export const title = 'Audio player';
export const idea = 'Timer back in Timer and notes, right under confidence. The old timer spot becomes an Audio box: what music is playing (offering music, walk-in songs), play/stop, fade out, volume and mute. Video sound stays in the Slides column’s transport.';

export default function Variant() {
  const op = useOperator();
  const { music } = op;
  return <Shell op={op} audio={<Col gap={6}>
    <Col gap={0}><b>Offering music</b><Row gap={4}><Tag>Loops</Tag><span className="wf-muted">1:12 / 3:40</span></Row></Col>
    <Row gap={2}>
      <Btn small on={music.playing} onClick={op.toggleMusic}>{music.playing ? '❚❚' : '▶'}</Btn>
      <Btn small>■</Btn>
      <Btn small grow>Fade out</Btn>
    </Row>
    <Row center gap={4}>
      <Btn small on={music.muted} onClick={op.muteMusic}>{music.muted ? 'Muted' : '🔊'}</Btn>
      <Slider grow value={music.muted ? 0 : music.volume}/>
      <span>{music.volume}%</span>
    </Row>
  </Col>}/>;
}
