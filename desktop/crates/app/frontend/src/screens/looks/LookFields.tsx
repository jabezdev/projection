import type { ReactNode } from 'react';
import type { OutputConfig } from '../../output/outputState';
import { textIns, transitionKinds, usesDirection } from '../../output/transitions';

type Key = keyof OutputConfig;
type Props = { config: OutputConfig; base?: OutputConfig; baseLabel?: string; onChange: (patch: Partial<OutputConfig>) => void };

const FONTS = ['Geist', 'Arial', 'Verdana', 'Tahoma', 'Segoe UI', 'Georgia', 'Times New Roman', 'Trebuchet MS', 'Impact', 'sans-serif', 'serif', 'monospace'];

export default function LookFields({ config, base, baseLabel, onChange }: Props) {
  const changed = (key: Key) => !!base && base[key] !== config[key];
  const note = (key: Key) => changed(key) && <small className="look-note">{baseLabel}: {String(base![key])}<button type="button" aria-label={`Use the look’s ${String(key)}`} onClick={() => onChange({ [key]: base![key] })}>↺</button></small>;
  const row = (key: Key, label: string, control: ReactNode) => <div className={`look-field${changed(key) ? ' is-changed' : ''}`}><label>{label}{control}</label>{note(key)}</div>;
  const range = (key: Key, label: string, min: number, max: number, step = 1) => row(key, label, <span className="look-range"><input type="range" min={min} max={max} step={step} value={Number(config[key])} onChange={e => onChange({ [key]: Number(e.target.value) })}/><output>{String(config[key])}</output></span>);
  const color = (key: Key, label: string) => row(key, label, <input type="color" value={String(config[key])} onChange={e => onChange({ [key]: e.target.value })}/>);
  const toggle = (key: Key, label: string) => row(key, label, <input type="checkbox" checked={Boolean(config[key])} onChange={e => onChange({ [key]: e.target.checked })}/>);
  const select = (key: Key, label: string, options: [string, string][]) => row(key, label, <select value={String(config[key])} onChange={e => onChange({ [key]: e.target.value } as Partial<OutputConfig>)}>{options.map(([v, t]) => <option key={v} value={v}>{t}</option>)}</select>);
  return <div className="look-fields">
    <datalist id="look-fonts">{FONTS.map(f => <option key={f}>{f}</option>)}</datalist>
    <fieldset><legend>Text</legend>
      {row('font', 'Font', <input list="look-fonts" value={config.font} onChange={e => onChange({ font: e.target.value })}/>)}
      {range('size', 'Size', 1, 16, .1)}{range('weight', 'Weight', 100, 900, 100)}
      {toggle('italic', 'Italic')}{toggle('caps', 'All caps')}
      {color('color', 'Colour')}{range('lineHeight', 'Line height', .8, 2, .05)}{range('letterSpacing', 'Letter spacing', -2, 15, .5)}
    </fieldset>
    <fieldset><legend>Placement</legend>
      {select('vertical', 'Position', [['top', 'Top'], ['center', 'Middle'], ['bottom', 'Bottom']])}{select('align', 'Alignment', [['left', 'Left'], ['center', 'Center'], ['right', 'Right']])}
      {range('marginX', 'Side margin (%)', 0, 30)}{range('marginY', 'Top and bottom margin (%)', 0, 30)}
    </fieldset>
    <fieldset><legend>Box</legend>
      {range('boxOpacity', 'Box opacity (%)', 0, 100)}{color('boxColor', 'Box colour')}{range('border', 'Border', 0, 10)}{color('borderColor', 'Border colour')}
    </fieldset>
    <fieldset><legend>Text band</legend>
      {select('bandMode', 'Band behind lines', [['off', 'Off'], ['line', 'Fit each line'], ['widest', 'Widest line'], ['full', 'Full width']])}
      {config.bandMode !== 'off' && <>{color('bandColor', 'Band colour')}{range('bandOpacity', 'Band opacity (%)', 0, 100)}{config.bandMode !== 'full' && range('bandPadding', 'Band padding (% of size)', 0, 100)}</>}
    </fieldset>
    <fieldset><legend>Shadow, outline and glow</legend>
      {toggle('textShadow', 'Shadow')}{config.textShadow && <>{range('shadowSize', 'Shadow blur', 0, 40)}{range('shadowOffsetY', 'Shadow drop', -30, 30)}{color('shadowColor', 'Shadow colour')}{range('shadowOpacity', 'Shadow opacity (%)', 0, 100)}</>}
      {toggle('textOutline', 'Outline')}{config.textOutline && <>{range('outlineWidth', 'Outline width', 1, 24)}{color('outlineColor', 'Outline colour')}</>}
      {toggle('textGlow', 'Glow')}{config.textGlow && <>{range('glowSize', 'Glow size', 1, 48)}{color('glowColor', 'Glow colour')}{range('glowOpacity', 'Glow opacity (%)', 0, 100)}</>}
    </fieldset>
    <fieldset><legend>Transition</legend>
      {select('transitionKind', 'Style', transitionKinds)}
      {config.transitionKind !== 'cut' && range('transition', 'Duration (ms)', 0, 1500, 50)}
      {usesDirection(config.transitionKind) && select('transitionDirection', 'Direction', [['left', 'To the left'], ['right', 'To the right'], ['up', 'Upward'], ['down', 'Downward']])}
      {select('textIn', 'Text animation', textIns)}
      {config.textIn !== 'off' && range('textInMs', 'Text animation (ms)', 200, 2000, 50)}
    </fieldset>
  </div>;
}
