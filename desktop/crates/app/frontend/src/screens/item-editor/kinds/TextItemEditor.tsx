import type { ReactNode } from 'react';
import { splitSlides } from '../../../song/song';
import { ItemLayout } from '../ItemLayout';
import type { ContentChange, ContentOf } from './types';

type Props = { content: ContentOf<'text'>; title: ReactNode; notes: ReactNode; onContent: ContentChange };

export default function TextItemEditor({ content, title, notes, onContent }: Props) {
  return <ItemLayout preview={<div className="thumb"><span className="thumb-tile"><small>Text</small></span></div>} kindLabel="Text" title={title}>
    <label className="item-field">Slides <small>A blank line starts a new slide</small><textarea className="item-editor-text" aria-label="Text slides" rows={8} defaultValue={content.steps.join('\n\n')} onChange={e => { const steps = splitSlides(e.target.value); onContent(c => c.kind === 'text' ? { ...c, steps } : c); }}/></label>
    {notes}
  </ItemLayout>;
}
