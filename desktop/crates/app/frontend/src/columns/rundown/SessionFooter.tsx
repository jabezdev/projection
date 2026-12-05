import { Icon, type IconName } from '../../ui/Icons';

type Props = { onOpenLibrary: () => void; onOpenBible: () => void; onOpenThemes: () => void; onOpenSearch: () => void };

export default function SessionFooter({ onOpenLibrary, onOpenBible, onOpenThemes, onOpenSearch }: Props) {
  const tools: [IconName, string, string, () => void, string?][] = [
    ['library', 'Library', 'Songs and media', onOpenLibrary],
    ['bible', 'Bible', 'Look up a verse and show it', onOpenBible, 'Ctrl+B'],
    ['theme', 'Themes', 'Theme library', onOpenThemes],
    ['search', 'Search', 'Find a song or media file', onOpenSearch, 'Ctrl+K'],
  ];
  return <footer className="session-foot">
    {tools.map(([icon, label, hint, open, key]) => <button key={label} onClick={open} aria-label={`Open ${label.toLowerCase()}`} title={key ? `${hint} (${key})` : hint}>
      <Icon name={icon}/><span className="session-label"><span>{label}</span>{key && <kbd>{key}</kbd>}</span>
    </button>)}
  </footer>;
}
