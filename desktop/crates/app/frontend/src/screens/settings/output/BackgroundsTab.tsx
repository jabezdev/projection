import type { OutputConfig } from '../../../output/outputState';
import { configFields } from './configFields';
import StylePreview from './StylePreview';
import { invoke, isTauri } from '../../../api/tauri';

type Props = { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void; onReset: () => void; onError: (message: string) => void };

export default function BackgroundsTab({ config, update, onReset, onError }: Props) {
  const { range, color, toggle, select } = configFields(config, update);
  return <div className="settings-body"><div className="settings-fields">
    <fieldset><legend>Backgrounds</legend>{select('backgroundFit', 'Image and video fit', [['cover', 'Fill screen'], ['contain', 'Fit entire image / video']])}{range('backgroundDim', 'Dim behind words (%)', 0, 80, 5)}{range('backgroundBlur', 'Blur picture backgrounds (%)', 0, 100, 5)}<small>Dim and blur keep the words readable over busy song, Bible and text backgrounds. Blur softens pictures only; videos and animated backgrounds can be dimmed. Images and videos shown on their own are never changed.</small></fieldset>
    <fieldset><legend>Logo</legend><label>Logo image or video<input aria-label="Logo media path" value={config.logoPath} placeholder="Choose an image or video for the Logo button" onChange={e => update({ logoPath: e.target.value })}/></label>{isTauri() && <button onClick={() => void invoke<string | null>('choose_media_file', { kind: 'logo' }).then(path => { if (path) update({ logoPath: path }); }).catch(e => onError(String(e)))}>Choose logo media…</button>}{config.logoPath && <button onClick={() => update({ logoPath: '' })}>Clear logo media</button>}<small>Logo videos play muted and loop. They are kept ready, so Logo appears at once.</small></fieldset>
    <fieldset><legend>Animated backgrounds</legend>{color('shaderColorA', 'First color')}{color('shaderColorB', 'Second color')}{range('shaderSpeed', 'Speed', .1, 3, .1)}{toggle('shaderAnimate', 'Animate (off shows a still)')}<small>Choose one as a song's background in the song editor (Gradient, Aurora, Bokeh lights, Waves, Light rays, Fog or Embers). They render at reduced resolution and frame rate, and fall back to a still if the GPU cannot keep up.</small></fieldset>
    </div><StylePreview target="style" onReset={onReset} note="The sample uses the projection style; backgrounds show on the outputs."/></div>;
}
