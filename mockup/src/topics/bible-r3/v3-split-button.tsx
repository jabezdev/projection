import { Btn, Muted, Pop, Row, Spacer } from '../../kit';
import { backgrounds, looks, Frame } from './shell';

export const title = 'Split Show button';
export const idea = 'Fewer buttons: one filled Show now with a ▾ beside it for the other ways to add (to the end, after the item on air). Look and Background shrink to two small menu buttons that say what is chosen.';

export default function Variant() {
  return <Frame bar={b => <Row center gap={6} style={{ borderTop: '1px solid #000', paddingTop: 8 }}>
    <Pop label={`Look: ${b.look} ▾`} up small>{[...looks, 'Edit looks…'].map(l => <Btn key={l} small wide on={l === b.look} onClick={() => b.setLook(l)}>{l}</Btn>)}</Pop>
    <Pop label={`Background: ${b.background} ▾`} up small>{[...backgrounds, 'Pick from the library…'].map(l => <Btn key={l} small wide on={l === b.background} onClick={() => b.setBackground(l)}>{l}</Btn>)}</Pop>
    <Spacer/>
    <Muted>{b.onAir ? `On air: ${b.label}` : b.added ? 'Added to the end' : ''}</Muted>
    <Row gap={1}>
      <div style={{ width: 200, display: 'flex' }}><Btn grow on disabled={!b.picks.length} kbd="Enter" onClick={() => b.show()}>Show now</Btn></div>
      <Pop label="▾" up right>
        <Btn small wide onClick={b.add}>Add to the end <Muted>Ctrl+Enter</Muted></Btn>
        <Btn small wide onClick={b.add}>Add after the item on air</Btn>
        <Btn small wide onClick={() => b.show()}>Show now</Btn>
      </Pop>
    </Row>
  </Row>}/>;
}
