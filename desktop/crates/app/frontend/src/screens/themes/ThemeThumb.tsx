import type { Theme } from '../../api/motion';
import { useThemeThumb } from './useThemeThumb';

export default function ThemeThumb({ theme }: { theme: Theme | null }) {
  const url = useThemeThumb(theme);
  if (!theme) return <span className="theme-thumb is-plain"><span>Plain slides</span></span>;
  return <span className="theme-thumb">{url ? <img src={url} alt="" draggable={false}/> : <span>{theme.name}</span>}</span>;
}
