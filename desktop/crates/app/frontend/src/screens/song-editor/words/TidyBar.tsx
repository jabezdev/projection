import { useState } from 'react';
import Popover from '../../../ui/Popover';
import { Icon } from '../../../ui/Icons';
import { capitalize, parseNames } from '../../../song/capitalize';
import type { TidyOptions } from './useTidy';

type Props = { sheet: string; options: TidyOptions; onOptions: (change: Partial<TidyOptions>) => void; onSheet: (text: string) => void };

export default function TidyBar({ sheet, options, onOptions, onSheet }: Props) {
  const [before, setBefore] = useState<string | null>(null);
  const [names, setNames] = useState<string | null>(null);
  const changed = capitalize(sheet, options) !== sheet;
  return <div className="seam-row song-tidy" role="group" aria-label="Capitalisation">
    <button disabled={!changed} title="Capitalise line starts, I and the names of God in these lyrics" onClick={() => { setBefore(sheet); onSheet(capitalize(sheet, options)); }}>Capitalise</button>
    {before !== null && before !== sheet && <button title="Put the lyrics back as they were before Capitalise" onClick={() => { onSheet(before); setBefore(null); }}>Undo</button>}
    <Popover label="Capitalisation options" className="song-tidy-more" panelClass="song-tidy-panel" trigger={<>Options<Icon name="chevron"/></>}>
      {() => <div className="song-tidy-body">
        <label className="setting-check"><input type="checkbox" checked={options.lineStarts} onChange={e => onOptions({ lineStarts: e.target.checked })}/>Start every line with a capital</label>
        <label className="setting-check"><input type="checkbox" checked={options.pronounI} onChange={e => onOptions({ pronounI: e.target.checked })}/>Write “i” and “i’m” as “I” and “I’m”</label>
        <label className="setting-check"><input type="checkbox" checked={options.onPaste} onChange={e => onOptions({ onPaste: e.target.checked })}/>Capitalise lyrics as they are pasted</label>
        <label className="song-field">Words that always start with a capital, separated by commas
          <textarea aria-label="Words that always start with a capital" rows={4} spellCheck={false} value={names ?? options.names.join(', ')} onChange={e => setNames(e.target.value)} onBlur={() => { if (names !== null) onOptions({ names: parseNames(names) }); setNames(null); }}/>
        </label>
      </div>}
    </Popover>
  </div>;
}
