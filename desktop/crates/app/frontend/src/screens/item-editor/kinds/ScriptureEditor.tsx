import { useState } from 'react';
import type { ItemContent, ServiceItem } from '../../../api/models';
import { useBibles, usePassage, writePreference } from '../../../api/bible';
import { PassagePreview, TranslationPicker } from '../../../modals/bible/ScriptureFields';
import { Icon } from '../../../ui/Icons';
import { useOutputConfig } from '../../../output/preview';
import { t } from '../../../i18n';

type Scripture = Extract<ItemContent, { kind: 'scripture' }>;

export default function ScriptureEditor({ item, content, onContent, onTitle }: {
  item: ServiceItem; content: Scripture; onContent: (next: Scripture, delay?: number) => void; onTitle: (title: string) => void;
}) {
  const bibles = useBibles();
  const looks = useOutputConfig().bibleLooks ?? [];
  const [reference, setReference] = useState(content.reference);
  const passage = usePassage(reference, content.translation, content.parallel ?? '');
  const choose = (translation: string, parallel: string) => {
    writePreference({ translation, parallel });
    onContent({ ...content, translation, parallel: parallel || undefined }, 0);
  };
  return <div className="item-layout">
    <div className="item-layout-top">
      <div className="item-preview"><div className="thumb"><span className="thumb-tile"><Icon name="bible"/><small>{t("Bible")}</small></span></div></div>
      <div className="item-layout-head">
        <label className="item-field item-title">{t("Title")}<input aria-label={t("Item title")} placeholder={passage?.title ?? t("Shown title")} value={item.title || ''} onChange={e => onTitle(e.target.value)}/></label>
      </div>
    </div>
    <label className="item-field">{t("Reference")} <small>{t("Like John 3:16-18, Ps 23 or Juan 3:16; Rom 5:8")}</small>
      <input aria-label={t("Bible reference")} value={reference} placeholder={t("John 3:16")} onChange={e => { setReference(e.target.value); onContent({ ...content, reference: e.target.value }); }}/>
    </label>
    <TranslationPicker bibles={bibles} translation={content.translation} parallel={content.parallel ?? ''} onTranslation={id => choose(id, content.parallel === id ? '' : content.parallel ?? '')} onParallel={id => choose(content.translation, id)}/>
    <label className="item-field">{t("Look")}<select aria-label={t("Look")} value={content.look ?? ''} onChange={e => onContent({ ...content, look: e.target.value || undefined }, 0)}>
      <option value="">{t("Default look")}</option>
      {content.look && !looks.some(l => l.id === content.look) && <option value={content.look}>{t("Missing look (uses the default look)")}</option>}
      {looks.map(l => <option key={l.id} value={l.id}>{l.name}</option>)}
    </select></label>
    <p className="field-hint">{t("One verse per slide. Long verses get smaller, then continue on another slide. Imported Bibles stay on this computer; another computer without one shows the first bundled Bible instead.")}</p>
    <PassagePreview passage={passage} empty={t("Type a reference to see the verses.")}/>
  </div>;
}
