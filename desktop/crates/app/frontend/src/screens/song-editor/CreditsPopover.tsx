import Popover from '../../ui/Popover';
import { Icon } from '../../ui/Icons';
import { optional } from '../../song/credits';
import type { SongState } from './useSongState';

export default function CreditsPopover({ s }: { s: SongState }) {
  const text = (field: 'copyright' | 'ccli' | 'publisher' | 'songbook' | 'number' | 'alternateTitle') => (value: string) => s.setCredits({ ...s.credits, [field]: optional(value) });
  return <Popover label="Song details" className="song-credits-button" panelClass="song-credits-panel" align="right" trigger={<>Details<Icon name="chevron"/></>}>
    {() => <div className="song-credits">
      <div className="song-field-row">
        <label className="song-field">Songbook<input aria-label="Songbook" placeholder="Hymnal" value={s.credits.songbook ?? ''} onChange={e => text('songbook')(e.target.value)}/></label>
        <label className="song-field">Number<input aria-label="Song number" placeholder="204" value={s.credits.number ?? ''} onChange={e => text('number')(e.target.value)}/></label>
      </div>
      <label className="song-field">Also known as<input aria-label="Alternate title" value={s.credits.alternateTitle ?? ''} onChange={e => text('alternateTitle')(e.target.value)}/></label>
      <label className="song-field">Tags<input aria-label="Tags" placeholder="hymn, communion, …" spellCheck={false} value={s.tags} onChange={e => s.setTags(e.target.value)}/></label>
      <label className="song-field">Authors<input aria-label="Authors" placeholder="John Newton (words), …" value={s.authors} onChange={e => s.setAuthors(e.target.value)}/></label>
      <div className="song-field-row">
        <label className="song-field">CCLI number<input aria-label="CCLI number" inputMode="numeric" value={s.credits.ccli ?? ''} onChange={e => text('ccli')(e.target.value)}/></label>
        <label className="song-field">Key<input aria-label="Key" placeholder="G" value={s.key} onChange={e => s.setKey(e.target.value)}/></label>
      </div>
      <label className="song-field">Tempo (beats per minute)<input aria-label="Tempo" inputMode="numeric" value={s.credits.tempo ?? ''} onChange={e => { const tempo = Number(e.target.value); s.setCredits({ ...s.credits, tempo: e.target.value && Number.isInteger(tempo) && tempo > 0 ? tempo : undefined }); }}/></label>
      <label className="song-field">Copyright<input aria-label="Copyright" placeholder="© 2006 sixsteps Music" value={s.credits.copyright ?? ''} onChange={e => text('copyright')(e.target.value)}/></label>
      <div className="song-field-row">
        <label className="song-field">Publisher<input aria-label="Publisher" value={s.credits.publisher ?? ''} onChange={e => text('publisher')(e.target.value)}/></label>
        <label className="song-field">Year<input aria-label="Year" inputMode="numeric" value={s.credits.year ?? ''} onChange={e => { const year = Number(e.target.value); s.setCredits({ ...s.credits, year: e.target.value && Number.isInteger(year) ? year : undefined }); }}/></label>
      </div>
    </div>}
  </Popover>;
}
