import { Btn, Col, Row } from '../../kit';
import { useOperator } from '../../data/operator';
import Shell from './shell';

export const title = 'Audio mixer';
export const idea = 'Same layout, but the Audio box is a small mixer: a Music fader (audio items, with play/stop and fade) and a Master fader for everything PALTO plays, each with mute. Video transport stays in the Slides column.';

function Fader({ label, value, muted, onMute }: { label: string; value: number; muted: boolean; onMute: () => void }) {
  return <Col center gap={4} grow>
    <b style={{ fontSize: 11 }}>{label}</b>
    <div style={{ height: 96, width: 14, border: '1.5px solid #111', position: 'relative' }}>
      <div style={{ position: 'absolute', left: 0, right: 0, bottom: 0, height: `${muted ? 0 : value}%`, background: '#111' }}/>
    </div>
    <span className="wf-muted">{muted ? 'muted' : `${value}%`}</span>
    <Btn small on={muted} onClick={onMute}>M</Btn>
  </Col>;
}

export default function Variant() {
  const op = useOperator();
  const { music } = op;
  return <Shell op={op} audio={<Row gap={4}>
    <Fader label="Music" value={music.volume} muted={music.muted} onMute={op.muteMusic}/>
    <Fader label="Master" value={music.master} muted={false} onMute={() => {}}/>
    <Col gap={2} basis={52}>
      <Btn small on={music.playing} onClick={op.toggleMusic}>{music.playing ? '❚❚' : '▶'}</Btn>
      <Btn small>■</Btn>
      <Btn small>Fade</Btn>
    </Col>
  </Row>}/>;
}
