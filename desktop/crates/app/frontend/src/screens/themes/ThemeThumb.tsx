import type { Theme } from '../../api/motion';
import { useThemeFrames } from './useThemeFrames';
import { useThemeThumb } from './useThemeThumb';
import { t } from '../../i18n';

export default function ThemeThumb({ theme, fields, playing }: { theme: Theme | null; fields?: Record<string, string>; playing?: boolean }) {
  const still = useThemeThumb(theme, fields);
  const url = useThemeFrames(theme, fields, playing) || still;
  if (!theme) return <span className="theme-thumb is-plain"><span>{t("Plain slides")}</span></span>;
  return <span className="theme-thumb">{url ? <img src={url} alt="" draggable={false}/> : <span>{fields && Object.values(fields).find(v => v.trim()) || theme.name}</span>}</span>;
}
