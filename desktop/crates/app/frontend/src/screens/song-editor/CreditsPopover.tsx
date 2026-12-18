import Popover from '../../ui/Popover';
import { Icon } from '../../ui/Icons';
import type { SongState } from './useSongState';
import { t } from '../../i18n';

export default function CreditsPopover({ s }: { s: SongState }) {
  const text = (field: 'copyright' | 'ccli' | 'publisher') => (value: string) => s.setCredits({ ...s.credits, [field]: value.trim() ? value : undefined });
  return <Popover label={t("Credits")} className="song-credits-button" panelClass="song-credits-panel" align="right" trigger={<>{t("Credits")}<Icon name="chevron"/></>}>
    {() => <div className="song-credits">
      <label className="song-field">{t("Authors")}<input aria-label={t("Authors")} placeholder={t("John Newton (words), …")} value={s.authors} onChange={e => s.setAuthors(e.target.value)}/></label>
      <div className="song-field-row">
        <label className="song-field">{t("CCLI number")}<input aria-label={t("CCLI number")} inputMode="numeric" value={s.credits.ccli ?? ''} onChange={e => text('ccli')(e.target.value)}/></label>
        <label className="song-field">{t("Key")}<input aria-label={t("Key")} placeholder={t("G")} value={s.key} onChange={e => s.setKey(e.target.value)}/></label>
      </div>
      <label className="song-field">{t("Copyright")}<input aria-label={t("Copyright")} placeholder={t("© 2006 sixsteps Music")} value={s.credits.copyright ?? ''} onChange={e => text('copyright')(e.target.value)}/></label>
      <div className="song-field-row">
        <label className="song-field">{t("Publisher")}<input aria-label={t("Publisher")} value={s.credits.publisher ?? ''} onChange={e => text('publisher')(e.target.value)}/></label>
        <label className="song-field">{t("Year")}<input aria-label={t("Year")} inputMode="numeric" value={s.credits.year ?? ''} onChange={e => { const year = Number(e.target.value); s.setCredits({ ...s.credits, year: e.target.value && Number.isInteger(year) ? year : undefined }); }}/></label>
      </div>
    </div>}
  </Popover>;
}
