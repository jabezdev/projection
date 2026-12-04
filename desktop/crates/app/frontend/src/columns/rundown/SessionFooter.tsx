import { Icon } from '../../ui/Icons';

type Props = { onOpenLibrary: () => void; onOpenBible: () => void; onOpenThemes: () => void; onOpenSettings: () => void };

export default function SessionFooter({ onOpenLibrary, onOpenBible, onOpenThemes, onOpenSettings }: Props) {
  return <footer className="session-foot">
    <button onClick={onOpenLibrary} aria-label="Open library" title="Open the library"><Icon name="library"/><span>Library</span></button>
    <button onClick={onOpenBible} aria-label="Open Bible" title="Look up a verse and show it (Ctrl+B)"><Icon name="bible"/><span>Bible</span></button>
    <button onClick={onOpenThemes} aria-label="Open themes" title="Theme library"><Icon name="theme"/><span>Themes</span></button>
    <span className="grow"/>
    <button className="session-settings" onClick={onOpenSettings} aria-label="Open settings" title="Settings"><Icon name="settings"/></button>
  </footer>;
}
