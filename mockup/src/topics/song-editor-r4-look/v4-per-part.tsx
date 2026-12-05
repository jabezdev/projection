import { useState } from 'react';
import { Btn, Col, Grid, List, Muted, Row, Select, Tag } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { DEFAULT_THEME, Editor, LookControls, SaveBar, Slide, themes, useLook } from '../_song-editor-r4/shell';

export const title = 'Look per part';
export const idea = 'Bold: the song has a theme, and each part can change it again, so the chorus can be bigger and in caps while verses stay calm. Parts on the left say “as song” or how many changes; the filmstrip shows every slide in its own look.';

export default function Variant() {
  const s = useSheet();
  const song = useLook();
  const chorus = useLook('Bold caps');
  const [target, setTarget] = useState('Whole song');
  const targets = ['Whole song', ...s.parts.map(p => `${p.code}, ${p.kind}`)];
  const lk = target.startsWith('C ') ? chorus : song;
  const lookFor = (code: string) => code === 'C' ? chorus.look : song.look;
  return <Editor s={s} page={1}>
    <Row grow gap={12}>
      <Col w={220} gap={6}>
        <b>Style for</b>
        <List items={targets.map(t => <><span className="wf-grow">{t}</span><Muted>{t === 'Whole song' ? song.theme : t.startsWith('C ') ? '2 changes' : 'as song'}</Muted></>)} active={targets.indexOf(target)} onPick={i => { setTarget(targets[i]); if (i) s.look(s.parts[i - 1].code); }}/>
        <Muted>A part only stores what it changes. Everything else follows the song.</Muted>
      </Col>
      <Col grow gap={8}>
        <Row center gap={6}><Tag>{target}</Tag>{target === 'Whole song' && <Select options={themes.map(t => t.name)} value={song.theme} onChange={song.setTheme}/>}{target === 'Whole song' && song.theme === DEFAULT_THEME && <Muted>default from Settings</Muted>}</Row>
        <Col w={620}><Slide look={lk.look} text={s.slideText} scale={0.3}/></Col>
        <Grid cols={6} gap={4}>{s.strip.slice(0, 12).map((x, i) => <div key={i} style={{ cursor: 'pointer' }} onClick={() => s.look(x.code, x.slide)}><Slide look={lookFor(x.code)} text={x.text} name={`${x.code}/${x.slide + 1}`} scale={0.06}/></div>)}</Grid>
      </Col>
      <Col w={290} scroll gap={6}>
        <LookControls lk={lk}/>
        {target !== 'Whole song' && <Btn small onClick={() => lk.reset()}>Make {target.split(' ')[0]} follow the song again</Btn>}
      </Col>
    </Row>
    <SaveBar lk={song}/>
  </Editor>;
}
