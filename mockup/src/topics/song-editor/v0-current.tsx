import { Col, Field, Muted, Row } from '../../kit';
import { Arrangement, BackgroundPick, Credits, EditorBar, Frame, Graphics, LyricCard, PartPalette, Preview, useSong } from './shell';

export const title = 'Current editor';
export const idea = 'Today: a modal. Lyrics on the left as one card per part (blank line = new slide), and a right panel with the preview, title, credits, arrangement chips, background and graphics.';

export default function Variant() {
  const s = useSong();
  return <Frame>
    <EditorBar s={s}/>
    <Row grow gap={12}>
      <Col grow gap={6}>
        <Row center gap={6}><b>Lyrics</b><Muted>A blank line starts a new slide</Muted></Row>
        <PartPalette s={s}/>
        <Col grow scroll gap={6}>{s.parts.map(p => <LyricCard key={p.code} s={s} part={p}/>)}</Col>
      </Col>
      <Col w={420} scroll gap={8}>
        <Preview s={s}/>
        <Field label="Title" value={s.song.title}/>
        <Credits/>
        <Col gap={2}><Muted>Arrangement</Muted><Arrangement s={s}/></Col>
        <BackgroundPick s={s}/>
        <Graphics s={s}/>
      </Col>
    </Row>
  </Frame>;
}
