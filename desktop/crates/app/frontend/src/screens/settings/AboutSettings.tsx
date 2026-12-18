import { useEffect, useState } from 'react';
import { invoke } from '../../api/tauri';
import { t } from '../../i18n';

type UpdateStatus = { current_version?: string; state?: string; version?: string };

const built = [t("Tauri and React for the controls"), t("Rust and wgpu for the screens"), t("FFmpeg for video and audio")];

export default function AboutSettings({ onSystem }: { onSystem: () => void }) {
  const [update, setUpdate] = useState<UpdateStatus | null>(null);
  useEffect(() => { void invoke<UpdateStatus>('get_update_status').then(setUpdate, () => {}); }, []);
  const news = update?.state === 'ready' ? t("Version {version} is ready to install.", { version: update.version }) : update?.state === 'downloading' ? t("Downloading version {version}.", { version: update.version }) : null;
  return <div className="settings-fields about-settings">
    <fieldset><legend>{t("PALTO")}</legend>
      <strong>{update?.current_version ? t("Version {current_version}", { current_version: update.current_version }) : t("Version unknown")}</strong>
      <small>{t("Church presentation software for lyrics, Bible passages, media and stage screens.")}</small>
      {news && <small className="about-news">{news}</small>}
      <button onClick={onSystem}>{t("Updates and system")}</button>
    </fieldset>
    <fieldset><legend>{t("Built with")}</legend>
      <ul>{built.map(line => <li key={line}>{line}</li>)}</ul>
    </fieldset>
  </div>;
}
