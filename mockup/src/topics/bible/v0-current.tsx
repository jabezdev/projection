import { useState } from 'react';
import { Box, Btn, Col, Field, Muted, Row, Screen, Select, Spacer } from '../../kit';
import { refLabel, searchWords } from '../../data/bible';
import { text, useBible } from './shell';

export const title = 'Current';
export const idea = 'Today’s popup: one box for a reference or words, two dropdowns for translations, a plain verse list, then Add to the end or Show now.';

export default function Variant() {
  const b = useBible();
  const [query, setQuery] = useState('John 3:16-17');
  const isRef = /\d/.test(query);
  const hits = isRef ? [] : searchWords(query);
  const change = (q: string) => { setQuery(q); if (/\d/.test(q)) b.typed(q); };
  return <Screen>
    <Row grow center style={{ justifyContent: 'center' }}>
      <Box w={560} h={620} title="Bible" actions={<Btn small>✕</Btn>}>
        <Field placeholder="John 3:16, Awit 23, or words like “shepherd”" value={query} onChange={change}/>
        <Row gap={6}>
          <Select label="Translation" options={['KJV (King James Version)', 'ADB (Ang Dating Biblia 1905)']}/>
          <Select label="Side by side" options={['None', 'ADB (Ang Dating Biblia 1905)']} value={b.parallel ? 'ADB (Ang Dating Biblia 1905)' : 'None'} onChange={v => b.setParallel(v !== 'None')}/>
        </Row>
        <Col grow scroll gap={6}>
          {isRef && b.ref ? <>
            <Row><b className="wf-grow">{b.label} (KJV)</b><Muted>{b.ref.to - b.ref.from + 1} slides</Muted></Row>
            {Array.from({ length: b.ref.to - b.ref.from + 1 }, (_, i) => b.ref!.from + i).map(v => <Col key={v} gap={2}><Muted>{b.label.split(':')[0]}:{v}</Muted><span>{text(b, v)}</span>{b.parallel && <Muted>{text(b, v, 'ADB')}</Muted>}</Col>)}
          </> : hits.length ? hits.map(h => <Box key={refLabel(h.ref)} flat onClick={() => change(refLabel(h.ref))}><b>{refLabel(h.ref)}</b><span>{h.text}</span></Box>)
            : <Muted>Type a reference to see it, or a few words to search.</Muted>}
        </Col>
        <Row gap={6}><Spacer/><Btn>Add to the end</Btn><Btn tally="next">Show now</Btn></Row>
      </Box>
    </Row>
  </Screen>;
}
