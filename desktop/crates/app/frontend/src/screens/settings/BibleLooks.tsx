import { useState } from 'react';
import { newId } from '../../api/models';
import type { Look, OutputConfig } from '../../output/outputState';
import { changesFrom, withChanges } from '../../output/looks';
import { SlidePreview } from '../../song/SlidePreview';
import { configFields } from './output/configFields';
import { t } from '../../i18n';

const SAMPLE = 'For God so loved the world, that he gave his only begotten Son';

export default function BibleLooks({ config, update }: { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void }) {
  const looks = config.bibleLooks ?? [];
  const [selected, setSelected] = useState(looks[0]?.id ?? '');
  const look = looks.find(l => l.id === selected);
  const save = (next: Look[]) => update({ bibleLooks: next });
  const change = (id: string, patch: Partial<Look>) => save(looks.map(l => l.id === id ? { ...l, ...patch } : l));
  function create(from?: Look) {
    const made: Look = { id: `bible-${newId()}`, name: from ? `${from.name} copy` : t("New look"), changes: { ...(from?.changes ?? {}) } };
    save([...looks, made]);
    setSelected(made.id);
  }
  const merged = look ? withChanges(config, look.changes) : config;
  const fields = configFields(merged, patch => look && change(look.id, { changes: changesFrom({ ...merged, ...patch }, config) }));
  return <section className="bible-looks" aria-label={t("Bible looks")}>
    <h3>{t("Looks for Bible passages")}</h3>
    <p className="field-hint">{t("Each passage can pick one of these in the Bible window. A look only changes what it lists; everything else follows the base text style in Settings → Projection. Passages without one use the default look. Song looks are separate.")}</p>
    <div className="bible-looks-list">
      {looks.map(l => <button key={l.id} type="button" className="bible-look-choice" aria-pressed={l.id === selected} onClick={() => setSelected(l.id)}>
        <SlidePreview text={SAMPLE} background="" config={withChanges(config, l.changes)}/><span>{l.name}</span>
      </button>)}
      <button type="button" className="bible-looks-new" onClick={() => create()}>{t("+ New look")}</button>
    </div>
    {look && <div className="bible-look-editor">
      <div className="bible-look-head">
        <label>{t("Name")}<input aria-label={t("Look name")} value={look.name} onChange={e => change(look.id, { name: e.target.value })}/></label>
        <button type="button" className="bible-look-action" onClick={() => create(look)}>{t("Duplicate")}</button>
        <button type="button" className="bible-look-action" onClick={() => change(look.id, { changes: {} })}>{t("Match Settings")}</button>
        <button type="button" className="bible-look-action" onClick={() => { save(looks.filter(l => l.id !== look.id)); setSelected(looks.find(l => l.id !== look.id)?.id ?? ''); }}>{t("Delete")}</button>
      </div>
      <SlidePreview text={SAMPLE} background="" config={merged} className="bible-look-preview"/>
      <div className="settings-fields">
        <fieldset><legend>{t("Typography")}</legend>{fields.fontField('font', t("Font family"))}{fields.range('size', t("Font size (% of screen width)"), 1, 16, .1)}{fields.range('weight', t("Font weight"), 100, 900, 100)}
          {fields.toggle('italic', t("Italic"))}{fields.toggle('caps', t("All caps"))}{fields.color('color', t("Text color"))}{fields.range('lineHeight', t("Line height"), .8, 2, .05)}</fieldset>
        <fieldset><legend>{t("Placement")}</legend>{fields.select('vertical', t("Vertical position"), [['top', t("Top")], ['center', t("Center")], ['bottom', t("Bottom")]])}{fields.select('align', t("Text alignment"), [['left', t("Left")], ['center', t("Center")], ['right', t("Right")]])}{fields.range('marginX', t("Horizontal safe margin (%)"), 0, 30)}{fields.range('marginY', t("Vertical safe margin (%)"), 0, 30)}</fieldset>
        <fieldset><legend>{t("Text box")}</legend>{fields.color('boxColor', t("Box fill"))}{fields.range('boxOpacity', t("Box opacity (%)"), 0, 100)}{fields.range('border', t("Border width"), 0, 10)}{fields.color('borderColor', t("Border color"))}</fieldset>
        <fieldset><legend>{t("Effects")}</legend>{fields.toggle('textShadow', t("Text shadow"))}{fields.range('shadowSize', t("Shadow blur"), 0, 40)}{fields.toggle('textOutline', t("Outline"))}{fields.range('outlineWidth', t("Outline width"), 1, 24)}{fields.color('outlineColor', t("Outline color"))}</fieldset>
      </div>
    </div>}
  </section>;
}
