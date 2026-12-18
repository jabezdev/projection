import { useState } from 'react';
import { newId } from '../../api/models';
import type { Look, OutputConfig } from '../../output/outputState';
import { changesFrom, withChanges } from '../../output/looks';
import { SlidePreview } from '../../song/SlidePreview';
import { configFields } from './output/configFields';

const SAMPLE = 'For God so loved the world, that he gave his only begotten Son';
const SAMPLE_RED: [number, number][] = [[0, SAMPLE.length]];
const SAMPLE_CAPTION = 'John 3:16 (KJV)';

export default function BibleLooks({ config, update }: { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void }) {
  const looks = config.bibleLooks ?? [];
  const [selected, setSelected] = useState(looks[0]?.id ?? '');
  const look = looks.find(l => l.id === selected);
  const save = (next: Look[]) => update({ bibleLooks: next });
  const change = (id: string, patch: Partial<Look>) => save(looks.map(l => l.id === id ? { ...l, ...patch } : l));
  function create(from?: Look) {
    const made: Look = { id: `bible-${newId()}`, name: from ? `${from.name} copy` : 'New look', changes: { ...(from?.changes ?? {}) } };
    save([...looks, made]);
    setSelected(made.id);
  }
  const merged = look ? withChanges(config, look.changes) : config;
  const fields = configFields(merged, patch => look && change(look.id, { changes: changesFrom({ ...merged, ...patch }, config) }));
  return <section className="bible-looks" aria-label="Bible looks">
    <h3>Looks for Bible passages</h3>
    <p className="field-hint">Each passage can pick one of these in the Bible window. A look only changes what it lists; everything else follows the base text style in Settings → Projection. Passages without one use the default look. Song looks are separate.</p>
    <div className="bible-looks-list">
      {looks.map(l => <button key={l.id} type="button" className="bible-look-choice" aria-pressed={l.id === selected} onClick={() => setSelected(l.id)}>
        <SlidePreview text={SAMPLE} caption={SAMPLE_CAPTION} verse={16} redLetter={SAMPLE_RED} background="" config={withChanges(config, l.changes)}/><span>{l.name}</span>
      </button>)}
      <button type="button" className="bible-looks-new" onClick={() => create()}>+ New look</button>
    </div>
    {look && <div className="bible-look-editor">
      <div className="bible-look-head">
        <label>Name<input aria-label="Look name" value={look.name} onChange={e => change(look.id, { name: e.target.value })}/></label>
        <button type="button" className="bible-look-action" onClick={() => create(look)}>Duplicate</button>
        <button type="button" className="bible-look-action" onClick={() => change(look.id, { changes: {} })}>Match Settings</button>
        <button type="button" className="bible-look-action" onClick={() => { save(looks.filter(l => l.id !== look.id)); setSelected(looks.find(l => l.id !== look.id)?.id ?? ''); }}>Delete</button>
      </div>
      <SlidePreview text={SAMPLE} caption={SAMPLE_CAPTION} verse={16} redLetter={SAMPLE_RED} background="" config={merged} className="bible-look-preview"/>
      <div className="settings-fields">
        <fieldset><legend>Scripture</legend>
          {fields.select('verseNumbers', 'Verse numbers', [['hidden', 'Hidden'], ['superscript', 'Superscript'], ['inline', 'Inline'], ['bracketed', 'Bracketed [16]']])}
          {fields.color('verseNumberColor', 'Verse number color')}
          {fields.toggle('redLetter', 'Red letter (words of Christ)')}
          {fields.color('redLetterColor', 'Red letter color')}
          {fields.select('referencePosition', 'Reference position', [['bottom', 'Bottom'], ['top', 'Top'], ['hidden', 'Hidden']])}
          {fields.toggle('showTranslationName', 'Show translation abbreviation')}
          {fields.range('versesPerSlide', 'Verses per slide', 1, 5, 1)}
        </fieldset>
        <fieldset><legend>Typography</legend>{fields.fontField('font', 'Font family')}{fields.range('size', 'Font size (% of screen width)', 1, 16, .1)}{fields.range('weight', 'Font weight', 100, 900, 100)}
          {fields.toggle('italic', 'Italic')}{fields.toggle('caps', 'All caps')}{fields.color('color', 'Text color')}{fields.range('lineHeight', 'Line height', .8, 2, .05)}</fieldset>
        <fieldset><legend>Placement</legend>{fields.select('vertical', 'Vertical position', [['top', 'Top'], ['center', 'Center'], ['bottom', 'Bottom']])}{fields.select('align', 'Text alignment', [['left', 'Left'], ['center', 'Center'], ['right', 'Right']])}{fields.range('marginX', 'Horizontal safe margin (%)', 0, 30)}{fields.range('marginY', 'Vertical safe margin (%)', 0, 30)}</fieldset>
        <fieldset><legend>Text box</legend>{fields.color('boxColor', 'Box fill')}{fields.range('boxOpacity', 'Box opacity (%)', 0, 100)}{fields.range('border', 'Border width', 0, 10)}{fields.color('borderColor', 'Border color')}</fieldset>
        <fieldset><legend>Effects</legend>{fields.toggle('textShadow', 'Text shadow')}{fields.range('shadowSize', 'Shadow blur', 0, 40)}{fields.toggle('textOutline', 'Outline')}{fields.range('outlineWidth', 'Outline width', 1, 24)}{fields.color('outlineColor', 'Outline color')}</fieldset>
      </div>
    </div>}
  </section>;
}
