import type { ReactNode } from 'react';
import { splitSlides } from '../../../song/song';
import { ItemLayout } from '../ItemLayout';
import type { ContentChange, ContentOf } from './types';

type Props = { content: ContentOf<'text'>; title: ReactNode; notes: ReactNode; onContent: ContentChange; onDesign?: () => void };

export default function TextItemEditor({ content, title, notes, onContent, onDesign }: Props) {
  return <ItemLayout preview={<div className="thumb"><span className="thumb-tile"><small>Text</small></span></div>} kindLabel="Text" title={title}>
    <label className="item-field">Slides <small>A blank line starts a new slide</small><textarea className="item-editor-text" aria-label="Text slides" rows={8} defaultValue={content.steps.join('\n\n')} onChange={e => { const steps = splitSlides(e.target.value); onContent(c => c.kind === 'text' ? { ...c, steps } : c); }}/></label>
    {onDesign && <div className="item-field">Design <small>{content.layout ? 'This slide has its own layout. The text above fills its main text box.' : 'Place text, pictures and QR codes freely instead of the standard lyric style.'}</small>
      <span className="le-inline"><button onClick={onDesign}>{content.layout ? 'Edit design' : 'Design this slide…'}</button>
        {content.layout && <button onClick={() => onContent(c => c.kind === 'text' ? { ...c, layout: undefined } : c)}>Use the standard look</button>}</span></div>}
    {notes}
  </ItemLayout>;
}
