import { Btn, Row, Spacer, Tag } from '../../kit';
import { Frame } from '../_schedule-r3/frame';

export const title = 'One grouped line';
export const idea = 'One thin line: content tools joined as a group (Library, Bible, Themes) on the left; search, sync state and settings on the right.';

function Footer() {
  return <Row center gap={4}>
    <Row gap={0}><Btn small>Library</Btn><Btn small>Bible</Btn><Btn small>Themes</Btn></Row>
    <Spacer/>
    <Btn small kbd="Ctrl+K">⌕</Btn>
    <Tag round>● Synced</Tag>
    <Btn small title="Settings">⚙</Btn>
  </Row>;
}

export default function Variant() {
  return <Frame Footer={Footer}/>;
}
