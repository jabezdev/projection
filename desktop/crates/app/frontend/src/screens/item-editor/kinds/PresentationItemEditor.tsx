import type { ReactNode } from 'react';
import { Icon } from '../../../ui/Icons';
import { Background } from '../../../song/SlidePreview';
import { ItemLayout } from '../ItemLayout';
import SlideGrid from './SlideGrid';
import type { ContentChange, ContentOf } from './types';
import { t } from '../../../i18n';

type Props = { content: ContentOf<'presentation'>; title: ReactNode; notes: ReactNode; onContent: ContentChange; onEditSlides?: () => void };

export default function PresentationItemEditor({ content, title, notes, onContent, onEditSlides }: Props) {
  const paths = content.slides;
  const setPaths = (next: string[]) => onContent(c => c.kind === 'presentation' ? { ...c, slides: next } : c);
  return <ItemLayout preview={<div className="thumb"><Background path={paths[0] || ''} fit="contain"/></div>} kindLabel={`${paths.length} slides`} title={title}>
    <div className="item-field">{t("Slides")} <small>{t("Drag to reorder")}</small>
      {paths.length ? <SlideGrid paths={paths} onChange={setPaths}/> : <p className="field-hint">{t("No slides yet.")}</p>}
    </div>
    {onEditSlides && <div><button onClick={onEditSlides}><Icon name="plus"/>{t("Add slides from a PDF or images…")}</button></div>}
    {notes}
  </ItemLayout>;
}
