import { useState, type ReactNode } from 'react';
import { Btn, Col, Grid, Img, Lines, Muted, Row, Segmented, Select, Slider, Tag, Toggle, tallyClass } from '../../kit';
import { service, type Item } from '../../data/service';
import type { Operator } from '../../data/operator';
import { partsOf } from '../schedule-column/shell';
import { LineBtn } from '../_slide-cards/frame';
import { lineTally } from '../slides-column/parts';
import { AirTag } from '../_slide-cards/frame';
import { initialSources, type Source } from '../slide-cards-r2-capture/sources';

const capture: Item = { id: 'inputs', title: 'Inputs', kind: 'capture', slides: [{ code: '', part: 'Inputs', text: 'Inputs' }] };
export const sections = service.sections.map(s => s.id === 's-message' ? { ...s, items: [...s.items, capture] } : s);

const slideGroups = [
  { name: 'Intro', slides: [0] },
  { name: 'Point 1', slides: [1, 2] },
  { name: 'Point 2', slides: [3] },
];

export function ItemBar({ item, live, sticky, right }: { item: Item; live: boolean; sticky?: boolean; right?: ReactNode }) {
  return <Row center gap={6} style={{
    padding: '7px 12px', borderBottom: '1px solid var(--ink)', background: 'var(--paper)',
    ...(sticky ? { position: 'sticky' as const, top: 0, zIndex: 2 } : {}),
  }}>
    <b className="wf-grow" style={{ fontSize: 15 }}>{item.title}</b>
    {live && <Tag round>● live</Tag>}
    {right}
  </Row>;
}

function SongBody({ op, item, partMode, stickyTop }: { op: Operator; item: Item; partMode: 'code' | 'name'; stickyTop: number }) {
  const parts = partsOf(item);
  const w = partMode === 'name' ? 84 : 44;
  return <Col gap={0}>
    {parts.map((p, pi) => {
      const range = Array.from({ length: p.count }, (_, k) => p.start + k);
      return <Row key={p.start} gap={0} style={{ borderTop: pi > 0 ? '1.5px solid var(--ink)' : undefined }}>
        <div style={{ width: w, flexShrink: 0, borderRight: '3px solid var(--ink)' }}>
          <b style={{ position: 'sticky', top: stickyTop, display: 'block', padding: '6px 8px', fontSize: 12 }}>
            {partMode === 'name' ? p.name : p.code}
          </b>
        </div>
        <Col grow gap={0}>
          {range.map(i => {
            const here = item.graphics?.filter(g => g.under === i) ?? [];
            return <Row key={i} gap={0}>
              <Col grow gap={0}><LineBtn codeWidth={0} tally={lineTally(op, item, i)} onClick={() => op.cue(item.id, i)}>{item.slides[i].text}</LineBtn></Col>
              <Col gap={2} w={122} style={{ padding: 4, borderLeft: '1px dashed var(--ink)' }}>
                {here.map(g => <Btn key={g.id} small wide on={op.graphic === g.id} onClick={() => op.toggleGraphic(g.id)}>✦ {g.label}</Btn>)}
              </Col>
            </Row>;
          })}
        </Col>
      </Row>;
    })}
  </Col>;
}

function TextCard({ op, item, sticky }: { op: Operator; item: Item; sticky?: boolean }) {
  const [view, setView] = useState('Lines');
  return <Col gap={0}>
    <ItemBar item={item} live={op.isOnAir(item.id)} sticky={sticky} right={<Segmented options={['Lines', 'Screens']} value={view} onChange={setView}/>}/>
    {view === 'Lines'
      ? item.slides.map((s, i) => <LineBtn key={i} code={i + 1} tally={lineTally(op, item, i)} onClick={() => op.cue(item.id, i)}>{s.text}</LineBtn>)
      : <Grid cols={3} gap={6} style={{ padding: 8 }}>{item.slides.map((s, i) =>
        <button key={i} className={`wf-btn${tallyClass(lineTally(op, item, i))}`} onClick={() => op.cue(item.id, i)}
          style={{ aspectRatio: '16 / 9', flexDirection: 'column', whiteSpace: 'pre-line', position: 'relative', fontSize: 11 }}>
          <span style={{ position: 'absolute', top: 2, left: 4, fontSize: 10 }}>{i + 1}</span>{s.text}
        </button>)}</Grid>}
  </Col>;
}

