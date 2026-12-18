import { useEffect, useState } from 'react';
import { invoke } from '../../../api/tauri';
import { t } from '../../../i18n';

export default function PlaybackSettings({ onError }: { onError: (message: string) => void }) {
  const [autoplay, setAutoplay] = useState<boolean | null>(null);
  useEffect(() => { void invoke<boolean>('get_media_autoplay').then(setAutoplay).catch(e => onError(String(e))); }, [onError]);
  return <fieldset><legend>{t("Playback")}</legend>
    <label className="setting-check"><input type="checkbox" disabled={autoplay === null} checked={autoplay ?? true} onChange={e => { const enabled = e.target.checked; setAutoplay(enabled); void invoke('set_media_autoplay', { enabled }).catch(err => { setAutoplay(!enabled); onError(String(err)); }); }}/>{t("Play video and audio as soon as they are cued")}</label>
    <small>{t("When off, a cued video shows its first frame and waits; press play in the bar under the lyrics, or Space.")}</small>
  </fieldset>;
}
