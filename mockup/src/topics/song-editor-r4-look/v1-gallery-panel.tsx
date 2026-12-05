import { Col, Grid, Muted, Note, Row, Tag } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { DEFAULT_THEME, Editor, LookControls, SaveBar, Slide, themes, useLook } from '../_song-editor-r4/shell';

export const title = 'Theme gallery + full panel';
export const idea = 'Themes on the left as live mini slides showing this song’s words. The big slide in the middle, then every Projection setting on the right. Any change is for this song only (marked •) until you save it into the theme or as a new one.';

export default function Variant() {
  const s = useSheet();
  const lk = useLook();
  return <Editor s={s} page={1}>
    <Row grow gap={12}>
      <Col w={250} gap={6} scroll>
        <Row center><b className="wf-grow">Themes</b><Muted>+ New theme</Muted></Row>
        {themes.map(t => <div key={t.name} className={lk.theme === t.name ? 'is-sel' : undefined} style={{ cursor: 'pointer', padding: 3 }} onClick={() => lk.setTheme(t.name)}>
          <Slide look={t.look} text={s.slideText} name={t.name} scale={0.1}/>
          <Row gap={4}>{t.name === DEFAULT_THEME && <Tag>Default</Tag>}{t.mine && <Tag>Mine</Tag>}{lk.theme === t.name && lk.edited > 0 && <Tag>edited for this song</Tag>}</Row>
        </div>)}
      </Col>
      <Col grow gap={8}>
        <Slide look={lk.look} text={s.slideText} scale={0.42}/>
        <Grid cols={4} gap={6}>{s.strip.slice(0, 4).map((x, i) => <div key={i} style={{ cursor: 'pointer' }} onClick={() => s.look(x.code, x.slide)}><Slide look={lk.look} text={x.text} name={`${x.code}/${x.slide + 1}`} scale={0.1}/></div>)}</Grid>
        <Note>Settings → Projection keeps only “Default theme: {DEFAULT_THEME} ▾” and a link to manage themes. New songs start on the default.</Note>
      </Col>
      <Col w={300} scroll><LookControls lk={lk}/></Col>
    </Row>
    <SaveBar lk={lk}/>
  </Editor>;
}
