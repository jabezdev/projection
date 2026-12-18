import type { OutputConfig } from '../../../output/outputState';
import type { LogoSettings, OverlayAnchor, OverlaysConfig } from '../../../output/overlays';
import { configFields } from './configFields';
import StylePreview from './StylePreview';
import { invoke, isTauri } from '../../../api/tauri';

type Props = {
  config: OutputConfig;
  update: (patch: Partial<OutputConfig>) => void;
  overlaysConfig: OverlaysConfig;
  onSaveOverlaysConfig: (next: OverlaysConfig) => Promise<void>;
  onReset: () => void;
  onError: (message: string) => void;
};

const CORNERS: [OverlayAnchor, string][] = [
  ['top_left', 'Top left'], ['top_right', 'Top right'],
  ['bottom_left', 'Bottom left'], ['bottom_right', 'Bottom right'],
];

export default function BackgroundsTab({ config, update, overlaysConfig, onSaveOverlaysConfig, onReset, onError }: Props) {
  const { range, color, toggle, select } = configFields(config, update);
  const logo = overlaysConfig.logo;
  const updateLogo = (patch: Partial<LogoSettings>) => {
    void onSaveOverlaysConfig({ ...overlaysConfig, logo: { ...logo, ...patch } }).catch(e => onError(String(e)));
  };
  return <div className="settings-body"><div className="settings-fields">
    <fieldset><legend>Backgrounds</legend>{select('backgroundFit', 'Image and video fit', [['cover', 'Fill screen'], ['contain', 'Fit entire image / video']])}</fieldset>
    <fieldset><legend>Logo screen & watermark</legend>
      <label>Logo image or video<input aria-label="Logo media path" value={config.logoPath} placeholder="Choose an image or video for the Logo button" onChange={e => update({ logoPath: e.target.value })}/></label>
      {isTauri() && <button onClick={() => void invoke<string | null>('choose_media_file', { kind: 'logo' }).then(path => { if (path) update({ logoPath: path }); }).catch(e => onError(String(e)))}>Choose logo media…</button>}
      {config.logoPath && <button onClick={() => update({ logoPath: '' })}>Clear logo media</button>}
      <label>Logo screen background<input type="color" value={logo.backgroundColor} onChange={e => updateLogo({ backgroundColor: e.target.value })}/></label>
      <label>Logo fit
        <select value={logo.fit} onChange={e => updateLogo({ fit: e.target.value as LogoSettings['fit'] })}>
          <option value="contain">Fit inside margins</option>
          <option value="cover">Fill frame</option>
        </select>
      </label>
      <label>Logo scale ({Math.round(logo.scalePct)}%)
        <input type="range" min={10} max={100} step={5} value={logo.scalePct} onChange={e => updateLogo({ scalePct: Number(e.target.value) })}/>
      </label>
      <label>Standby text (when no logo image is set)
        <input value={logo.standbyText} placeholder="Church name or welcome message" onChange={e => updateLogo({ standbyText: e.target.value })}/>
      </label>
      <label className="setting-check">
        <input type="checkbox" checked={logo.showWhenIdle} onChange={e => updateLogo({ showWhenIdle: e.target.checked })}/>
        Show logo screen automatically when nothing is cued
      </label>
      <label className="setting-check">
        <input type="checkbox" checked={logo.watermarkEnabled} onChange={e => updateLogo({ watermarkEnabled: e.target.checked })}/>
        Show corner logo watermark over live slides
      </label>
      {logo.watermarkEnabled && <fieldset className="setting-group">
        <label>Watermark corner
          <select value={logo.watermarkAnchor} onChange={e => updateLogo({ watermarkAnchor: e.target.value as OverlayAnchor })}>
            {CORNERS.map(([val, label]) => <option key={val} value={val}>{label}</option>)}
          </select>
        </label>
        <label>Watermark size ({Math.round(logo.watermarkScalePct)}%)
          <input type="range" min={4} max={40} step={1} value={logo.watermarkScalePct} onChange={e => updateLogo({ watermarkScalePct: Number(e.target.value) })}/>
        </label>
        <label>Watermark opacity ({Math.round(logo.watermarkOpacity)}%)
          <input type="range" min={5} max={100} step={5} value={logo.watermarkOpacity} onChange={e => updateLogo({ watermarkOpacity: Number(e.target.value) })}/>
        </label>
      </fieldset>}
      <small>Logo videos play muted and loop. They are kept ready, so Logo appears at once.</small>
    </fieldset>
    <fieldset><legend>Animated backgrounds</legend>{color('shaderColorA', 'First color')}{color('shaderColorB', 'Second color')}{range('shaderSpeed', 'Speed', .1, 3, .1)}{toggle('shaderAnimate', 'Animate (off shows a still)')}<small>Choose one as a song's background in the song editor (Gradient, Aurora or Bokeh lights). They render at reduced resolution and frame rate, and fall back to a still if the GPU cannot keep up.</small></fieldset>
    </div><StylePreview target="style" onReset={onReset} note="The sample uses the projection style; backgrounds show on the outputs."/></div>;
}
