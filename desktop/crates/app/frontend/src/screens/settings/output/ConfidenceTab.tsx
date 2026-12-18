import type { OutputConfig } from '../../../output/outputState';
import { configFields } from './configFields';
import StylePreview from './StylePreview';
import { t } from '../../../i18n';

type Props = { config: OutputConfig; update: (patch: Partial<OutputConfig>) => void; onReset: () => void };

export default function ConfidenceTab({ config, update, onReset }: Props) {
  const { range, toggle, fontField } = configFields(config, update);
  return <div className="settings-body"><div className="settings-fields">
    <fieldset><legend>{t("Lyrics")}</legend>{fontField('confidenceFont', t("Font family"))}{range('confidenceSize', t("Text size (% of screen width)"), 2, 8, .1)}{range('confidenceWeight', t("Weight"), 300, 900, 100)}{range('confidenceLineHeight', t("Line height"), 1, 2, .05)}{toggle('confidenceCaps', t("ALL CAPS"))}<small>{t("Bolder, larger text reads better from the back of the room.")}</small></fieldset>
    <fieldset><legend>{t("Scrolling")}</legend>{range('confidenceFocus', t("Current line position (% down the screen)"), 15, 60, 5)}{toggle('confidenceTitles', t("Song titles between songs"))}<small>{t("Lower numbers keep more of the coming lines in view.")}</small></fieldset>
    <fieldset><legend>{t("Top bar")}</legend>{toggle('confidenceClock', t("Clock"))}{toggle('confidenceClock24h', t("24-hour clock"))}{toggle('confidenceTape', t("Song part tape"))}<small>{t("With both off, the lyrics use the whole screen.")}</small></fieldset>
    <fieldset><legend>{t("Countdown")}</legend>{range('confidenceTimerWarn', t("Turn orange with this many minutes left"), 0, 10, .5)}<small>{t("The countdown turns red once time runs out. 0 turns the orange warning off.")}</small></fieldset>
    <fieldset><legend>{t("Video")}</legend>{range('confidenceTransition', t("Video fade (ms)"), 0, 1500, 50)}<small>{t("Videos appear here when their Confidence option is on.")}</small></fieldset>
    </div><StylePreview target="confidence-style" onReset={onReset} note="The confidence screen has its own style; changes apply live."/></div>;
}
