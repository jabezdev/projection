import { useState } from 'react';
import { Btn, Col, Modal, Muted, Note, Row, Segmented, Spacer, Tag } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { DEFAULT_THEME, Editor, LookControls, Slide, themes, useLook } from '../_song-editor-r4/shell';

export const title = 'One theme editor everywhere';
export const idea = 'The Look page stays simple: pick a theme from big cards. All styling happens in one shared Theme editor, opened from here, from Settings or from Themes. Opened from a song, it asks whether you are editing the theme for every song or a copy for this song only.';

export default function Variant() {
  const s = useSheet();
  const lk = useLook();
  const [open, setOpen] = useState(true);
  const [scope, setScope] = useState('This song only');
  return <Editor s={s} page={1}>
    <Row grow gap={12}>
      <Col grow gap={8} scroll>
        <Row center><b className="wf-grow">Choose this song’s look</b><Btn small>+ New theme</Btn></Row>
        <div className="wf-grid" style={{ gridTemplateColumns: 'repeat(3, minmax(0, 1fr))' }}>
          {themes.map(t => <div key={t.name} className={lk.theme === t.name ? 'is-sel' : undefined} style={{ padding: 4, cursor: 'pointer' }} onClick={() => lk.setTheme(t.name)}>
            <Slide look={t.look} text={s.slideText} name={t.name} scale={0.13}/>
            <Row center gap={4}><b className="wf-grow">{t.name}</b>{t.name === DEFAULT_THEME && <Tag>Default</Tag>}{t.mine && <Tag>Mine</Tag>}<Btn small onClick={() => { lk.setTheme(t.name); setOpen(true); }}>Edit…</Btn></Row>
          </div>)}
        </div>
      </Col>
      <Col w={300} gap={8}>
        <Slide look={lk.look} text={s.slideText} scale={0.14}/>
        <Muted>“{lk.theme}”{lk.edited ? ' with changes for this song' : ''}</Muted>
        <Note>Settings → Projection: “Default theme ▾” and “Manage themes…”, which opens this same editor.</Note>
      </Col>
    </Row>
    <Modal open={open} onClose={() => setOpen(false)} title={`Theme editor, ${lk.theme}`} w={1100}>
      <Row center gap={6}><Muted>Editing</Muted><Segmented options={['This song only', `“${lk.theme}” for every song`]} value={scope} onChange={setScope}/><Spacer/>{scope !== 'This song only' && <Muted>Used by 14 songs</Muted>}</Row>
      <Row gap={12}>
        <Col grow gap={6}><Slide look={lk.look} text={s.slideText} scale={0.3}/><Row gap={4}>{s.strip.slice(0, 5).map((x, i) => <div key={i} style={{ flex: 1 }}><Slide look={lk.look} text={x.text} name={`${x.code}/${x.slide + 1}`} scale={0.06}/></div>)}</Row></Col>
        <Col w={300} scroll style={{ maxHeight: 460 }}><LookControls lk={lk}/></Col>
      </Row>
      <Row gap={4}><Btn small>Save as new theme…</Btn><Spacer/><Btn onClick={() => setOpen(false)}>Cancel</Btn><Btn on onClick={() => setOpen(false)}>{scope === 'This song only' ? 'Apply to this song' : 'Save theme'}</Btn></Row>
    </Modal>
  </Editor>;
}
