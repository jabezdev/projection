import { useState } from 'react';
import { Btn, Col, Grid, Muted, Row } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor, Slide, SongStyle, ThemeCard, ThemeEditor, themes, useLook } from '../_song-editor-r6/shell';

export const title = 'Notes applied';
export const idea = 'Round 5 v1 with your notes: Edit appears inside a thumbnail on hover and Default sits at its top right; the styling panel says “this song only”, shows the theme value under each changed setting, and ends with Reset, Save into theme and Save as new theme. No back or next buttons.';

export default function Variant() {
  const s = useSheet();
  const lk = useLook('Bold caps', { size: 72, place: 'Lower' });
  const [editing, setEditing] = useState<string | null>(null);
  return <Editor s={s} page="Look">
    <Row grow gap={12}>
      <Col w={240} gap={6} scroll>
        <Row center><b className="wf-grow">Themes</b><Btn small onClick={() => setEditing('+new')}>+ New</Btn></Row>
        {themes.map(t => <ThemeCard key={t.name} s={s} theme={t.name} on={lk.theme === t.name} onPick={() => lk.setTheme(t.name)} onEdit={() => setEditing(t.name)}/>)}
        <Muted>Hover a theme to edit it for every song. Settings picks the default theme.</Muted>
      </Col>
      <Col grow gap={8}>
        <Slide look={lk.look} text={s.slideText} name="Projection, Sunrise loop" scale={0.4}/>
        <Grid cols={4} gap={6}>{s.strip.slice(0, 4).map((x, i) => <div key={i} style={{ cursor: 'pointer' }} onClick={() => s.look(x.code, x.slide)}><Slide look={lk.look} text={x.text} name={`${x.code} ${x.slide + 1}`} scale={0.1}/></div>)}</Grid>
      </Col>
      <Col w={300}><SongStyle lk={lk}/></Col>
    </Row>
    <ThemeEditor key={editing ?? ''} s={s} theme={editing} onClose={() => setEditing(null)}/>
  </Editor>;
}
