import type { OutputConfig } from '../../../output/outputState';
import { configFields } from '../output/configFields';
import StylePreview from '../output/StylePreview';

type Props = { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void; onReset: () => void };

export default function CopyrightTab({ config, update, onReset }: Props) {
  const { range, toggle, select } = configFields(config, update);
  const off = config.creditShow === 'off';
  return <div className="settings-body"><div className="settings-fields">
    <fieldset><legend>Copyright line</legend>
      {select('creditShow', 'Show it on', [['first', 'The first slide of a song'], ['last', 'The last slide of a song'], ['all', 'Every slide of a song'], ['off', 'Never']])}
      <small>It comes from each song's Credits (authors, copyright, CCLI number). Songs without any credits show nothing.</small>
    </fieldset>
    <fieldset><legend>Church license</legend>
      <label>CCLI license number<input aria-label="CCLI license number" inputMode="numeric" value={config.churchLicense} onChange={e => update({ churchLicense: e.target.value })}/></label>
      <small>Shown after a song's CCLI number, only on songs that have one.</small>
    </fieldset>
    <fieldset disabled={off}><legend>What it says</legend>
      {toggle('creditTitle', 'Song title')}{toggle('creditAuthors', 'Authors')}{toggle('creditCcli', 'CCLI song number')}{toggle('creditLicense', 'CCLI license number')}
      <small>The copyright text itself always shows.</small>
    </fieldset>
    <fieldset disabled={off}><legend>Look</legend>
      <label>Position<select aria-label="Position" value={config.creditTop ? 'top' : 'bottom'} onChange={e => update({ creditTop: e.target.value === 'top' })}><option value="bottom">Bottom of the screen</option><option value="top">Top of the screen</option></select></label>
      {range('creditSize', 'Text size (% of screen width)', 1, 4, .1)}{range('creditOpacity', 'Opacity (%)', 20, 100, 5)}
      <small>It uses the lyrics font, color and alignment. Raise the lyrics' bottom safe margin if the two come close.</small>
    </fieldset>
    </div><StylePreview target="style" onReset={onReset} note="The preview shows a sample song's line; changes apply live and are saved automatically."/></div>;
}
