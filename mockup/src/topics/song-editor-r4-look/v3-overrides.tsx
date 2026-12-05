import { Btn, Col, Muted, Pop, Row, Select, Spacer, Tag } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { DEFAULT_THEME, Editor, LookControls, SaveBar, Slide, themes, useLook, type Look } from '../_song-editor-r4/shell';

export const title = 'Theme + this song’s changes';
export const idea = 'Pick one theme, then see this song’s changes as a short list (Size 80 → 72 ↺), with the theme and the song shown side by side. You always know what is the theme and what is just this song, and you can push a change back into the theme one at a time.';

const label: Record<keyof Look, string> = { font: 'Font', weight: 'Weight', size: 'Size', caps: 'Caps', colour: 'Text colour', outline: 'Outline', glow: 'Glow', shadow: 'Shadow', box: 'Box', place: 'Placement', transition: 'Transition' };
const show = (v: unknown) => typeof v === 'boolean' ? (v ? 'on' : 'off') : String(v);

export default function Variant() {
  const s = useSheet();
  const lk = useLook();
  const keys = Object.keys(lk.over) as (keyof Look)[];
  return <Editor s={s} page={1}>
    <Row grow gap={12}>
      <Col w={360} gap={8}>
        <Select label="Theme" options={themes.map(t => `${t.name}${t.name === DEFAULT_THEME ? ' (default)' : ''}${t.mine ? ' (mine)' : ''}`)} value={lk.theme} onChange={v => lk.setTheme(v.replace(/ \(.+\)$/, ''))}/>
        <Row gap={4}><Btn small>Edit theme…</Btn><Btn small>Duplicate</Btn><Btn small>+ New theme</Btn></Row>
        <Row center><b className="wf-grow">Changes for this song</b><Tag>{keys.length}</Tag></Row>
        <Col gap={0}>{keys.length ? keys.map(k => <div key={k} className="wf-list-item">
          <b>{label[k]}</b><span className="wf-grow">{show(lk.base[k])} → {show(lk.over[k])}</span><Btn small title="Put this change into the theme">⤴ theme</Btn><Btn small onClick={() => lk.reset(k)}>↺</Btn>
        </div>) : <Muted>None. The song uses “{lk.theme}” exactly.</Muted>}</Col>
        <Pop label="+ Change something for this song" small><LookControls lk={lk}/></Pop>
        <Spacer/>
        <Col gap={4} style={{ border: '1.5px dashed #777', padding: 6 }}>
          <Muted>SETTINGS → PROJECTION BECOMES</Muted>
          <Row center gap={4}><span className="wf-grow">Default theme</span><Btn small>{DEFAULT_THEME} ▾</Btn></Row>
          <Btn small>Manage themes…</Btn>
        </Col>
      </Col>
      <Col grow gap={8}>
        <Row gap={8}>
          <Col grow gap={2}><Muted>Theme “{lk.theme}”</Muted><Slide look={lk.base} text={s.slideText} name={lk.theme} scale={0.2}/></Col>
          <Col grow gap={2}><Muted>This song</Muted><Slide look={lk.look} text={s.slideText} name="Morning Light" scale={0.2}/></Col>
        </Row>
      </Col>
    </Row>
    <SaveBar lk={lk}/>
  </Editor>;
}
