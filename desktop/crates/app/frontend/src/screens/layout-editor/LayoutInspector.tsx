import { useState } from 'react';
import type { LayoutKind, LookChanges } from '../../api/layout';
import { Row, Section, Text } from '../motion-editor/inspector/Fields';
import { duplicateFields } from '../../layout/ops';
import { TextStyle, type StyleSource } from './StyleFields';
import type { LayoutEditorState } from './useLayoutEditor';

const KIND_TEXT: Record<LayoutKind, string> = { slide: 'Slide', lower_third: 'Lower third', stage: 'Stage screen' };

function Variables({ ed }: { ed: LayoutEditorState }) {
  const variables = ed.layout.variables ?? {};
  const set = (next: Record<string, string>) => ed.set({ ...ed.layout, variables: next });
  return <>
    {Object.entries(variables).map(([key, value]) => <Row key={key} label={`{${key}}`}><Text value={value} onChange={v => set({ ...variables, [key]: v })}/><button className="insp-x" title="Remove variable" onClick={() => { const rest = { ...variables }; delete rest[key]; set(rest); }}>×</button></Row>)}
    <button className="insp-add le-add" onClick={() => { let n = 1; while (`name${n}` in variables) n++; set({ ...variables, [`name${n}`]: 'value' }); }}>+ Variable</button>
  </>;
}

export default function LayoutInspector({ ed, steps }: { ed: LayoutEditorState; steps: number }) {
  const [slide, setSlide] = useState<number | null>(null);
  const layout = ed.layout;
  const target = (): LookChanges => slide === null ? layout.style ?? {} : layout.slideStyles?.[String(slide)] ?? {};
  const source: StyleSource = {
    value: key => target()[key],
    inherited: key => slide === null ? undefined : layout.style?.[key],
    set(key, value) {
      const next = { ...target() };
      if (value === null) delete next[key]; else next[key] = value;
      if (slide === null) ed.set({ ...layout, style: next });
      else ed.set({ ...layout, slideStyles: { ...layout.slideStyles, [String(slide)]: next } });
    },
  };
  const clashes = duplicateFields(layout);
  return <div className="inspector">
    <Section title={KIND_TEXT[layout.kind]}>
      <p className="le-note">Select a box to edit it. These settings apply to every text box that does not set its own.</p>
      {clashes.length > 0 && <p className="le-warn" role="alert">Two boxes share the field “{clashes[0]}”. They will show the same text.</p>}
      {steps > 1 && <Row label="Applies to"><select className="insp-pick" value={slide ?? ''} onChange={e => setSlide(e.target.value === '' ? null : Number(e.target.value))}>
        <option value="">All slides</option>{Array.from({ length: steps }, (_, i) => <option key={i} value={i}>Slide {i + 1} only</option>)}</select></Row>}
      <TextStyle s={source}/>
    </Section>
    <Section title="Variables"><p className="le-note">Use a variable in any text as {'{name}'}. Songs and services fill in the rest automatically.</p><Variables ed={ed}/></Section>
  </div>;
}
