import { useMemo, useRef, useState } from 'react';
import type { LiveService } from '../../api/models';
import type { ChordStyle } from '../../song/chordMath';
import { hasChords, sheetSong, type SheetSong } from '../../song/chordSheet';
import { sheetHtml, type SheetSize } from '../../song/sheetHtml';
import Modal from '../../ui/modal/Modal';

type Props = { live: LiveService | null; onClose: () => void };

export default function ChordSheetDialog({ live, onClose }: Props) {
  const [error, setError] = useState('');
  const [style, setStyle] = useState<ChordStyle>('letters');
  const [size, setSize] = useState<SheetSize>('medium');
  const [withoutChords, setWithoutChords] = useState(false);
  const frame = useRef<HTMLIFrameElement>(null);
  const songs = useMemo(() => (live?.items ?? []).filter(item => withoutChords || hasChords(item)).map(item => sheetSong(item, style)).filter((s): s is SheetSong => !!s), [live, style, withoutChords]);
  const html = useMemo(() => sheetHtml(songs, size), [songs, size]);
  const print = () => {
    setError('');
    try { frame.current?.contentWindow?.print(); } catch (e) { setError(`The print dialog did not open (${String(e)}). Close this window and try Print again.`); }
  };
  return <Modal onDismiss={onClose}>
    <div className="chord-sheet-modal" role="dialog" aria-modal="true" aria-label="Chord sheet">
      <header>Chord sheet<button type="button" className="icon-button" aria-label="Close" onClick={onClose}>✕</button></header>
      <div className="chord-sheet-options">
        <label>Chords as
          <select aria-label="Chords as" value={style} onChange={e => setStyle(e.target.value as ChordStyle)}>
            <option value="letters">Letters in the service key</option>
            <option value="shapes">Letters as capo shapes</option>
            <option value="nashville">Nashville numbers</option>
          </select>
        </label>
        <label>Text size
          <select aria-label="Text size" value={size} onChange={e => setSize(e.target.value as SheetSize)}>
            <option value="small">Small</option>
            <option value="medium">Medium</option>
            <option value="large">Large</option>
          </select>
        </label>
        <label className="setting-check"><input type="checkbox" checked={withoutChords} onChange={e => setWithoutChords(e.target.checked)}/>Include songs without chords</label>
      </div>
      {error && <p className="ui-error" role="alert">{error}</p>}
      <iframe ref={frame} className="chord-sheet-preview" title="Chord sheet preview" srcDoc={html}/>
      <footer className="chord-sheet-foot">
        <span>{songs.length ? `${songs.length} ${songs.length === 1 ? 'song' : 'songs'}` : 'No songs with chords in this service'}</span>
        <button type="button" onClick={onClose}>Close</button>
        <button type="button" className="primary" disabled={!songs.length} onClick={print}>Print</button>
      </footer>
    </div>
  </Modal>;
}
