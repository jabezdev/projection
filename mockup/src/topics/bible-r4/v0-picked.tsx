import { Btn, Col, Img, Muted, Pop, Row, Spacer } from '../../kit';
import { backgrounds, looks, Frame } from '../bible-r3/shell';

export const title = 'Look tiles, stacked buttons';
export const idea = 'Look and Background are small preview tiles you can see at a glance; clicking one opens a grid of choices with pictures. On the right, Show now is a big filled button with Add to the end as a smaller one under it, so the main action is unmistakable.';

const Tile = ({ name, value }: { name: string; value: string }) => <Col gap={2} w={110}><Img label={value} h={50}/><Muted>{name}</Muted></Col>;

export default function Variant() {
  return <Frame bar={b => <Row center gap={10} style={{ borderTop: '1px solid #000', paddingTop: 8 }}>
    <Muted>{b.onAir ? `On air: ${b.label}` : ''}</Muted>
    <Spacer/>
    <Pop label={<Tile name="Look" value={b.look}/>} up right>
      <Row gap={6}>{looks.map(l => <Btn key={l} on={l === b.look} onClick={() => b.setLook(l)}><Col gap={2} w={100}><Img h={44}/>{l}</Col></Btn>)}</Row>
      <Btn small wide>Edit looks…</Btn>
    </Pop>
    <Pop label={<Tile name="Background" value={b.background}/>} up right>
      <Row gap={6}>{backgrounds.map(l => <Btn key={l} on={l === b.background} onClick={() => b.setBackground(l)}><Col gap={2} w={100}><Img h={44}/>{l}</Col></Btn>)}</Row>
      <Btn small wide>Pick from the library…</Btn>
    </Pop>
    <Col gap={3} w={200}>
      <Btn big on disabled={!b.picks.length} kbd="Enter" onClick={() => b.show()}>Show now</Btn>
      <Btn small disabled={!b.picks.length} onClick={b.add}>{b.added ? 'Added' : 'Add to the end'} <Muted>Ctrl+Enter</Muted></Btn>
    </Col>
  </Row>}/>;
}
