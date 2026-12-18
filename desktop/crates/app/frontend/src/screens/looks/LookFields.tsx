import type { ReactNode } from 'react';
import type { OutputConfig } from '../../output/outputState';
import { t } from '../../i18n';

type Key = keyof OutputConfig;
type Props = { config: OutputConfig; base?: OutputConfig; baseLabel?: string; onChange: (patch: Partial<OutputConfig>) => void };

const FONTS = ['Geist', 'Arial', 'Verdana', 'Tahoma', 'Segoe UI', 'Georgia', 'Times New Roman', 'Trebuchet MS', 'Impact', 'sans-serif', 'serif', 'monospace'];

export default function LookFields({ config, base, baseLabel, onChange }: Props) {
  const changed = (key: Key) => !!base && base[key] !== config[key];
  const note = (key: Key) => changed(key) && <small className="look-note">{baseLabel}: {String(base![key])}<button type="button" aria-label={t("Use the look’s {v}", { v: String(key) })} onClick={() => onChange({ [key]: base![key] })}>↺</button></small>;
  const row = (key: Key, label: string, control: ReactNode) => <div className={`look-field${changed(key) ? ' is-changed' : ''}`}><label>{label}{control}</label>{note(key)}</div>;
  const range = (key: Key, label: string, min: number, max: number, step = 1) => row(key, label, <span className="look-range"><input type="range" min={min} max={max} step={step} value={Number(config[key])} onChange={e => onChange({ [key]: Number(e.target.value) })}/><output>{String(config[key])}</output></span>);
  const color = (key: Key, label: string) => row(key, label, <input type="color" value={String(config[key])} onChange={e => onChange({ [key]: e.target.value })}/>);
  const toggle = (key: Key, label: string) => row(key, label, <input type="checkbox" checked={Boolean(config[key])} onChange={e => onChange({ [key]: e.target.checked })}/>);
  const select = (key: Key, label: string, options: [string, string][]) => row(key, label, <select value={String(config[key])} onChange={e => onChange({ [key]: e.target.value } as Partial<OutputConfig>)}>{options.map(([v, t]) => <option key={v} value={v}>{t}</option>)}</select>);
  return <div className="look-fields">
    <datalist id="look-fonts">{FONTS.map(f => <option key={f}>{f}</option>)}</datalist>
    <fieldset><legend>{t("Text")}</legend>
      {row('font', t("Font"), <input list="look-fonts" value={config.font} onChange={e => onChange({ font: e.target.value })}/>)}
      {range('size', t("Size"), 1, 16, .1)}{range('weight', t("Weight"), 100, 900, 100)}
      {toggle('italic', t("Italic"))}{toggle('caps', t("All caps"))}
      {color('color', t("Colour"))}{range('lineHeight', t("Line height"), .8, 2, .05)}{range('letterSpacing', t("Letter spacing"), -2, 15, .5)}
    </fieldset>
    <fieldset><legend>{t("Placement")}</legend>
      {select('vertical', t("Position"), [['top', t("Top")], ['center', t("Middle")], ['bottom', t("Bottom")]])}{select('align', t("Alignment"), [['left', t("Left")], ['center', t("Center")], ['right', t("Right")]])}
      {range('marginX', t("Side margin (%)"), 0, 30)}{range('marginY', t("Top and bottom margin (%)"), 0, 30)}
    </fieldset>
    <fieldset><legend>{t("Box")}</legend>
      {range('boxOpacity', t("Box opacity (%)"), 0, 100)}{color('boxColor', t("Box colour"))}{range('border', t("Border"), 0, 10)}{color('borderColor', t("Border colour"))}
    </fieldset>
    <fieldset><legend>{t("Shadow, outline and glow")}</legend>
      {toggle('textShadow', t("Shadow"))}{config.textShadow && <>{range('shadowSize', t("Shadow blur"), 0, 40)}{range('shadowOffsetY', t("Shadow drop"), -30, 30)}{color('shadowColor', t("Shadow colour"))}{range('shadowOpacity', t("Shadow opacity (%)"), 0, 100)}</>}
      {toggle('textOutline', t("Outline"))}{config.textOutline && <>{range('outlineWidth', t("Outline width"), 1, 24)}{color('outlineColor', t("Outline colour"))}</>}
      {toggle('textGlow', t("Glow"))}{config.textGlow && <>{range('glowSize', t("Glow size"), 1, 48)}{color('glowColor', t("Glow colour"))}{range('glowOpacity', t("Glow opacity (%)"), 0, 100)}</>}
    </fieldset>
    <fieldset><legend>{t("Transition")}</legend>
      {select('transitionKind', t("Style"), [['fade', t("Crossfade")], ['cut', t("Cut")], ['slide', t("Slide")]])}
      {config.transitionKind !== 'cut' && range('transition', t("Duration (ms)"), 0, 1500, 50)}
      {config.transitionKind === 'slide' && select('transitionDirection', t("Direction"), [['left', t("To the left")], ['right', t("To the right")], ['up', t("Upward")], ['down', t("Downward")]])}
    </fieldset>
  </div>;
}