function BibleCard({ op, item, sticky }: { op: Operator; item: Item; sticky?: boolean }) {
  const [view, setView] = useState('Verses');
  return <Col gap={0}>
    <ItemBar item={item} live={op.isOnAir(item.id)} sticky={sticky} right={<Row center gap={4}><Tag>KJV</Tag><Tag>+ ABTAG</Tag><Segmented options={['Verses', 'Screens']} value={view} onChange={setView}/></Row>}/>
    {view === 'Verses'
      ? item.slides.map((s, i) => <button key={i} className={`wf-list-item${tallyClass(lineTally(op, item, i))}`}
        style={{ marginTop: 0, borderWidth: '0 0 1px 0', alignItems: 'flex-start' }} onClick={() => op.cue(item.id, i)}>
        <b style={{ width: 28, flexShrink: 0 }}>{s.code.replace(/^v/, '')}</b>
        <span className="wf-grow">{s.text}</span>
        <Col w={180} style={{ paddingLeft: 8, borderLeft: '1px dashed var(--ink)' }}><Lines n={2}/></Col>
      </button>)
      : <Grid cols={3} gap={6} style={{ padding: 8 }}>{item.slides.map((s, i) =>
        <button key={i} className={`wf-btn${tallyClass(lineTally(op, item, i))}`} onClick={() => op.cue(item.id, i)}
          style={{ aspectRatio: '16 / 9', flexDirection: 'column', justifyContent: 'space-between', whiteSpace: 'normal', fontSize: 10, padding: 6 }}>
          <span>{s.text}</span><b style={{ alignSelf: 'flex-end', fontSize: 9 }}>{item.title} ({s.code})</b>
        </button>)}</Grid>}
  </Col>;
}

function ImageCard({ op, item, sticky }: { op: Operator; item: Item; sticky?: boolean }) {
  const [fit, setFit] = useState('Fit');
  const [conf, setConf] = useState(false);
  return <Col gap={0}>
    <ItemBar item={item} live={op.isOnAir(item.id)} sticky={sticky}/>
    <Row gap={12} style={{ padding: '8px 12px' }}>
      <Img w={200} tally={lineTally(op, item, 0)} onClick={() => op.cue(item.id, 0)}/>
      <Col gap={5}>
        <Row center gap={6}><Muted>Fill</Muted><Segmented options={['Fit', 'Fill', 'Stretch']} value={fit} onChange={setFit}/></Row>
        <Toggle label="Also on confidence" on={conf} onChange={setConf}/>
        <Row center gap={6}><Muted>Then</Muted><Select options={['Stay up', 'Next item after 10 s', 'Next item after 30 s']}/></Row>
      </Col>
    </Row>
  </Col>;
}

function SlidesCard({ op, item, sticky, stickyTop }: { op: Operator; item: Item; sticky?: boolean; stickyTop: number }) {
  const [size, setSize] = useState('M');
  const cols = { S: 4, M: 3, L: 2 }[size] ?? 3;
  return <Col gap={0}>
    <ItemBar item={item} live={op.isOnAir(item.id)} sticky={sticky} right={<Row center gap={4}><Segmented options={['S', 'M', 'L']} value={size} onChange={setSize}/><Btn small>+ Section</Btn></Row>}/>
    {slideGroups.map((g, gi) => <Row key={g.name} gap={0} style={{ borderTop: gi > 0 ? '1.5px solid var(--ink)' : undefined }}>
      <div style={{ width: 84, flexShrink: 0, borderRight: '3px solid var(--ink)' }}>
        <Col gap={2} style={{ position: 'sticky', top: stickyTop, padding: '6px 8px' }}>
          <b style={{ fontSize: 12 }}>{g.name}</b><Muted>{g.slides.map(i => i + 1).join(', ')}</Muted>
        </Col>
      </div>
      <Grid cols={cols} gap={6} style={{ padding: 8, flex: 1 }}>
        {g.slides.map(i => <Img key={i} label={`${i + 1}. ${item.slides[i]?.text ?? ''}`} tally={lineTally(op, item, i)} onClick={() => op.cue(item.id, i)}/>)}
      </Grid>
    </Row>)}
  </Col>;
}

