import { useEffect, useState } from 'react';
import Frame from './Frame';
import type { Topic, Variant } from './registry';
import type { PicksApi } from './usePicks';

function PickButton({ topic, variant, picks }: { topic: Topic; variant: Variant; picks: PicksApi }) {
  const picked = picks.picks[topic.id]?.pick === variant.id;
  return <button className={`g-pick${picked ? ' is-picked' : ''}`} onClick={() => picks.togglePick(topic.id, variant.id)}>{picked ? '★ Picked' : '☆ Pick this'}</button>;
}

function NoteBox({ value, placeholder, onSave }: { value: string; placeholder: string; onSave: (text: string) => void }) {
  const [text, setText] = useState(value);
  useEffect(() => setText(value), [value]);
  return <textarea className="g-note" placeholder={placeholder} value={text} onChange={e => setText(e.target.value)} onBlur={() => text !== value && onSave(text)}/>;
}

const ratio = (topic: Topic) => `${topic.size[0]} / ${topic.size[1]}`;

export function GridView({ topic, picks, onOpen }: { topic: Topic; picks: PicksApi; onOpen: (id: string) => void }) {
  const state = picks.picks[topic.id] ?? {};
  return <div className="g-scroll">
    <NoteBox value={state.feedback ?? ''} placeholder="Feedback for the next round (what to keep, mix or drop across all variants)…" onSave={text => picks.setFeedback(topic.id, text)}/>
    <div className="g-grid">
      {topic.variants.map((v, i) => <article key={v.id} className={`g-card${state.pick === v.id ? ' is-picked' : ''}`}>
        <div className="g-card-frame" style={{ aspectRatio: ratio(topic) }}><Frame size={topic.size}><v.Component/></Frame></div>
        <div className="g-card-foot">
          <button className="g-title" onClick={() => onOpen(v.id)}><b>{i}, {v.title}</b><small>{v.idea}</small></button>
          <PickButton topic={topic} variant={v} picks={picks}/>
        </div>
        {state.notes?.[v.id] && <p className="g-card-note">“{state.notes[v.id]}”</p>}
      </article>)}
    </div>
  </div>;
}

export function FocusView({ topic, variant, picks, onAlone }: { topic: Topic; variant: Variant; picks: PicksApi; onAlone: () => void }) {
  return <div className="g-focus">
    <div className="g-focus-frame"><Frame size={topic.size}><variant.Component/></Frame></div>
    <aside className="g-focus-side">
      <b>{topic.variants.indexOf(variant)}, {variant.title}</b>
      <p>{variant.idea}</p>
      <PickButton topic={topic} variant={variant} picks={picks}/>
      <NoteBox key={variant.id} value={picks.picks[topic.id]?.notes?.[variant.id] ?? ''} placeholder="Notes on this variant…" onSave={text => picks.setNote(topic.id, variant.id, text)}/>
      <button onClick={onAlone}>Open alone (O)</button>
      <small>{variant.id}.tsx</small>
    </aside>
  </div>;
}

export function CompareView({ topic, left, right, picks, onChange }: { topic: Topic; left: string; right: string; picks: PicksApi; onChange: (left: string, right: string) => void }) {
  const side = (id: string, change: (id: string) => void) => {
    const variant = topic.variants.find(v => v.id === id);
    return <div className="g-compare-side">
      <div className="g-compare-bar">
        <select value={id} onChange={e => change(e.target.value)}>{topic.variants.map(v => <option key={v.id} value={v.id}>{v.title}</option>)}</select>
        {variant && <PickButton topic={topic} variant={variant} picks={picks}/>}
      </div>
      {variant && <><div className="g-compare-frame"><Frame size={topic.size}><variant.Component/></Frame></div><p>{variant.idea}</p></>}
    </div>;
  };
  return <div className="g-compare">{side(left, id => onChange(id, right))}{side(right, id => onChange(left, id))}</div>;
}
