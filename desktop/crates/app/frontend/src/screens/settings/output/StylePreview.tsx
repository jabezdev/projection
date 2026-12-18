import { NativePreview } from '../../../output/NativePreview';
import { t } from '../../../i18n';

type Props = { target: 'style' | 'confidence-style'; note: string; onReset: () => void };

export default function StylePreview({ target, note, onReset }: Props) {
  return <aside className="settings-preview">
    <div className="preview-label">{t("Live preview")}</div>
    <div className="settings-native-preview"><NativePreview target={target} label={(target === 'style' ? t("Projection style preview") : t("Confidence style preview"))}/></div>
    <p>{note}</p>
    <button onClick={onReset}>{t("Reset all output settings")}</button>
  </aside>;
}
