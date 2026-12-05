import { useEffect, useState } from 'react';
import { invoke } from '../../api/tauri';

type UpdateStatus = { current_version?: string; state?: string; version?: string };

const built = ['Tauri and React for the controls', 'Rust and wgpu for the screens', 'FFmpeg for video and audio'];

export default function AboutSettings({ onSystem }: { onSystem: () => void }) {
  const [update, setUpdate] = useState<UpdateStatus | null>(null);
  useEffect(() => { void invoke<UpdateStatus>('get_update_status').then(setUpdate, () => {}); }, []);
  const news = update?.state === 'ready' ? `Version ${update.version} is ready to install.` : update?.state === 'downloading' ? `Downloading version ${update.version}.` : null;
  return <div className="settings-fields about-settings">
    <fieldset><legend>PALTO</legend>
      <strong>{update?.current_version ? `Version ${update.current_version}` : 'Version unknown'}</strong>
      <small>Church presentation software for lyrics, Bible passages, media and stage screens.</small>
      {news && <small className="about-news">{news}</small>}
      <button onClick={onSystem}>Updates and system</button>
    </fieldset>
    <fieldset><legend>Built with</legend>
      <ul>{built.map(line => <li key={line}>{line}</li>)}</ul>
    </fieldset>
  </div>;
}
