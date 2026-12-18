import { useCallback, useEffect, useState } from 'react';
import { invoke } from '../../api/tauri';
import type { OverlaysConfig, SignageSettings, SignageStatus } from '../../output/overlays';

type Props = {
  config: OverlaysConfig;
  onSaveConfig: (next: OverlaysConfig) => Promise<void>;
  onError: (message: string) => void;
};

export default function SignageTab({ config, onSaveConfig, onError }: Props) {
  const [status, setStatus] = useState<SignageStatus | null>(null);
  const loadStatus = useCallback(() => {
    void invoke<SignageStatus>('get_signage_status').then(s => { if (s) setStatus(s); }).catch(() => {});
  }, []);
  useEffect(() => {
    loadStatus();
    const id = window.setInterval(loadStatus, 2500);
    return () => window.clearInterval(id);
  }, [loadStatus]);

  const signage = config.signage;
  async function update(patch: Partial<SignageSettings>) {
    try {
      await onSaveConfig({ ...config, signage: { ...signage, ...patch } });
      loadStatus();
    } catch (e) { onError(String(e)); }
  }

  return <div className="overlays-body">
    <div className="overlays-pane">
      <div className="overlays-section-head"><h3>Lobby & foyer digital signage</h3></div>
      <label className="setting-check">
        <input type="checkbox" checked={signage.enabled} onChange={e => void update({ enabled: e.target.checked })}/>
        Share read-only digital signage page on this network
      </label>
      <small>Open the address below on any lobby smart TV, Fire TV, Apple TV, tablet or browser on the church Wi-Fi. It is read-only and never blocks the service.</small>

      <label>Announcement loop to display
        <select value={signage.loopId ?? ''} onChange={e => void update({ loopId: e.target.value || undefined })}>
          <option value="">First available loop</option>
          {config.announcements.map(l => <option key={l.id} value={l.id}>{l.name} ({l.slides.filter(s => s.enabled).length} slides)</option>)}
        </select>
      </label>

      <div className="overlays-row">
        <label>Header title<input value={signage.title} placeholder="Church name or Welcome" onChange={e => void update({ title: e.target.value })}/></label>
        <label>Tagline (optional)<input value={signage.tagline} placeholder="Sunday Service, 10:00 AM" onChange={e => void update({ tagline: e.target.value })}/></label>
      </div>

      <div className="overlays-actions">
        <label className="setting-check"><input type="checkbox" checked={signage.showClock} onChange={e => void update({ showClock: e.target.checked })}/>Show clock</label>
        <label className="setting-check"><input type="checkbox" checked={signage.clock24h} disabled={!signage.showClock} onChange={e => void update({ clock24h: e.target.checked })}/>24-hour clock</label>
        <label className="setting-check"><input type="checkbox" checked={signage.showLogo} onChange={e => void update({ showLogo: e.target.checked })}/>Show church logo</label>
      </div>

      <div className="overlays-actions">
        <label className="setting-check"><input type="checkbox" checked={signage.showLiveStatus} onChange={e => void update({ showLiveStatus: e.target.checked })}/>Show active service name</label>
        <label className="setting-check"><input type="checkbox" checked={signage.mirrorLive} onChange={e => void update({ mirrorLive: e.target.checked })}/>Mirror live lyrics while service is on air</label>
        <label className="setting-check"><input type="checkbox" checked={signage.showAlerts} onChange={e => void update({ showAlerts: e.target.checked })}/>Show audience alerts on lobby screens</label>
      </div>
    </div>

    <div className="overlays-pane">
      <div className="overlays-section-head"><h3>Lobby browser address</h3></div>
      {status?.error && <p role="alert" className="ui-error">{status.error}</p>}
      {signage.enabled ? <>
        <small>Open on a lobby TV or tablet on the same Wi-Fi:</small>
        <code className="overlays-signage-url">{status?.nameUrl ?? 'http://palto.local:8080/signage'}</code>
        {status?.addressUrls?.[0] && <code className="overlays-signage-url">{status.addressUrls[0]}</code>}
        {status?.qrSvg && <div className="overlays-signage-qr" aria-label="Signage QR code" dangerouslySetInnerHTML={{ __html: status.qrSvg }}/>}
        <small>Signage caches slides in the browser so announcements keep rotating even if Wi-Fi blinks.</small>
      </> : <p className="overlays-live-meta">Turn on digital signage above to publish the /signage address and QR code for lobby displays.</p>}

      <div className="overlays-section-head"><h3>Wired HDMI lobby screen</h3></div>
      <p className="overlays-live-meta">For a lobby TV connected by HDMI, add an extra Audience screen in Settings (Outputs) and target an Announcement Loop to that output.</p>
    </div>
  </div>;
}
