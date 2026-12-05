import { useState } from 'react';
import { Btn, Col, Muted, Row, Segmented, Spacer, Tag } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor, LookControls, Slide, themes, useLook } from '../_song-editor-r4/shell';
import { changes, ThemeCard, ThemeEditor } from '../_song-editor-r5/look';

export const title = 'Song changes as a list';
export const idea = 'Same gallery and popup. The right panel opens with this song’s changes as a list (theme value → song value, ↺ to undo one, ⤴ to push it into the theme), with the full controls under it. A Song / Theme switch on the slide shows the difference.';

export default function Variant() {
  const s = useSheet();
  const lk = useLook('Bold caps', { size: 72, caps: false });
  const [editing, setEditing] = useState<string | null>(null);
  const [view, setView] = useState('This song');
  return <Editor s={s} page={1}>
    <Row grow gap={12}>
      <Col w={240} gap={6} scroll>
        <Row center><b className="wf-grow">Themes</b><Btn small onClick={() => setEditing('+new')}>+ New</Btn></Row>
        {themes.map(t => <ThemeCard key={t.name} s={s} name={t.name} on={lk.theme === t.name} edited={lk.edited} onPick={() => lk.setTheme(t.name)} onEdit={() => setEditing(t.name)}/>)}
      </Col>
      <Col grow gap={6}>
        <Row center gap={6}><Muted>Show</Muted><Segmented options={['This song', `Theme “${lk.theme}”`]} value={view} onChange={setView}/><Spacer/>{lk.edited > 0 && <Tag>{lk.edited} changes for this song</Tag>}</Row>
        <Slide look={view === 'This song' ? lk.look : lk.base} text={s.slideText} name={view === 'This song' ? 'Morning Light' : lk.theme} scale={0.4}/>
      </Col>
      <Col w={330} gap={8} scroll>
        <Col gap={3} style={{ border: '2px solid #111', padding: 6 }}>
          <b>THIS SONG ONLY, Morning Light</b>
          <Muted>Based on “{lk.theme}”. Nothing here changes the theme unless you press ⤴.</Muted>
          {changes(lk).map(c => <Row key={c.k} center gap={4} style={{ borderTop: '1px solid #ccc', paddingTop: 3 }}>
            <b className="wf-grow">{c.name}</b><Muted>{c.from}</Muted><span>→</span><b>{c.to}</b>
            <Btn small title="Put into the theme for every song">⤴</Btn><Btn small title="Back to the theme value" onClick={() => lk.reset(c.k)}>↺</Btn>
          </Row>)}
          {!lk.edited && <Muted>No changes yet.</Muted>}
        </Col>
        <LookControls lk={lk} note="Any change below is added to the list above."/>
      </Col>
    </Row>
    <ThemeEditor key={editing ?? ''} s={s} name={editing} onClose={() => setEditing(null)}/>
  </Editor>;
}
