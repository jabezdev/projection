import { Icon } from '../../ui/Icons';
import { useThemeList } from '../../screens/themes/useThemeList';

export default function ThemeChip({ themeId, onPick }: { themeId: string; onPick: () => void }) {
  const name = useThemeList().find(t => t.id === themeId)?.name ?? 'Theme';
  return <button className="run-theme-chip" title={`Text animation: ${name}. Click to change`} aria-label={`Text animation ${name}, change`} onClick={onPick}><Icon name="theme"/><span>{name}</span></button>;
}
