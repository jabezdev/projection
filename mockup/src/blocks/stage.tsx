import { Btn, Col, Field, Img, Row, Slider } from '../kit';
import { clock, type Operator } from '../data/operator';

export function Transport({ op, compact }: { op: Operator; compact?: boolean }) {
  return <Col gap={4}>
    {!compact && <Row center gap={6}><Img w={48} label="▶"/><Col gap={0}><b>Countdown 10s</b><span className="wf-muted">Next: Morning Light</span></Col></Row>}
    <Row center gap={4}>
      <Btn small>■</Btn><Btn small on={op.playing} onClick={op.togglePlay}>{op.playing ? '❚❚' : '▶'}</Btn>
      <span>0:04</span><Slider grow value={40}/><span>−0:06</span>
    </Row>
    {!compact && <Row center gap={4}><Btn small>🔊</Btn><Slider grow value={op.volume}/><Btn small>Fade out</Btn></Row>}
  </Col>;
}

export function TimerReadout({ op, size = 20 }: { op: Operator; size?: number }) {
  const t = op.timer;
  const tone = !t ? '' : t.left <= 0 ? ' is-air' : t.left <= 120 ? ' is-next' : '';
  return <b className={tone} style={{ fontSize: size, padding: '0 4px', border: tone ? '1.5px solid #111' : undefined }} title="Dashed under 2 min, filled when over">{t ? clock(t.left) : '–:––'}</b>;
}

export function TimerControls({ op }: { op: Operator }) {
  const t = op.timer;
  return <Row gap={2}>
    <Btn small disabled={!t} onClick={op.pauseTimer}>{t?.running ? '❚❚' : '▶'}</Btn>
    <Btn small disabled={!t} onClick={() => op.adjustTimer(-1)}>−1m</Btn>
    <Btn small disabled={!t} onClick={() => op.adjustTimer(1)}>+1m</Btn>
    <Btn small disabled={!t} onClick={op.clearTimer}>■</Btn>
  </Row>;
}

export function TimerPresets({ op }: { op: Operator }) {
  return <div className="wf-presets" title="Presets that don't fit are hidden, longest first">
    <div className="wf-presets-row">
      {[1, 3, 5, 10, 15, 20, 30, 60].map(m => <Btn key={m} small onClick={() => op.startTimer(m)}>{m === 60 ? '1hr' : `${m}m`}</Btn>)}
      <span className="wf-presets-custom"><input placeholder="Custom"/><span>m</span><Btn small>▶</Btn></span>
    </div>
  </div>;
}

export function TimerBlock({ op }: { op: Operator }) {
  return <Col gap={4}>
    <Row center gap={4}><span className="wf-grow"><TimerReadout op={op}/></span><TimerControls op={op}/></Row>
    <TimerPresets op={op}/>
  </Col>;
}

export function MessageBlock({ op }: { op: Operator }) {
  return <Row gap={0}>
    <Field grow placeholder="Note to the stage…" value={op.message.text} onChange={op.setMessageText}/>
    <Btn disabled={!op.message.text} onClick={() => op.setMessageText('')}>✕</Btn>
    <Btn on={op.message.shown} onClick={op.toggleMessage}>{op.message.shown ? 'Hide' : 'Show'}</Btn>
  </Row>;
}
