import { useState } from 'react';
import { Box, Btn, Col, Grid, Muted, Row, Spacer } from '../../kit';
import { Frame } from '../_schedule-r3/frame';

export const title = 'Tools drawer';
export const idea = 'A single Tools bar that opens upward into a labelled drawer (what each tool does and its shortcut); Search stays outside it because it is used Live.';

const tools: [string, string, string][] = [
  ['Library', 'Songs and media, import, relink', ''], ['Bible', 'Find a passage, show now', 'Ctrl+B'],
  ['Themes', 'Looks and motion editor', ''], ['Settings', 'Screens, controls, sync, system', 'Ctrl+,'],
];

function Footer() {
  const [open, setOpen] = useState(false);
  return <Col gap={4}>
    {open && <Box gap={4}>
      <Grid cols={2} gap={4}>{tools.map(([name, what, key]) => <Btn key={name} kbd={key || undefined}><Col gap={0}><b>{name}</b><Muted>{what}</Muted></Col></Btn>)}</Grid>
      <Muted>● Synced 2 min ago, PALTO 0.12</Muted>
    </Box>}
    <Row center gap={4}><Btn small on={open} onClick={() => setOpen(!open)}>{open ? '▾' : '▴'} Tools</Btn><Spacer/><Muted>● Synced</Muted><Btn small kbd="Ctrl+K">⌕ Search</Btn></Row>
  </Col>;
}

export default function Variant() {
  return <Frame Footer={Footer}/>;
}
