import type { StageState } from '../../api/useEngine';
import type { useScreens } from './screens/useScreens';
import { ScreenSwitch } from './screens/ScreenSwitch';
import PreviewFrame from './PreviewFrame';
import PreviewHandle from './PreviewHandle';
import StageTools from './stage/StageTools';
import { useConfidenceHeight } from './useConfidenceHeight';
import { t } from '../../i18n';

type Props = { aspect: number; loading?: boolean; screens: ReturnType<typeof useScreens>; stage?: StageState; onError: (message: string) => void };

export default function ConfidencePanel({ aspect, loading, screens, stage, onError }: Props) {
  const { ref, height, style, handle } = useConfidenceHeight();
  return <section className={`output-panel confidence-panel${height === null ? '' : ' is-sized'}`} aria-label={t("Confidence")}>
    <header className="output-bar">
      <h2>{t("Confidence")}</h2>
      {loading && <span className="output-chip is-loading" role="status">{t("Loading…")}</span>}
      <span className="output-bar-fill"/>
      <ScreenSwitch output="confidence" name="Confidence" screens={screens}/>
    </header>
    <div ref={ref} className="confidence-preview" style={style}>
      <PreviewFrame target="confidence" label={t("Confidence output")} aspect={aspect} className="confidence-preview-surface"/>
    </div>
    <PreviewHandle resize={handle}/>
    <StageTools stage={stage} onError={onError}/>
  </section>;
}
