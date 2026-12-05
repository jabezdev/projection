import Popover from '../../ui/Popover';
import { Icon } from '../../ui/Icons';
import type { SongState } from './useSongState';

export default function CreditsPopover({ s }: { s: SongState }) {
  const text = (field: 'copyright' | 'ccli' | 'publisher') => (value: string) => s.setCredits({ ...s.credits, [field]: value.trim() ? value : undefined });
  return <Popover label="Credits" className="song-credits-button" panelClass="song-credits-panel" align="right" trigger={<>Credits<Icon name="chevron"/></>}>
    {() => <div className="song-credits">
      <label className="song-field">Authors<input aria-label="Authors" placeholder="John Newton (words), …" value={s.authors} onChange={e => s.setAuthors(e.target.value)}/></label>
      <div className="song-field-row">
        <label className="song-field">CCLI number<input aria-label="CCLI number" inputMode="numeric" value={s.credits.ccli ?? ''} onChange={e => text('ccli')(e.target.value)}/></label>
        <label className="song-field">Key<input aria-label="Key" placeholder="G" value={s.key} onChange={e => s.setKey(e.target.value)}/></label>
      </div>
      <label className="song-field">Copyright<input aria-label="Copyright" placeholder="© 2006 sixsteps Music" value={s.credits.copyright ?? ''} onChange={e => text('copyright')(e.target.value)}/></label>
      <div className="song-field-row">
        <label className="song-field">Publisher<input aria-label="Publisher" value={s.credits.publisher ?? ''} onChange={e => text('publisher')(e.target.value)}/></label>
        <label className="song-field">Year<input aria-label="Year" inputMode="numeric" value={s.credits.year ?? ''} onChange={e => { const year = Number(e.target.value); s.setCredits({ ...s.credits, year: e.target.value && Number.isInteger(year) ? year : undefined }); }}/></label>
      </div>
    </div>}
  </Popover>;
}
