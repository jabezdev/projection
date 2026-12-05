import { useState } from 'react';
import { Box, Btn, Col, Grid, H, List, Muted, Pop, Row, Screen, Spacer, Tag } from '../../kit';
import { entries, entryId, entryKind, entryTitle, type Entry } from '../../data/library';
import { Details, Search, Thumb, Tile, useLibrary } from '../library/shell';
import { smart, tagged, types, useView } from './shell';

export const title = 'Collections as sets';
export const idea = 'Bold: a collection can be an ordered set (Christmas medley, Communion) that goes into a service as one block, or a pool (Backgrounds, Countdowns) that the song editor and settings pick from. Sets show as a running order, pools as a grid.';

const sets = [{ name: 'Communion set', items: ['here', 'river', 'pad'] }, { name: 'Christmas medley', items: ['great', 'skies'] }];
const pools = ['Background', 'Countdown', 'Pads'];

export default function Variant() {
  const lib = useLibrary();
  const v = useView();
  const [setName, setSetName] = useState<string | null>(null);
  const set = sets.find(s => s.name === setName);
  const list = lib.list.filter(v.test);
  const n = (t: (e: Entry) => boolean) => entries.filter(t).length;
  const pick = (name: string, isSet = false) => { setSetName(isSet ? name : null); if (!isSet) v.setView(name); };
  return <Screen>
    <Box grow style={{ margin: 24 }}>
      <Row center gap={6}>
        <H>Library</H><Search lib={lib}/>
        <Pop label="+ Add ▾" right>{['New song', 'Import files…', 'Import OpenLyrics…', 'New set', 'New pool'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop><Btn>✕</Btn>
      </Row>
      <Row grow gap={10}>
        <Col w={220} gap={6} scroll>
          <Muted>LIBRARY</Muted>
          <List items={[...types, ...smart].map(([name, t]) => <><span className="wf-grow">{name}</span><Muted>{n(t)}</Muted></>)} active={setName ? -1 : [...types, ...smart].findIndex(([x]) => x === v.view)} onPick={i => pick([...types, ...smart][i][0])}/>
          <Row center><Muted>SETS, go in as one block</Muted><Spacer/><Btn small>+</Btn></Row>
          <List items={sets.map(s => <><span className="wf-grow">≡ {s.name}</span><Muted>{s.items.length}</Muted></>)} active={sets.findIndex(s => s.name === setName)} onPick={i => pick(sets[i].name, true)}/>
          <Row center><Muted>POOLS, pick from</Muted><Spacer/><Btn small>+</Btn></Row>
          <List items={pools.map(p => <><span className="wf-grow">▦ {p.endsWith("s") ? p : `${p}s`}</span><Muted>{n(tagged(p))}</Muted></>)} active={setName ? -1 : pools.indexOf(v.view)} onPick={i => pick(pools[i])}/>
          <Muted>Drag items onto a set or pool.</Muted>
        </Col>
        {set ? <Col grow gap={8}>
          <Row center gap={6}><Tag>Set</Tag><H>{set.name}</H><Spacer/><Btn>+ Add set to service</Btn><Pop label="⋯" right>{['Rename', 'Duplicate', 'Save as service template', 'Delete set'].map(a => <Btn key={a} small wide>{a}</Btn>)}</Pop></Row>
          <Muted>Order is kept when added. Each song can use its own arrangement here.</Muted>
          <Col gap={0}>{set.items.map((id, i) => {
            const e = entries.find(x => entryId(x) === id)!;
            return <div key={id} className={`wf-list-item${lib.selected === id ? ' is-sel' : ''}`} onClick={() => lib.pick(e)}>
              <span>⠿ {i + 1}</span><Col w={110}><Thumb entry={e}/></Col><b className="wf-grow">{entryTitle(e)}</b><Tag>{entryKind(e)}</Tag>
              {e.type === 'song' && <Pop label={`${e.song.order.join(' ')} ▾`} small right><Btn small wide>Full</Btn><Btn small wide>Short</Btn></Pop>}<Btn small>✕</Btn>
            </div>;
          })}</Col>
          <Box dashed center><Muted>Drop songs or media here to add them to the set</Muted></Box>
        </Col> : <Col grow scroll gap={8}>
          <Row center gap={6}><b className="wf-grow">{v.view}</b>{pools.includes(v.view) && <><Tag>Pool</Tag><Muted>Shown in the background picker</Muted></>}<Muted>{list.length} items</Muted></Row>
          <Grid cols={4} gap={12}>{list.map(e => <Tile key={entryId(e)} lib={lib} entry={e}/>)}</Grid>
        </Col>}
        {lib.current && <Details entry={lib.current} w={260}/>}
      </Row>
    </Box>
  </Screen>;
}
