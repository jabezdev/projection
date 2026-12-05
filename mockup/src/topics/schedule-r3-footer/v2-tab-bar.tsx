import { Btn, Col, Grid, Muted, Row, Spacer } from '../../kit';
import { Frame } from '../_schedule-r3/frame';

export const title = 'Tool bar + status';
export const idea = 'Five equal tool keys with a glyph, label and shortcut, and a status line above them for sync and version, so trouble shows in one place.';

const tools: [string, string, string][] = [['▤', 'Library', 'Ctrl+L'], ['✚', 'Bible', 'Ctrl+B'], ['◐', 'Themes', ''], ['⌕', 'Search', 'Ctrl+K'], ['⚙', 'Settings', 'Ctrl+,']];

function Footer() {
  return <Col gap={4}>
    <Row center gap={4}><Muted>● Synced 2 min ago</Muted><Spacer/><Muted>PALTO 0.12</Muted></Row>
    <Grid cols={5} gap={3}>{tools.map(([glyph, label, key]) => <Btn key={label} big kbd={key || undefined}><span>{glyph}</span>{label}</Btn>)}</Grid>
  </Col>;
}

export default function Variant() {
  return <Frame Footer={Footer}/>;
}