function CaptureCard({ item, sticky }: { item: Item; sticky?: boolean }) {
  const [sources, setSources] = useState<Source[]>(initialSources);
  const [live, setLive] = useState<number | null>(null);
  const [sel, setSel] = useState(1);
  const cur = sources[sel];
  const patch = (p: Partial<Source>) => setSources(list => list.map((s, i) => i === sel ? { ...s, ...p } : s));
  return <Col gap={0}>
    <ItemBar item={item} live={live !== null} sticky={sticky} right={<Row gap={4}><Btn small disabled={live === null} onClick={() => setLive(null)}>Take off</Btn><Btn small>+ Source</Btn></Row>}/>
    <Row gap={0}>
      <Grid cols={2} gap={6} style={{ padding: 8, flex: 1 }}>
        {sources.map((s, i) => <Btn key={s.id} wide on={live === i} onClick={() => setSel(i)}>
          <span style={{ display: 'flex', flexDirection: 'column', gap: 3, width: '100%' }}><Img label={s.signal ? 'live picture' : '⚠ no signal'}/>{sel === i ? `▸ ${s.name}` : s.name}</span>
        </Btn>)}
      </Grid>
      <Col gap={6} w={210} style={{ padding: 8, borderLeft: '1px solid var(--ink)' }}>
        <Row center gap={6}><b className="wf-grow">{cur.name}</b>{live === sel ? <AirTag live/> : <Btn small onClick={() => setLive(sel)}>Take live</Btn>}</Row>
        <Muted>{cur.signal ? '● Signal' : '⚠ No signal'}, {cur.detail}</Muted>
        <Row center gap={6}><Muted>Picture</Muted><Segmented options={['Fit', 'Fill']} value={cur.fit} onChange={fit => patch({ fit })}/></Row>
        <Toggle label="Projection" on={cur.proj} onChange={proj => patch({ proj })}/>
        <Toggle label="Confidence" on={cur.conf} onChange={conf => patch({ conf })}/>
      </Col>
    </Row>
  </Col>;
}

function VideoCard({ op, item }: { op: Operator; item: Item }) {
  const live = op.isOnAir(item.id);
  return <button className={`wf-list-item${tallyClass(lineTally(op, item, 0))}`} style={{ width: '100%', marginTop: 0, borderWidth: '0 0 1px 0', padding: '8px 12px' }} onClick={() => op.cue(item.id, 0)}>
    <Img w={110} label="▶"/>
    <Col grow gap={4}>
      <Row center gap={6}><b className="wf-grow">{item.title}</b>{live ? <b>0:04 / −0:06</b> : <Muted>0:08 of 0:12</Muted>}</Row>
      <div style={{ position: 'relative', height: 12, border: '1px solid var(--ink)' }}>
        <div style={{ position: 'absolute', left: '10%', right: '15%', top: 0, bottom: 0, borderLeft: '3px solid var(--ink)', borderRight: '3px solid var(--ink)', borderTop: '3px solid var(--ink)' }}/>
        {live && <div style={{ position: 'absolute', left: '42%', top: -3, bottom: -3, borderLeft: '2px solid var(--ink)' }}/>}
      </div>
      <Row gap={4}><Tag>From 0:02</Tag><Tag>To 0:10</Tag><Tag>On confidence</Tag></Row>
    </Col>
  </button>;
}

function AudioCard({ op, item }: { op: Operator; item: Item }) {
  const live = op.isOnAir(item.id);
  return <Row center gap={10} style={{ padding: '8px 12px', borderLeft: live ? '6px solid var(--ink)' : undefined }}>
    <b style={{ fontSize: 18 }}>♪</b>
    <Col grow gap={3}>
      <Row center gap={6}><b className="wf-grow">{item.title}</b><Tag>music layer</Tag><Tag>Loops</Tag></Row>
      <Row center gap={6}><Muted>{live ? '1:12' : '0:00'}</Muted><Slider grow value={live ? 32 : 0}/><Muted>3:42</Muted></Row>
    </Col>
    <Btn on={live} onClick={() => op.cue(item.id, 0)}>{live ? '❚❚' : '▶'}</Btn><Btn disabled={!live}>Fade</Btn><Btn disabled={!live}>■</Btn>
  </Row>;
}

export function ItemCard({ op, item, partMode = 'code', sticky = false }: {
  op: Operator; item: Item; partMode?: 'code' | 'name'; sticky?: boolean;
}) {
  const stickyTop = sticky ? 35 : 0;
  if (item.kind === 'song') return <Col gap={0}>
    <ItemBar item={item} live={op.isOnAir(item.id)} sticky={sticky}
      right={item.graphics?.length ? <Btn small on={op.graphic === `loose-${item.id}`} onClick={() => op.toggleGraphic(`loose-${item.id}`)}>✦ WELCOME</Btn> : undefined}/>
    <SongBody op={op} item={item} partMode={partMode} stickyTop={stickyTop}/>
  </Col>;
  if (item.kind === 'text') return <TextCard op={op} item={item} sticky={sticky}/>;
  if (item.kind === 'bible') return <BibleCard op={op} item={item} sticky={sticky}/>;
  if (item.kind === 'image') return <ImageCard op={op} item={item} sticky={sticky}/>;
  if (item.kind === 'slides') return <SlidesCard op={op} item={item} sticky={sticky} stickyTop={stickyTop}/>;
  if (item.kind === 'capture') return <CaptureCard item={item} sticky={sticky}/>;
  if (item.kind === 'video') return <VideoCard op={op} item={item}/>;
  return <AudioCard op={op} item={item}/>;
}
