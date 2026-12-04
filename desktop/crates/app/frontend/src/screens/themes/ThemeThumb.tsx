import type { Theme } from '../../api/motion';
import { useThemeThumb } from './useThemeThumb';

export default function ThemeThumb({ theme, fields }: { theme: Theme | null; fields?: Record<string, string> }) {
  const url = useThemeThumb(theme, fields);
  if (!theme) return <span className="theme-thumb is-plain"><span>Plain slides</span></span>;
  return <span className="theme-thumb">{url ? <img src={url} alt="" draggable={false}/> : <span>{fields && Object.values(fields).find(v => v.trim()) || theme.name}</span>}</span>;
}
