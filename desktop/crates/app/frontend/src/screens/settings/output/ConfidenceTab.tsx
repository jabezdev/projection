import type { OutputConfig } from '../../../output/outputState';
import { configFields } from './configFields';
import StylePreview from './StylePreview';

type Props = { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void; onReset: () => void };

export default function ConfidenceTab({ config, update, onReset }: Props) {
  const { range, toggle, select, fontField } = configFields(config, update);
  return <div className="settings-body"><div className="settings-fields">
    <fieldset><legend>Lyrics</legend>{fontField('confidenceFont', 'Font family')}{range('confidenceSize', 'Text size (% of screen width)', 2, 8, .1)}{range('confidenceWeight', 'Weight', 300, 900, 100)}{range('confidenceLineHeight', 'Line height', 1, 2, .05)}{toggle('confidenceCaps', 'ALL CAPS')}{toggle('confidenceChords', 'Chords above lyrics')}{select('confidenceChordStyle', 'Chord style', [['letters', 'Letters in the service key'], ['shapes', 'Letters as capo shapes'], ['nashville', 'Nashville numbers']])}{toggle('confidenceNotes', 'Stage notes')}{toggle('confidencePrimaryOnly', 'Primary language only')}<small>Bolder, larger text reads better from the back of the room.</small></fieldset>
    <fieldset><legend>Scrolling</legend>{range('confidenceFocus', 'Current line position (% down the screen)', 15, 60, 5)}{toggle('confidenceTitles', 'Song titles between songs')}<small>Lower numbers keep more of the coming lines in view.</small></fieldset>
    <fieldset><legend>Top bar</legend>{toggle('confidenceClock', 'Clock')}{toggle('confidenceClock24h', '24-hour clock')}{toggle('confidenceTape', 'Song part tape')}<small>With both off, the lyrics use the whole screen.</small></fieldset>
    <fieldset><legend>Countdown</legend>{range('confidenceTimerWarn', 'Turn orange with this many minutes left', 0, 10, .5)}<small>The countdown turns red once time runs out. 0 turns the orange warning off.</small></fieldset>
    <fieldset><legend>Video</legend>{range('confidenceTransition', 'Video fade (ms)', 0, 1500, 50)}<small>Videos appear here when their Confidence option is on.</small></fieldset>
    </div><StylePreview target="confidence-style" onReset={onReset} note="The confidence screen has its own style; changes apply live."/></div>;
}
