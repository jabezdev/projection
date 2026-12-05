import { useState } from 'react';
import { Btn, Col, Muted, Row, Spacer, Tag } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor, fonts, Slide, themes, useLook, type Look } from '../_song-editor-r4/shell';
import { show, ThemeCard, ThemeEditor } from '../_song-editor-r5/look';

export const title = 'Every field says where it comes from';
export const idea = 'The song’s own look is pinned at the top of the gallery as “This song”. The right panel is a table of every setting with a source column: “theme” in grey, or “this song” in bold with ↺. You can never miss what is song-only.';

const rows: [keyof Look, string, string[]][] = [
  ['font', 'Font', fonts], ['weight', 'Weight', ['Regular', 'Bold']], ['size', 'Size', ['56', '64', '72', '80']], ['caps', 'Caps', ['on', 'off']],
  ['colour', 'Text colour', ['White', 'Cream', 'Yellow', 'Black']], ['outline', 'Outline', ['on', 'off']], ['glow', 'Glow', ['on', 'off']], ['shadow', 'Shadow', ['on', 'off']],
  ['box', 'Box', ['on', 'off']], ['place', 'Placement', ['Top', 'Middle', 'Lower']], ['transition', 'Transition', ['Cut', 'Fade', 'Slide']],
];
const parse = (k: keyof Look, v: string) => (k === 'size' ? Number(v) : ['caps', 'outline', 'glow', 'shadow', 'box'].includes(k) ? v === 'on' : v) as never;

export default function Variant() {
  const s = useSheet();
  const lk = useLook('Bold caps', { size: 72, place: 'Lower' });
  const [editing, setEditing] = useState<string | null>(null);
  return <Editor s={s} page={1}>
    <Row grow gap={12}>
      <Col w={240} gap={6} scroll>
        <Col gap={2} style={{ border: '2px dashed #111', padding: 4 }}>
          <Row center><b className="wf-grow">This song</b><Tag>{lk.edited} changes</Tag></Row>
          <Slide look={lk.look} text={s.slideText} name="Morning Light" scale={0.1}/>
          <Muted>= “{lk.theme}” + this song’s changes</Muted>
        </Col>
        <Row center><b className="wf-grow">Themes</b><Btn small onClick={() => setEditing('+new')}>+ New</Btn></Row>
        {themes.map(t => <ThemeCard key={t.name} s={s} name={t.name} on={lk.theme === t.name} edited={0} onPick={() => lk.setTheme(t.name)} onEdit={() => setEditing(t.name)}/>)}
      </Col>
      <Col grow gap={6}><Slide look={lk.look} text={s.slideText} scale={0.4}/><Muted>Showing this song. Pick a theme on the left to restyle; this song’s changes are cleared when you switch.</Muted></Col>
      <Col w={360} gap={2} scroll>
        <Row center gap={4}><b className="wf-grow">Settings</b><Muted>source</Muted></Row>
        {rows.map(([k, name, opts]) => {
          const mine = k in lk.over;
          return <Row key={k} center gap={4} style={{ borderTop: '1px solid #ddd', padding: '3px 0' }}>
            <span style={{ width: 82, fontWeight: mine ? 700 : 400 }}>{name}</span>
            <select className="wf-field" style={{ flex: 1 }} value={show(lk.look[k])} onChange={e => lk.set(k, parse(k, e.target.value))}>{opts.map(o => <option key={o}>{o}</option>)}</select>
            {mine ? <><b style={{ width: 66 }}>this song</b><Btn small onClick={() => lk.reset(k)}>↺</Btn></> : <span style={{ width: 92 }} className="wf-muted">theme</span>}
          </Row>;
        })}
        <Spacer/>
        <Row gap={4}><Btn small disabled={!lk.edited} onClick={() => lk.reset()}>Reset song to theme</Btn><Btn small disabled={!lk.edited}>Save as new theme…</Btn></Row>
      </Col>
    </Row>
    <ThemeEditor key={editing ?? ''} s={s} name={editing} onClose={() => setEditing(null)}/>
  </Editor>;
}
