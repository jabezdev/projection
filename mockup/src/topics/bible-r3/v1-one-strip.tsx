import { Btn, Muted, Row, Select, Spacer } from '../../kit';
import { backgrounds, looks, Frame } from './shell';

export const title = 'One even strip';
export const idea = 'Everything on one line at the same height. Look and Background are dropdowns with their names beside them, then a gap, then Add to the end and a wide, filled Show now. A short line under Show now says where it goes.';

export default function Variant() {
  return <Frame bar={b => <Row center gap={6} style={{ borderTop: '1px solid #000', paddingTop: 8 }}>
    <Muted>{b.onAir ? `On air: ${b.label}` : b.added ? 'Added to the end of the service' : ''}</Muted>
    <Spacer/>
    <Row center gap={4}><Muted>Look</Muted><Select options={looks} value={b.look} onChange={b.setLook}/></Row>
    <Row center gap={4}><Muted>Background</Muted><Select options={backgrounds} value={b.background} onChange={b.setBackground}/></Row>
    <div style={{ width: 16 }}/>
    <Btn disabled={!b.picks.length} kbd="Ctrl+Enter" onClick={b.add}>{b.added ? 'Added' : 'Add to the end'}</Btn>
    <div title="Adds it after the item on air and shows the first verse" style={{ width: 200, display: 'flex' }}><Btn grow on disabled={!b.picks.length} kbd="Enter" onClick={() => b.show()}>Show now</Btn></div>
  </Row>}/>;
}
