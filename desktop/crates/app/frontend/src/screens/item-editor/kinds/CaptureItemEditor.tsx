import type { ReactNode } from 'react';
import { Icon } from '../../../ui/Icons';
import { defaultCaptureOptions } from '../../../api/models';
import { ItemLayout } from '../ItemLayout';
import { CaptureSettings } from './CaptureSettings';
import type { Change, ContentChange, ContentOf } from './types';
import { t } from '../../../i18n';

type Props = { content: ContentOf<'capture'>; title: ReactNode; notes: ReactNode; onChange: (change: Change) => void; onContent: ContentChange };

export default function CaptureItemEditor({ content, title, notes, onChange, onContent }: Props) {
  const source = content.source;
  return <ItemLayout preview={<div className="thumb"><span className="thumb-tile"><Icon name="capture"/><small>{source?.name ?? t("Choose a source")}</small></span></div>} kindLabel="Screen capture" title={title}>
    {!source && <p className="field-hint">{t("This capture was set up on another computer. Choose what to capture here.")}</p>}
    <div className="settings-fields item-capture"><CaptureSettings source={source ?? null} options={{ ...defaultCaptureOptions, ...content.options }}
      onSource={next => onChange(i => i.content.kind === 'capture' ? { ...i, title: !i.title || i.title === i.content.source?.name ? next.name : i.title, content: { ...i.content, source: next, inputs: i.content.inputs?.map((input, n) => n === 0 ? { ...input, source: next } : input) } } : i)}
      onOptions={options => onContent(c => c.kind === 'capture' ? { ...c, options, inputs: c.inputs?.map((input, n) => n === 0 ? { ...input, options } : input) } : c)}/></div>
    {notes}
  </ItemLayout>;
}
