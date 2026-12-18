import { t } from '../../../i18n';

export default function Switch<T extends string>({ options, value, onChange, label }: { options: readonly T[]; value: T; onChange: (value: T) => void; label: string }) {
  return <div className="bar-switch" role="group" aria-label={label}>
    {options.map(option => <button key={option} aria-pressed={option === value} onClick={() => onChange(option)}>{t(option)}</button>)}
  </div>;
}
