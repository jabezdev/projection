import { useState, type ReactNode } from 'react';
import { Box, Col, Muted, Note, Row, Screen, tallyClass, type Tally } from '../../kit';

export function Frame({ children, note, before = 'Previous item', after = 'Next item' }: { children: ReactNode; note?: ReactNode; before?: string; after?: string }) {
  return <Screen>
    <Box grow style={{ padding: 0, gap: 0 }}>
      <Row center style={{ padding: '6px 10px', borderBottom: 'var(--line)' }}><b className="wf-grow">SLIDES</b><Muted>one item, as it sits in the stream</Muted></Row>
      <Col grow scroll gap={0}>
        <Ghost label={`… ${before}`}/>
        {children}
        <Ghost label={`${after} …`}/>
      </Col>
      {note && <div style={{ padding: 8 }}><Note>{note}</Note></div>}
    </Box>
  </Screen>;
}

const Ghost = ({ label }: { label: string }) => <div style={{ padding: '10px 12px', border: '1px dashed var(--faint)' }}><Muted>{label}</Muted></div>;

export function Title({ children, right }: { children: ReactNode; right?: ReactNode }) {
  return <Row center gap={6} style={{ padding: '8px 12px', borderBottom: '1px solid var(--ink)' }}>
    <b className="wf-grow" style={{ fontSize: 15 }}>{children}</b>{right}
  </Row>;
}

export function LineBtn({ code, tally, children, onClick, codeWidth = 32 }: { code?: ReactNode; tally?: Tally; children: ReactNode; onClick?: () => void; codeWidth?: number }) {
  return <button className={`wf-list-item${tallyClass(tally)}`} style={{ width: '100%', alignItems: 'flex-start', marginTop: 0, borderWidth: '0 0 1px 0', padding: '6px 8px' }} onClick={onClick}>
    <span style={{ width: codeWidth, flexShrink: 0, fontSize: 11, paddingTop: 2 }}>{code}</span>
    <span className="wf-grow" style={{ whiteSpace: 'pre-line' }}>{children}</span>
  </button>;
}

export const PartLabel = ({ children, right }: { children: ReactNode; right?: ReactNode }) =>
  <div className="wf-box-title" style={{ padding: '4px 8px', borderLeft: '4px solid var(--ink)', borderBottom: '1px solid var(--ink)' }}><span className="wf-grow">{children}</span>{right}</div>;

export function useLive(start: number | null = 0) {
  const [at, setAt] = useState<number | null>(start);
  const tally = (i: number): Tally => at === i ? 'air' : at !== null && at + 1 === i ? 'next' : null;
  return { at, cue: (i: number) => setAt(i), tally };
}

export function Pair({ render }: { render: (live: boolean, toggle: () => void) => ReactNode }) {
  const [a, setA] = useState(false);
  const [b, setB] = useState(true);
  return <>
    <State label="Waiting">{render(a, () => setA(!a))}</State>
    <State label="On air">{render(b, () => setB(!b))}</State>
  </>;
}

const State = ({ label, children }: { label: string; children: ReactNode }) =>
  <Col gap={0}><div style={{ padding: '6px 12px 0' }}><Muted>State: {label}</Muted></div>{children}</Col>;

export const AirTag = ({ live }: { live: boolean }) => live ? <b className="is-air" style={{ padding: '0 6px', fontSize: 11 }}>● ON AIR</b> : null;

export const Keep = ({ w, children }: { w: number; children: ReactNode }) => <div style={{ width: w, flexShrink: 0 }}>{children}</div>;
