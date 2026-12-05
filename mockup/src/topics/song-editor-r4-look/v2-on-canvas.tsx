import { useState } from 'react';
import { Btn, Col, Muted, Pop, Row, Select, Spacer, Tag } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { DEFAULT_THEME, Editor, fonts, LookControls, SaveBar, Slide, themes, useLook } from '../_song-editor-r4/shell';

export const title = 'Style on the slide';
export const idea = 'Like a design tool: themes are a strip across the top, and you click the words on the big slide to get a floating toolbar (font, weight, caps, size, box, outline). Drag the words to Top, Middle or Lower. The rarer settings sit behind “More…”.';

export default function Variant() {
  const s = useSheet();
  const lk = useLook();
  const [editing, setEditing] = useState(true);
  const l = lk.look;
  return <Editor s={s} page={1}>
    <Row gap={6}>
      {themes.map(t => <div key={t.name} style={{ width: 150, cursor: 'pointer', padding: 2 }} className={lk.theme === t.name ? 'is-sel' : undefined} onClick={() => lk.setTheme(t.name)}>
        <Slide look={t.look} text={s.slideText} name={`${t.name}${t.name === DEFAULT_THEME ? ', default' : ''}${t.mine ? ', mine' : ''}`} scale={0.08}/>
      </div>)}
      <Btn>+ New theme</Btn>
    </Row>
    <Col grow center gap={6}>
      {editing && <Row center gap={4} style={{ border: '2px solid #111', padding: 4, boxShadow: '4px 4px 0 #111' }}>
        <Select options={fonts} value={l.font} onChange={v => lk.set('font', v)}/>
        <Btn small on={l.weight === 'Bold'} onClick={() => lk.set('weight', l.weight === 'Bold' ? 'Regular' : 'Bold')}>B</Btn>
        <Btn small on={l.caps} onClick={() => lk.set('caps', !l.caps)}>AA</Btn>
        <Btn small onClick={() => lk.set('size', l.size - 4)}>A−</Btn><b>{l.size}</b><Btn small onClick={() => lk.set('size', l.size + 4)}>A+</Btn>
        <Btn small on={l.box} onClick={() => lk.set('box', !l.box)}>▭ Box</Btn><Btn small on={l.outline} onClick={() => lk.set('outline', !l.outline)}>Outline</Btn><Btn small on={l.shadow} onClick={() => lk.set('shadow', !l.shadow)}>Shadow</Btn>
        <Pop label="More…" small right><LookControls lk={lk}/></Pop>
      </Row>}
      <div style={{ width: 860, position: 'relative' }} onClick={() => setEditing(true)}>
        <Slide look={l} text={s.slideText} scale={0.4}>
          {['Top', 'Middle', 'Lower'].filter(p => p !== l.place).map(p => <div key={p} onClick={e => { e.stopPropagation(); lk.set('place', p); }}
            style={{ position: 'absolute', left: '20%', right: '20%', height: '14%', border: '1.5px dashed #bbb', display: 'grid', placeItems: 'center', fontSize: 11, cursor: 'pointer', ...(p === 'Top' ? { top: '4%' } : p === 'Lower' ? { bottom: '4%' } : { top: '43%' }) }}>drop here, {p}</div>)}
        </Slide>
      </div>
      <Row gap={6}><Muted>Click the words to style them. Drag them to a dashed zone to move them.</Muted><Spacer/>{lk.edited > 0 && <Tag>{lk.edited} change for this song</Tag>}</Row>
    </Col>
    <SaveBar lk={lk}/>
  </Editor>;
}
