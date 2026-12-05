import { Btn, Col, Muted, Row, Tag } from '../../kit';
import { useSheet } from '../song-editor-r2/shell';
import { Editor } from '../_song-editor-r4/shell';
import { CueCanvas, CueProps, CueRow, Marker, useCues, type Unit } from '../_song-editor-r5/cues';

export const title = 'Prompt book';
export const idea = 'Bold: the timeline turns sideways into a script, like a theatre prompt book. Every sung line runs top to bottom with section and slide breaks, and cues sit in the margin beside the section header, the slide break or the exact line they belong to. Click a margin slot to place the selected cue there.';

export default function Variant() {
  const s = useSheet();
  const cx = useCues(s);
  const loose = cx.order.filter(c => !c.place);
  const slot = (unit: Unit, i: number, line = 0) => {
    const here = cx.list.flatMap(c => cx.spots(c).filter(at => at === i && c.place?.unit === unit && (unit !== 'line' || c.place.line === line)).map(at => <Marker key={c.id + at} cx={cx} c={c} ghost={at !== c.place?.at}/>));
    return <div onClick={() => cx.c && !cx.c.place && cx.place({ unit, at: i, line, every: false })} className="wf-row" style={{ width: 230, gap: 2, minHeight: 16, borderLeft: '1px dashed #bbb', paddingLeft: 4, cursor: 'pointer' }}>{here}</div>;
  };
  return <Editor s={s} page={2}>
    <Row grow gap={12}>
      <Col w={250} gap={4} scroll>
        <Row center><b className="wf-grow">Cues</b><Btn small onClick={cx.add}>+ Cue</Btn></Row>
        {cx.order.map((c, i) => <CueRow key={c.id} cx={cx} c={c} n={i + 1}/>)}
        {loose.length > 0 && <Muted>{loose.length} loose: select one, then click a margin slot.</Muted>}
      </Col>
      <Col grow scroll gap={0} style={{ border: '1.5px solid #111', padding: 6 }}>
        <Row gap={6}><b className="wf-grow wf-muted">SONG, IN SUNG ORDER</b><b className="wf-muted" style={{ width: 230 }}>CUES</b></Row>
        {s.strip.map((x, i) => <Col key={i} gap={0}>
          {x.slide === 0 && <Row center gap={6} style={{ borderTop: '2px solid #111', marginTop: 4, paddingTop: 2 }}><Tag>{x.code}</Tag><b className="wf-grow">section</b>{slot('section', i)}</Row>}
          <Row center gap={6} style={{ borderTop: '1px dashed #ccc' }}><Muted>slide {x.code},{x.slide + 1}</Muted><span className="wf-grow"/>{slot('slide', i)}</Row>
          {x.text.split('\n').map((t, l) => <Row key={l} center gap={6} style={{ cursor: 'pointer', fontWeight: cx.at === i ? 700 : 400 }}>
            <span className="wf-grow" onClick={() => cx.go(i)}>{t}</span>{slot('line', i, l)}
          </Row>)}
        </Col>)}
      </Col>
      <Col w={330} gap={8} scroll>
        <CueCanvas s={s} cx={cx} w={330} scale={0.14}/>
        <CueProps s={s} cx={cx}/>
      </Col>
    </Row>
  </Editor>;
}
