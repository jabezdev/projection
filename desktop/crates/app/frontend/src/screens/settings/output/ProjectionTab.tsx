import { useState } from 'react';
import type { OutputConfig } from '../../../output/outputState';
import { textIns, transitionKinds, usesDirection } from '../../../output/transitions';
import LookCard from '../../looks/LookCard';
import LookEditor from '../../looks/LookEditor';
import { looksApi } from '../../looks/useLooks';
import { configFields } from './configFields';
import FontUploads from './FontUploads';
import StylePreview from './StylePreview';

type Props = { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void; onReset: () => void };

const SAMPLE = 'Your love never fails\nYour mercy remains';

export default function ProjectionTab({ config, update, onReset }: Props) {
  const looks = looksApi(config, async next => update(next));
  const [editing, setEditing] = useState<string | null | undefined>(undefined);
  const { range, color, toggle, select, fontField } = configFields(config, update);
  return <div className="settings-body"><div className="settings-fields">
    <fieldset className="settings-looks"><legend>Default look</legend>
      <small>Songs and text slides use this look unless a song picks its own on the song editor’s Look page.</small>
      <div className="settings-look-grid">{looks.looks.map(look => <LookCard key={look.id} look={look} config={config} text={SAMPLE} selected={config.defaultLook === look.id} isDefault={config.defaultLook === look.id} onPick={() => void looks.makeDefault(look.id)} onEdit={() => setEditing(look.id)}/>)}</div>
      <button onClick={() => setEditing(null)}>+ New look</button>
    </fieldset>
    <details className="settings-base-style"><summary>Base text style (every look starts from this)</summary>
    <fieldset><legend>Typography</legend>{fontField('font', 'Font family')}
      {range('size', 'Font size (% of screen width)', 1, 16, .1)}{range('weight', 'Font weight', 100, 900, 100)}
      <div className="setting-toggles"><button aria-pressed={config.weight >= 700} onClick={() => update({ weight: config.weight >= 700 ? 400 : 700 })}><b>Bold</b></button><button aria-pressed={config.italic} onClick={() => update({ italic: !config.italic })}><i>Italic</i></button><button aria-pressed={config.caps} onClick={() => update({ caps: !config.caps })}>ALL CAPS</button></div>
      {color('color', 'Text color')}{toggle('textGradient', 'Fade to a second color')}<fieldset className="setting-group" disabled={!config.textGradient}>{color('gradientColor', 'Bottom color')}</fieldset>{range('lineHeight', 'Line height', .8, 2, .05)}{range('letterSpacing', 'Letter spacing', -2, 15, .5)}
    </fieldset>
    <FontUploads/>
    <fieldset><legend>Placement</legend>{select('vertical', 'Vertical position', [['top', 'Top'], ['center', 'Center'], ['bottom', 'Bottom']])}{select('align', 'Text alignment', [['left', 'Left'], ['center', 'Center'], ['right', 'Right']])}{range('marginX', 'Horizontal safe margin (%)', 0, 30)}{range('marginY', 'Vertical safe margin (%)', 0, 30)}</fieldset>
    <fieldset><legend>Text box</legend>{range('border', 'Border width', 0, 10)}{color('borderColor', 'Border color')}{color('boxColor', 'Box fill')}{range('boxOpacity', 'Box opacity (%)', 0, 100)}</fieldset>
    <fieldset><legend>Text band</legend>{select('bandMode', 'Band behind lines', [['off', 'Off'], ['line', 'Fit each line'], ['widest', 'Widest line'], ['full', 'Full width']])}
      <fieldset className="setting-group" disabled={config.bandMode === 'off'}>{color('bandColor', 'Band color')}{range('bandOpacity', 'Band opacity (%)', 0, 100)}{range('bandPadding', 'Band padding (% of size)', 0, 100)}</fieldset>
      <small>A band behind each line keeps words readable over busy backgrounds. It is drawn in the same place on the projection and in every preview.</small></fieldset>
    <fieldset><legend>Transition</legend>{select('transitionKind', 'Style', transitionKinds)}
      {config.transitionKind !== 'cut' && <>{range('transition', 'Duration (ms)', 0, 1500, 50)}{select('transitionEasing', 'Easing', [['linear', 'Linear'], ['ease', 'Ease'], ['ease_in', 'Ease in'], ['ease_out', 'Ease out'], ['ease_in_out', 'Ease in and out']])}</>}
      {usesDirection(config.transitionKind) && select('transitionDirection', 'Direction', [['left', 'To the left'], ['right', 'To the right'], ['up', 'Upward'], ['down', 'Downward']])}
      <small>Applies to lyrics and to backgrounds, images and slides on the projection.</small>
      {select('textIn', 'Text animation', textIns)}{config.textIn !== 'off' && range('textInMs', 'Text animation (ms)', 200, 2000, 50)}
      <small>How a new slide’s words arrive. The preview shows the finished text.</small>
      {toggle('reduceMotion', 'Reduce motion')}<small>Every transition becomes a cut on all screens, animated backgrounds hold still, cue effects and text animations are off, and this window stops animating.</small></fieldset>
    <fieldset><legend>Shadow</legend>{toggle('textShadow', 'Text shadow')}<fieldset className="setting-group" disabled={!config.textShadow}>{range('shadowSize', 'Blur', 0, 40)}{range('shadowOffsetX', 'Offset across', -30, 30)}{range('shadowOffsetY', 'Offset down', -30, 30)}{color('shadowColor', 'Color')}{range('shadowOpacity', 'Opacity (%)', 0, 100)}</fieldset></fieldset>
    <fieldset><legend>Outline & glow</legend>{toggle('textOutline', 'Outline')}<fieldset className="setting-group" disabled={!config.textOutline}>{range('outlineWidth', 'Outline width', 1, 24)}{color('outlineColor', 'Outline color')}</fieldset>
      {toggle('textGlow', 'Glow')}<fieldset className="setting-group" disabled={!config.textGlow}>{range('glowSize', 'Glow size', 1, 48)}{color('glowColor', 'Glow color')}{range('glowOpacity', 'Glow opacity (%)', 0, 100)}</fieldset>
      <small>Effects add GPU work; check them on the church PC before a service.</small></fieldset>
    </details>
    </div><StylePreview target="style" onReset={onReset} note="Changes apply live to the projection and are saved automatically."/>
    {editing !== undefined && <LookEditor looks={looks} id={editing} onClose={() => setEditing(undefined)}/>}
  </div>;
}
