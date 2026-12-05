import { useRef, useState, type RefObject } from 'react';
import { Box, Btn, Check, Col, Grid, Row, Screen, Select, Tag } from '../../kit';
import { ConfidencePreview, ProjectionPreview, ScreenSwitch, TimerControls, TimerPresets, TimerReadout } from '../../blocks';
import { layers, useOperator } from '../../data/operator';

export const title = 'Confidence + mixer';
export const idea = 'Projection keys are visuals only: Logo, Black, Clear, Freeze on top; Restore and the four visual layers below. Confidence is a 4:3 preview that fills the space it has (drag the handle to shrink it, double-click to fill again; aspect in ▾). Timer presets stay on one row and hide the longest ones when narrow. A multiline stage note sits underneath. Audio is a tall strip: source and controls on top, Video / Music / Master faders below.';

const faint = '#bbb';

function Resize({ target, onHeight }: { target: RefObject<HTMLDivElement | null>; onHeight: (height: number | null) => void }) {
  const [held, setHeld] = useState(false);
  return <div title="Drag to resize the preview, double-click to fill the space" style={{ width: '100%', height: 10, cursor: 'ns-resize', display: 'grid', placeItems: 'center', touchAction: 'none', flexShrink: 0 }}
    onPointerDown={e => { e.currentTarget.setPointerCapture(e.pointerId); setHeld(true); }}
    onPointerUp={() => setHeld(false)}
    onDoubleClick={() => onHeight(null)}
    onPointerMove={e => {
      const el = target.current;
      if (!held || !el) return;
      const scale = el.getBoundingClientRect().height / el.offsetHeight || 1;
      onHeight(Math.max(80, el.offsetHeight + e.movementY / scale));
    }}>
    <span style={{ width: 40, borderTop: '3px double #111' }}/>
  </div>;
}

function Fader({ label, value, muted, off, onMute }: { label: string; value: number; muted: boolean; off?: boolean; onMute?: () => void }) {
  const ink = off ? faint : '#111';
  return <Col center gap={4} grow style={{ color: ink }}>
    <b style={{ fontSize: 11 }}>{label}</b>
    <div style={{ flex: '1 1 0', minHeight: 80, width: 16, border: `1.5px solid ${ink}`, position: 'relative' }}>
      <div style={{ position: 'absolute', left: 0, right: 0, bottom: 0, height: `${off || muted ? 0 : value}%`, background: ink }}/>
    </div>
    <span style={{ fontSize: 11 }}>{off ? 'none' : muted ? 'muted' : `${value}%`}</span>
    <Btn small on={muted && !off} disabled={off} onClick={onMute}>M</Btn>
  </Col>;
}

export default function Variant() {
  const op = useOperator();
  const { music } = op;
  const [video, setVideo] = useState(false);
  const [videoMuted, setVideoMuted] = useState(false);
  const [aspect, setAspect] = useState('4:3');
  const [previewHeight, setPreviewHeight] = useState<number | null>(null);
  const preview = useRef<HTMLDivElement>(null);
  const [w, h] = aspect.split(':').map(Number);
  const visual = layers.filter(([layer]) => layer !== 'audio');
  return <Screen>
    <Box>
      <Row center gap={6}><b className="wf-grow">PROJECTION {op.frozen && <Tag>Frozen</Tag>}</b><ScreenSwitch op={op} name="projection"/></Row>
      <ProjectionPreview op={op}/>
      <Grid cols={4} gap={4}>
        <Btn big on={op.display === 'logo'} kbd="L" onClick={() => op.setDisplay('logo')}>Logo</Btn>
        <Btn big on={op.display === 'black'} kbd="B" onClick={() => op.setDisplay('black')}>Black</Btn>
        <Btn big kbd="F1" onClick={op.clearAll}>Clear</Btn>
        <Btn big on={op.frozen} kbd="F8" onClick={op.toggleFreeze}>{op.frozen ? 'Unfreeze' : 'Freeze'}</Btn>
      </Grid>
      <Grid cols={5} gap={4}>
        <Btn big kbd="⇧F1" disabled={!op.canRestore} onClick={op.restore}>Restore</Btn>
        {visual.map(([layer, label, key]) => <Btn key={layer} big tally={op.cleared[layer] && 'off'} kbd={key} onClick={() => op.toggleLayer(layer)}>{label}</Btn>)}
      </Grid>
    </Box>
    <Row grow gap={0}>
      <Box grow title="Confidence" actions={<ScreenSwitch op={op} name="confidence" aspect={aspect} onAspect={setAspect}/>}>
        <div ref={preview} className="wf-fit" style={{ flex: previewHeight === null ? '1 1 0' : `0 1 ${previewHeight}px` }}>
          <ConfidencePreview op={op} ratio={`${w} / ${h}`} w={`min(100cqw, ${(w / h) * 100}cqh)`}/>
        </div>
        <Resize target={preview} onHeight={setPreviewHeight}/>
        <Row center gap={4}><span className="wf-grow"><TimerReadout op={op} size={24}/></span><TimerControls op={op}/></Row>
        <TimerPresets op={op}/>
        <textarea className="wf-field" rows={3} placeholder="Note to the stage…" value={op.message.text} onChange={e => op.setMessageText(e.target.value)}
          style={{ flex: previewHeight === null ? '0 0 auto' : '1 1 0', minHeight: 56, resize: 'none' }}/>
        <Row gap={4}>
          <Btn disabled={!op.message.text} onClick={() => op.setMessageText('')}>Clear</Btn>
          <Btn grow on={op.message.shown} onClick={op.toggleMessage}>{op.message.shown ? 'Hide from stage' : 'Show on stage'}</Btn>
        </Row>
      </Box>
      <Box basis={190} title="Audio">
        <Select options={['Offering music', 'Walk-in songs', 'Closing music']}/>
        <span className="wf-muted">1:12 / 3:40, Loops</span>
        <Grid cols={3} gap={2}>
          <Btn small on={music.playing} onClick={op.toggleMusic}>{music.playing ? '❚❚' : '▶'}</Btn>
          <Btn small>■</Btn>
          <Btn small>Fade</Btn>
        </Grid>
        <Btn small wide tally={op.cleared.audio && 'off'} kbd="F4" onClick={() => op.toggleLayer('audio')}>Clear audio</Btn>
        <Row grow gap={2}>
          <Fader label="Video" value={80} muted={videoMuted} off={!video} onMute={() => setVideoMuted(!videoMuted)}/>
          <Fader label="Music" value={music.volume} muted={music.muted} onMute={op.muteMusic}/>
          <Fader label="Master" value={music.master} muted={false}/>
        </Row>
        <div className="wf-note"><Check label="mockup: video on air" on={video} onChange={setVideo}/></div>
      </Box>
    </Row>
  </Screen>;
}
