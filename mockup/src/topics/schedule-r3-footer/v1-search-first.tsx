import { Btn, Col, Field, Row } from '../../kit';
import { Frame } from '../_schedule-r3/frame';

export const title = 'Search first';
export const idea = 'Search is the one tool used during Live, so it becomes a full-width box (Ctrl+K) for songs, verses and media; the other tools shrink to a quiet row under it.';

function Footer() {
  return <Col gap={4}>
    <Row center gap={4}><Field grow placeholder="⌕ Search songs, Bible, media…"/><Btn small kbd="Ctrl+K">Go</Btn></Row>
    <Row gap={4}><Btn small grow>Library</Btn><Btn small grow kbd="Ctrl+B">Bible</Btn><Btn small grow>Themes</Btn><Btn small title="Settings">⚙</Btn></Row>
  </Col>;
}

export default function Variant() {
  return <Frame Footer={Footer}/>;
}
