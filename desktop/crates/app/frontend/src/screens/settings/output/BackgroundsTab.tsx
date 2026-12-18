import type { OutputConfig } from '../../../output/outputState';
import { configFields } from './configFields';
import StylePreview from './StylePreview';
import { invoke, isTauri } from '../../../api/tauri';

type Props = { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void; onReset: () => void; onError: (message: string) => void };

const PALETTES = [
  { name: 'Deep Navy', a: '#14213d', b: '#47c6bd' },
  { name: 'Warm Amber', a: '#2b1708', b: '#e59838' },
  { name: 'Royal Purple', a: '#1f1137', b: '#9d6be8' },
  { name: 'Forest Teal', a: '#0d2622', b: '#3fb38c' },
  { name: 'Dusk Rose', a: '#2c1122', b: '#e06c88' },
  { name: 'Midnight Blue', a: '#0c162b', b: '#4c8bf5' },
] as const;

export default function BackgroundsTab({ config, update, onReset, onError }: Props) {
  const { range, color, toggle, select } = configFields(config, update);
  return <div className="settings-body"><div className="settings-fields">
    <fieldset><legend>Backgrounds</legend>{select('backgroundFit', 'Image and video fit', [['cover', 'Fill screen'], ['contain', 'Fit entire image / video'], ['blur_fill', 'Fit with blurred sides (pictures)']])}{range('backgroundDim', 'Dim behind words (%)', 0, 80, 5)}{range('backgroundBlur', 'Blur picture backgrounds (%)', 0, 100, 5)}<small>Dim and blur keep the words readable over busy song, Bible and text backgrounds. Blur softens pictures only; videos and animated backgrounds can be dimmed. Fit with blurred sides fills the edges of tall or square pictures softly. Images and videos shown on their own are never dimmed or blurred.</small></fieldset>
    <fieldset><legend>Logo</legend><label>Logo image or video<input aria-label="Logo media path" value={config.logoPath} placeholder="Choose an image or video for the Logo button" onChange={e => update({ logoPath: e.target.value })}/></label>{isTauri() && <button onClick={() => void invoke<string | null>('choose_media_file', { kind: 'logo' }).then(path => { if (path) update({ logoPath: path }); }).catch(e => onError(String(e)))}>Choose logo media…</button>}{config.logoPath && <button onClick={() => update({ logoPath: '' })}>Clear logo media</button>}<small>Logo videos play muted and loop. They are kept ready, so Logo appears at once.</small></fieldset>
    <fieldset><legend>Animated backgrounds</legend>
      <div className="shader-palettes" role="group" aria-label="Colour palettes">
        {PALETTES.map(p => <button key={p.name} type="button" className="shader-palette" aria-pressed={config.shaderColorA.toLowerCase() === p.a && config.shaderColorB.toLowerCase() === p.b} onClick={() => update({ shaderColorA: p.a, shaderColorB: p.b })}><span className="shader-swatch" style={{ background: `linear-gradient(135deg, ${p.a} 45%, ${p.b})` }}/>{p.name}</button>)}
      </div>
      {color('shaderColorA', 'First color')}{color('shaderColorB', 'Second color')}{range('shaderSpeed', 'Speed', .1, 3, .1)}{toggle('shaderAnimate', 'Animate (off shows a still)')}<small>Choose one as a song's background in the song editor (Gradient, Aurora, Bokeh lights, Waves, Light rays, Fog or Embers). They render at reduced resolution and frame rate, and fall back to a still if the GPU cannot keep up.</small></fieldset>
    </div><StylePreview target="style" onReset={onReset} note="The sample uses the projection style; backgrounds show on the outputs."/></div>;
}
