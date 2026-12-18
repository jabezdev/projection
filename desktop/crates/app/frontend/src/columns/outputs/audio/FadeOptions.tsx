import { FADE_LENGTHS, type FadeSettings } from './useFadeSettings';
import { t } from '../../../i18n';

type Props = { settings: FadeSettings; onChange: (patch: Partial<FadeSettings>) => void; onDone: () => void };

const seconds = (ms: number) => `${ms / 1000}s`;

export default function FadeOptions({ settings, onChange, onDone }: Props) {
  return <div className="audio-sheet" role="group" aria-label={t("Fade options")}>
    <h3>{t("Fade length")}</h3>
    <div className="audio-choices is-three">{FADE_LENGTHS.map(ms => <button key={ms} aria-pressed={settings.ms === ms} onClick={() => onChange({ ms })}>{seconds(ms)}</button>)}</div>
    <h3>{t("After the fade")}</h3>
    <div className="audio-choices is-two">
      <button aria-pressed={settings.then === 'stop'} title={t("Take the music off")} onClick={() => onChange({ then: 'stop' })}>{t("Stop")}</button>
      <button aria-pressed={settings.then === 'pause'} title={t("Pause it where it is and put the volume back")} onClick={() => onChange({ then: 'pause' })}>{t("Pause")}</button>
    </div>
    <span className="audio-sheet-fill"/>
    <button className="audio-sheet-done" onClick={onDone}>{t("Done")}</button>
  </div>;
}
