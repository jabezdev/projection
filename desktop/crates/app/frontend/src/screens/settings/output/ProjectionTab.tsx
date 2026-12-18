import { useState } from 'react';
import type { OutputConfig } from '../../../output/outputState';
import LookCard from '../../looks/LookCard';
import LookEditor from '../../looks/LookEditor';
import { looksApi } from '../../looks/useLooks';
import { configFields } from './configFields';
import StylePreview from './StylePreview';
import { t } from '../../../i18n';

type Props = { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void; onReset: () => void };

const SAMPLE = 'Your love never fails\nYour mercy remains';

export default function ProjectionTab({ config, update, onReset }: Props) {
  const looks = looksApi(config, async next => update(next));
  const [editing, setEditing] = useState<string | null | undefined>(undefined);
  const { range, color, toggle, select, fontField } = configFields(config, update);
  return <div className="settings-body"><div className="settings-fields">
    <fieldset className="settings-looks"><legend>{t("Default look")}</legend>
      <small>{t("Songs and text slides use this look unless a song picks its own on the song editor’s Look page.")}</small>
      <div className="settings-look-grid">{looks.looks.map(look => <LookCard key={look.id} look={look} config={config} text={SAMPLE} selected={config.defaultLook === look.id} isDefault={config.defaultLook === look.id} onPick={() => void looks.makeDefault(look.id)} onEdit={() => setEditing(look.id)}/>)}</div>
      <button onClick={() => setEditing(null)}>{t("+ New look")}</button>
    </fieldset>
    <details className="settings-base-style"><summary>{t("Base text style (every look starts from this)")}</summary>
    <fieldset><legend>{t("Typography")}</legend>{fontField('font', t("Font family"))}
      {range('size', t("Font size (% of screen width)"), 1, 16, .1)}{range('weight', t("Font weight"), 100, 900, 100)}
      <div className="setting-toggles"><button aria-pressed={config.weight >= 700} onClick={() => update({ weight: config.weight >= 700 ? 400 : 700 })}><b>{t("Bold")}</b></button><button aria-pressed={config.italic} onClick={() => update({ italic: !config.italic })}><i>{t("Italic")}</i></button><button aria-pressed={config.caps} onClick={() => update({ caps: !config.caps })}>{t("ALL CAPS")}</button></div>
      {color('color', t("Text color"))}{range('lineHeight', t("Line height"), .8, 2, .05)}{range('letterSpacing', t("Letter spacing"), -2, 15, .5)}
    </fieldset>
    <fieldset><legend>{t("Placement")}</legend>{select('vertical', t("Vertical position"), [['top', t("Top")], ['center', t("Center")], ['bottom', t("Bottom")]])}{select('align', t("Text alignment"), [['left', t("Left")], ['center', t("Center")], ['right', t("Right")]])}{range('marginX', t("Horizontal safe margin (%)"), 0, 30)}{range('marginY', t("Vertical safe margin (%)"), 0, 30)}</fieldset>
    <fieldset><legend>{t("Text box")}</legend>{range('border', t("Border width"), 0, 10)}{color('borderColor', t("Border color"))}{color('boxColor', t("Box fill"))}{range('boxOpacity', t("Box opacity (%)"), 0, 100)}</fieldset>
    <fieldset><legend>{t("Transition")}</legend>{select('transitionKind', t("Style"), [['fade', t("Crossfade")], ['cut', t("Cut")], ['slide', t("Slide")]])}
      {config.transitionKind !== 'cut' && <>{range('transition', t("Duration (ms)"), 0, 1500, 50)}{select('transitionEasing', t("Easing"), [['linear', t("Linear")], ['ease', t("Ease")], ['ease_in', t("Ease in")], ['ease_out', t("Ease out")], ['ease_in_out', t("Ease in and out")]])}</>}
      {config.transitionKind === 'slide' && select('transitionDirection', t("Direction"), [['left', t("To the left")], ['right', t("To the right")], ['up', t("Upward")], ['down', t("Downward")]])}
      <small>{t("Applies to lyrics and to backgrounds, images and slides on the projection.")}</small></fieldset>
    <fieldset><legend>{t("Shadow")}</legend>{toggle('textShadow', t("Text shadow"))}<fieldset className="setting-group" disabled={!config.textShadow}>{range('shadowSize', t("Blur"), 0, 40)}{range('shadowOffsetX', t("Offset across"), -30, 30)}{range('shadowOffsetY', t("Offset down"), -30, 30)}{color('shadowColor', t("Color"))}{range('shadowOpacity', t("Opacity (%)"), 0, 100)}</fieldset></fieldset>
    <fieldset><legend>{t("Outline & glow")}</legend>{toggle('textOutline', t("Outline"))}<fieldset className="setting-group" disabled={!config.textOutline}>{range('outlineWidth', t("Outline width"), 1, 24)}{color('outlineColor', t("Outline color"))}</fieldset>
      {toggle('textGlow', t("Glow"))}<fieldset className="setting-group" disabled={!config.textGlow}>{range('glowSize', t("Glow size"), 1, 48)}{color('glowColor', t("Glow color"))}{range('glowOpacity', t("Glow opacity (%)"), 0, 100)}</fieldset>
      <small>{t("Effects add GPU work; check them on the church PC before a service.")}</small></fieldset>
    </details>
    </div><StylePreview target="style" onReset={onReset} note="Changes apply live to the projection and are saved automatically."/>
    {editing !== undefined && <LookEditor looks={looks} id={editing} onClose={() => setEditing(undefined)}/>}
  </div>;
}
