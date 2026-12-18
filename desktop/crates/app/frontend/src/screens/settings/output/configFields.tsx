import type { OutputConfig } from '../../../output/outputState';
import { t } from '../../../i18n';

type Update = (patch: Partial<OutputConfig>) => void;

export function configFields(config: OutputConfig, update: Update) {
  const range = (key: keyof OutputConfig, label: string, min: number, max: number, step = 1) => <label className="setting-range">{label}<output>{String(config[key])}</output><input aria-label={label} type="range" min={min} max={max} step={step} value={Number(config[key])} onChange={e => update({ [key]: Number(e.target.value) })}/></label>;
  const color = (key: keyof OutputConfig, label: string) => <label className="setting-color">{label}<input aria-label={label} type="color" value={String(config[key])} onChange={e => update({ [key]: e.target.value })}/></label>;
  const toggle = (key: keyof OutputConfig, label: string) => <label className="setting-check"><input type="checkbox" checked={Boolean(config[key])} onChange={e => update({ [key]: e.target.checked })}/>{label}</label>;
  const select = <K extends keyof OutputConfig>(key: K, label: string, options: [OutputConfig[K], string][]) => <label>{label}<select aria-label={label} value={String(config[key])} onChange={e => update({ [key]: e.target.value } as Partial<OutputConfig>)}>{options.map(([value, text]) => <option key={String(value)} value={String(value)}>{text}</option>)}</select></label>;
  const fontField = (key: 'font' | 'confidenceFont', label: string) => <><label>{label}<input aria-label={label} list="projection-fonts" value={config[key]} onChange={e => update({ [key]: e.target.value })}/></label><small>{t("Geist is built in. Any font installed on this computer also works.")}</small></>;
  return { range, color, toggle, select, fontField };
}
