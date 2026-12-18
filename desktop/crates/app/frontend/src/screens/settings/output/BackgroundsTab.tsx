import type { OutputConfig } from '../../../output/outputState';
import { configFields } from './configFields';
import StylePreview from './StylePreview';
import { invoke, isTauri } from '../../../api/tauri';
import { t } from '../../../i18n';

type Props = { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void; onReset: () => void; onError: (message: string) => void };

export default function BackgroundsTab({ config, update, onReset, onError }: Props) {
  const { range, color, toggle, select } = configFields(config, update);
  return <div className="settings-body"><div className="settings-fields">
    <fieldset><legend>{t("Backgrounds")}</legend>{select('backgroundFit', t("Image and video fit"), [['cover', t("Fill screen")], ['contain', t("Fit entire image / video")]])}</fieldset>
    <fieldset><legend>{t("Logo")}</legend><label>{t("Logo image or video")}<input aria-label={t("Logo media path")} value={config.logoPath} placeholder={t("Choose an image or video for the Logo button")} onChange={e => update({ logoPath: e.target.value })}/></label>{isTauri() && <button onClick={() => void invoke<string | null>('choose_media_file', { kind: 'logo' }).then(path => { if (path) update({ logoPath: path }); }).catch(e => onError(String(e)))}>{t("Choose logo media…")}</button>}{config.logoPath && <button onClick={() => update({ logoPath: '' })}>{t("Clear logo media")}</button>}<small>{t("Logo videos play muted and loop. They are kept ready, so Logo appears at once.")}</small></fieldset>
    <fieldset><legend>{t("Animated backgrounds")}</legend>{color('shaderColorA', t("First color"))}{color('shaderColorB', t("Second color"))}{range('shaderSpeed', t("Speed"), .1, 3, .1)}{toggle('shaderAnimate', t("Animate (off shows a still)"))}<small>{t("Choose one as a song's background in the song editor (Gradient, Aurora or Bokeh lights). They render at reduced resolution and frame rate, and fall back to a still if the GPU cannot keep up.")}</small></fieldset>
    </div><StylePreview target="style" onReset={onReset} note="The sample uses the projection style; backgrounds show on the outputs."/></div>;
}
