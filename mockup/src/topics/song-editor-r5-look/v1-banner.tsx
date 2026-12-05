import { useState } from 'react';
import { Btn, Col, Grid, Note, Row, Tag } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor, LookControls, SaveBar, Slide, themes, useLook } from '../_song-editor-r4/shell';
import { SongBanner, ThemeCard, ThemeEditor } from '../_song-editor-r5/look';

export const title = 'Gallery, editor popup, song panel';
export const idea = 'Themes on the left; Edit… opens the shared Theme editor popup (every song). The right panel is the full set of controls for this song only, under a dashed “FOR THIS SONG ONLY” banner that lists what changed. Changed fields carry a •.';

export default function Variant() {
  const s = useSheet();
  const lk = useLook();
  const [editing, setEditing] = useState<string | null>(null);
  return <Editor s={s} page={1}>
    <Row grow gap={12}>
      <Col w={240} gap={6} scroll>
        <Row center><b className="wf-grow">Themes</b><Btn small onClick={() => setEditing('+new')}>+ New</Btn></Row>
        {themes.map(t => <ThemeCard key={t.name} s={s} name={t.name} on={lk.theme === t.name} edited={lk.edited} onPick={() => lk.setTheme(t.name)} onEdit={() => setEditing(t.name)}/>)}
      </Col>
      <Col grow gap={8}>
        <div style={{ position: 'relative' }}>
          <Slide look={lk.look} text={s.slideText} scale={0.4}/>
          {lk.edited > 0 && <div style={{ position: 'absolute', top: 6, right: 6, zIndex: 3 }}><Tag>“{lk.theme}” + {lk.edited} for this song</Tag></div>}
        </div>
        <Grid cols={4} gap={6}>{s.strip.slice(0, 4).map((x, i) => <div key={i} style={{ cursor: 'pointer' }} onClick={() => s.look(x.code, x.slide)}><Slide look={lk.look} text={x.text} name={`${x.code}/${x.slide + 1}`} scale={0.1}/></div>)}</Grid>
        <Note>Settings → Projection: “Default theme ▾” and “Manage themes…” (same popup).</Note>
      </Col>
      <Col w={310} gap={8} scroll>
        <SongBanner lk={lk}/>
        <LookControls lk={lk}/>
      </Col>
    </Row>
    <SaveBar lk={lk}/>
    <ThemeEditor key={editing ?? ''} s={s} name={editing} onClose={() => setEditing(null)}/>
  </Editor>;
}
