import type { OutputConfig } from '../../../output/outputState';
import { configFields } from './configFields';
import StylePreview from './StylePreview';

type Props = { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void; onReset: () => void };

export default function ConfidenceTab({ config, update, onReset }: Props) {
  const { range, toggle, fontField } = configFields(config, update);
  return <div className="settings-body"><div className="settings-fields">
    <fieldset><legend>Lyrics</legend>{fontField('confidenceFont', 'Font family')}{range('confidenceSize', 'Text size (% of screen width)', 2, 8, .1)}{range('confidenceLineHeight', 'Line height', 1, 2, .05)}{toggle('confidenceCaps', 'ALL CAPS')}</fieldset>
    <fieldset><legend>Top bar</legend>{toggle('confidenceClock', 'Clock')}{toggle('confidenceTape', 'Song part tape')}<small>With both off, the lyrics use the whole screen.</small></fieldset>
    <fieldset><legend>Video</legend>{range('confidenceTransition', 'Video fade (ms)', 0, 1500, 50)}<small>Videos appear here when their Confidence option is on.</small></fieldset>
    </div><StylePreview target="confidence-style" onReset={onReset} note="The confidence screen has its own style; changes apply live."/></div>;
}
