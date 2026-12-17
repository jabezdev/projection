import { useEffect, useState } from 'react';
import { invoke } from '../../api/tauri';

export default function OneButtonSetting({ onError }: { onError: (message: string) => void }) {
  const [on, setOn] = useState<boolean | null>(null);
  useEffect(() => { void invoke<boolean>('get_one_button').then(setOn).catch(e => onError(String(e))); }, [onError]);
  return <fieldset><legend>One-button mode</legend>
    <label className="setting-check"><input type="checkbox" disabled={on === null} checked={on ?? false} onChange={e => { const enabled = e.target.checked; setOn(enabled); void invoke('set_one_button', { enabled }).catch(err => { setOn(!enabled); onError(String(err)); }); }}/>Run the whole service with one button</label>
    <small>Next, Next item and Previous item (keys, clicker, MIDI, Stream Deck and the phone remote) all step through the slides and carry on into the next item. Previous goes back to the last slide of the item before.</small>
  </fieldset>;
}
